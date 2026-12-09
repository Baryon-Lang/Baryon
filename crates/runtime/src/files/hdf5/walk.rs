//! The walk over a file's groups that lists its objects: every path a hard or soft link gives
//! an object, as h5py names them.
//!
//! An object reached by two hard links is listed under each path, as h5py opens it by either.
//! A link back to a group on the way down, a cycle, is listed but its members are not, since
//! walking them again would never end: `g/back` of a link to the root is there, `g/back/a`
//! is not. A soft link names a path, followed once the whole file is listed: the object
//! there, and every object below it, is listed again under the link's path. The path it names
//! may itself be, or pass through, another soft link, as in `chain1` to `/chain2` to `/soft`
//! to `/g/x`; it is followed through up to [`MOST_LINKS`] of them, as HDF5 follows them. A
//! soft link to nothing, through more links than that (a cycle among them), or an external
//! link, is dangling: h5py lists its name among the group's keys, and `in` finds it, but it
//! cannot open it.

use super::cursor::{Failure, Source, UNDEFINED};
use super::groups::{self, Target};
use super::header::read_header;
use super::messages::LAYOUT;
use super::{Object, attributes, dataset};

/// The most objects and dangling links a file is listed with, so a damaged or hostile file whose
/// hard or soft links fan out to the same groups many times over cannot take all memory.
const MOST_OBJECTS: usize = 1 << 20;

/// The most soft links a path is followed through, HDF5's own limit (`H5L_NUM_LINKS`), past
/// which h5py reports "too many links": a cycle of soft links never ends otherwise.
const MOST_LINKS: usize = 16;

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

    /// Follows the soft links, once every hard link is listed: the object each names, through
    /// any soft links on the way to it ([`through`]), and the objects and dangling links below
    /// it, are listed again under the link's path; a link to nothing dangles. The links are
    /// followed in the order the walk found them, so a soft link below the one being followed
    /// is copied only when it was followed first.
    ///
    /// Cost: one pass over the objects for each soft link, and one over the soft links for
    /// each link a path passes through.
    ///
    /// # Errors
    ///
    /// More than [`MOST_OBJECTS`] objects and dangling links, counting the copies, is reported
    /// before the copies that pass it are kept, so many soft links to a large group cannot
    /// take all memory.
    pub(super) fn follow_soft(&mut self) -> Result<(), Failure> {
        let links = std::mem::take(&mut self.soft);
        for (path, named) in &links {
            let Some(named) = through(named, &links) else {
                self.dangling.push((path.clone(), "component not found"));
                continue;
            };
            let path = path.clone();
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

/// The path `named` names once the soft links in `links` on the way to it are followed: a
/// soft link's path at its start is replaced by the path the link names, again until none is
/// left. `None` past [`MOST_LINKS`] of them, which is how a cycle ends.
fn through(named: &str, links: &[(String, String)]) -> Option<String> {
    let mut path = named.to_owned();
    for _ in 0..=MOST_LINKS {
        let found = links.iter().find_map(|(link, target)| {
            let rest = path.strip_prefix(link.as_str())?;
            (rest.is_empty() || rest.starts_with('/')).then(|| format!("{target}/{rest}"))
        });
        match found {
            Some(next) => path = normal(&next),
            None => return Some(path),
        }
    }
    None
}

/// The path of the member `name` of the group at `group`: `name` itself when it starts at the
/// root, as a soft link's path may, written as [`normal`] writes it.
fn joined(group: &str, name: &str) -> String {
    if name.starts_with('/') {
        normal(name)
    } else {
        normal(&format!("{group}/{name}"))
    }
}

/// `path` from the root, written the one way the walk lists paths: an empty part, as in `g//x`
/// or `g/`, and a `.` part are left out, as HDF5 leaves them out of a soft link's path.
fn normal(path: &str) -> String {
    let parts: Vec<&str> = path
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    format!("/{}", parts.join("/"))
}

#[cfg(test)]
mod tests {
    //! Tests of the paths links give.

    use super::{MOST_LINKS, MOST_OBJECTS, Object, Walk, joined, renamed, through};

    #[test]
    fn a_link_s_path_is_under_its_group_unless_it_starts_at_the_root() {
        assert_eq!(joined("/", "a"), "/a");
        assert_eq!(joined("/g", "a"), "/g/a");
        assert_eq!(joined("/g", "/t/d"), "/t/d");
        assert_eq!(joined("/g", "h//./y/"), "/g/h/y");
        assert_eq!(joined("/", "/"), "/");
    }

    #[test]
    fn a_soft_link_is_followed_through_the_soft_links_on_its_way() {
        let links = |pairs: &[(&str, &str)]| -> Vec<(String, String)> {
            pairs
                .iter()
                .map(|(link, target)| ((*link).to_owned(), (*target).to_owned()))
                .collect()
        };
        let file = links(&[
            ("/soft", "/g/x"),
            ("/chain1", "/chain2"),
            ("/chain2", "/soft"),
            ("/softg", "/g/h"),
            ("/deep", "/softg/y"),
        ]);
        assert_eq!(through("/chain2", &file).as_deref(), Some("/g/x"));
        assert_eq!(through("/softg/y", &file).as_deref(), Some("/g/h/y"));
        assert_eq!(through("/softgy", &file).as_deref(), Some("/softgy"));
        let cycle = links(&[("/c1", "/c2"), ("/c2", "/c1")]);
        assert_eq!(through("/c2", &cycle), None);
        let long: Vec<(String, String)> = (0..MOST_LINKS)
            .map(|index| (format!("/l{index}"), format!("/l{}", index + 1)))
            .collect();
        assert_eq!(
            through("/l1", &long).as_deref(),
            Some(format!("/l{MOST_LINKS}").as_str())
        );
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
