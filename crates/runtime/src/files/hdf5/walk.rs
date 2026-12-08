//! The walk over a file's groups that lists its objects: every path a hard or soft link gives
//! an object, as h5py names them.
//!
//! An object reached by two hard links is listed under each path, as h5py opens it by either.
//! A link back to a group on the way down, a cycle, is listed but its members are not, since
//! walking them again would never end: `g/back` of a link to the root is there, `g/back/a`
//! is not. A soft link names a path, followed once the whole file is listed: the object
//! there, and every object below it, is listed again under the link's path. A soft link to
//! nothing, or an external link, is dangling: h5py lists its name among the group's keys, and
//! `in` finds it, but it cannot open it.

use super::cursor::{Failure, Source, UNDEFINED};
use super::groups::{self, Target};
use super::header::read_header;
use super::messages::LAYOUT;
use super::{Object, attributes, dataset};

/// The most objects and dangling links a file is listed with, so a damaged or hostile file whose
/// hard or soft links fan out to the same groups many times over cannot take all memory.
const MOST_OBJECTS: usize = 1 << 20;

/// What the walk has found so far.
#[derive(Default)]
pub(super) struct Walk {
    /// The objects listed, the root first and each group's members after it.
    pub(super) objects: Vec<Object>,
    /// The path of each dangling link, and h5py's reason it cannot be opened.
    pub(super) dangling: Vec<(String, &'static str)>,
    /// The object headers of the groups on the way down to the one being read.
    ancestors: Vec<u64>,
    /// Each soft link's path and the path it names, made absolute.
    soft: Vec<(String, String)>,
}

impl Walk {
    /// Lists the object whose header is at `address`, named `path`, and every object below it.
    ///
    /// # Errors
    ///
    /// A damaged object, or more than [`MOST_OBJECTS`] objects, is reported.
    pub(super) fn object(
        &mut self,
        source: &mut Source,
        address: u64,
        path: &str,
    ) -> Result<(), Failure> {
        if address == UNDEFINED {
            return Ok(());
        }
        if self.objects.len() >= MOST_OBJECTS {
            return Err(too_many());
        }
        let within = |failure: Failure| format!("{failure}, in the HDF5 object {path}");
        let messages = read_header(source, address).map_err(within)?;
        let mut attributes = attributes::attributes(source, &messages).map_err(within)?;
        attributes.sort_by(|left, right| left.name.cmp(&right.name));
        let dataset = if messages.iter().any(|message| message.kind == LAYOUT) {
            Some(dataset(source, &messages, path).map_err(within)?)
        } else {
            None
        };
        // A link back to a group on the way down is listed, so its group's keys name it, but
        // not walked again, which would never end.
        let group = dataset.is_none() && !self.ancestors.contains(&address);
        self.objects.push(Object {
            path: path.to_owned(),
            dataset,
            attributes,
        });
        if group {
            let mut links = groups::links(source, &messages).map_err(within)?;
            links.sort_by(|left, right| left.0.cmp(&right.0));
            self.ancestors.push(address);
            for (name, target) in links {
                let child = joined(path, &name);
                match target {
                    Target::Hard(target) => self.object(source, target, &child)?,
                    Target::Soft(named) => self.soft.push((child, joined(path, &named))),
                    Target::External => self.dangling.push((child, "can't open file")),
                }
            }
            self.ancestors.pop();
        }
        Ok(())
    }

    /// Follows the soft links, once every hard link is listed: the object each names, and the
    /// objects and dangling links below it, are listed again under the link's path; a link to
    /// nothing dangles. The links are followed in the order the walk found them, so a soft link
    /// below the one being followed is copied only when it was followed first.
    ///
    /// Cost: one pass over the objects for each soft link.
    ///
    /// # Errors
    ///
    /// More than [`MOST_OBJECTS`] objects and dangling links, counting the copies, is reported
    /// before the copies that pass it are kept, so many soft links to a large group cannot
    /// take all memory.
    pub(super) fn follow_soft(&mut self) -> Result<(), Failure> {
        for (path, named) in std::mem::take(&mut self.soft) {
            let copies: Vec<Object> = self
                .objects
                .iter()
                .filter_map(|object| {
                    let renamed = renamed(&object.path, &named, &path)?;
                    Some(Object {
                        path: renamed,
                        ..object.clone()
                    })
                })
                .collect();
            if copies.is_empty() {
                self.dangling.push((path, "component not found"));
            } else {
                let dangling: Vec<(String, &str)> = self
                    .dangling
                    .iter()
                    .filter_map(|(link, reason)| Some((renamed(link, &named, &path)?, *reason)))
                    .collect();
                let total = (self.objects.len() + self.dangling.len())
                    .saturating_add(copies.len())
                    .saturating_add(dangling.len());
                if total > MOST_OBJECTS {
                    return Err(too_many());
                }
                self.objects.extend(copies);
                self.dangling.extend(dangling);
            }
        }
        Ok(())
    }
}

/// The error for a file that links more than [`MOST_OBJECTS`] objects.
fn too_many() -> Failure {
    format!("the HDF5 file links more than {MOST_OBJECTS} objects")
}

/// The path `item` takes under the soft link at `link` to the path `named`, or `None` when
/// `item` is neither `named` nor below it. A link to the root `/` takes every path.
fn renamed(item: &str, named: &str, link: &str) -> Option<String> {
    if item == named {
        return Some(link.to_owned());
    }
    let stem = named.trim_end_matches('/');
    let rest = item.strip_prefix(stem)?.strip_prefix('/')?;
    Some(format!("{link}/{rest}"))
}

/// The path of the member `name` of the group at `group`: `name` itself when it starts at the
/// root, as a soft link's path may.
fn joined(group: &str, name: &str) -> String {
    if name.starts_with('/') {
        name.to_owned()
    } else if group == "/" {
        format!("/{name}")
    } else {
        format!("{group}/{name}")
    }
}

#[cfg(test)]
mod tests {
    //! Tests of the paths links give.

    use super::{MOST_OBJECTS, Object, Walk, joined, renamed};

    #[test]
    fn a_link_s_path_is_under_its_group_unless_it_starts_at_the_root() {
        assert_eq!(joined("/", "a"), "/a");
        assert_eq!(joined("/g", "a"), "/g/a");
        assert_eq!(joined("/g", "/t/d"), "/t/d");
    }

    #[test]
    fn a_soft_link_to_the_root_takes_every_path() {
        assert_eq!(renamed("/", "/", "/l").as_deref(), Some("/l"));
        assert_eq!(renamed("/g/a", "/", "/l").as_deref(), Some("/l/g/a"));
        assert_eq!(renamed("/g/a", "/g", "/l").as_deref(), Some("/l/a"));
        assert_eq!(renamed("/ga", "/g", "/l"), None);
    }

    #[test]
    fn many_soft_links_to_the_root_are_refused_not_copied_without_end() {
        let object = |path: String| Object {
            path,
            dataset: None,
            attributes: Vec::new(),
        };
        let mut walk = Walk::default();
        walk.objects.push(object("/".to_owned()));
        walk.objects
            .extend((0..MOST_OBJECTS / 4).map(|index| object(format!("/g{index}"))));
        // Each link copies the whole file, copies included, so the count doubles each time.
        walk.soft = (0..40)
            .map(|index| (format!("/s{index}"), "/".to_owned()))
            .collect();
        assert_eq!(
            walk.follow_soft(),
            Err(format!(
                "the HDF5 file links more than {MOST_OBJECTS} objects"
            ))
        );
        assert!(walk.objects.len() <= MOST_OBJECTS);
    }
}
