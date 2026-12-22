//! The walk over a file's groups that lists its objects: every path a hard link gives an
//! object, as h5py names them, and every soft link, which is followed when a path is looked up.
//!
//! A dataset reached by two hard links is listed under each path, as h5py opens it by either. A
//! group is read once, under the first path the walk takes to it: a later hard link to it is
//! listed as an alias, with that first path, which [`resolved`] puts in its place when a path
//! through it is looked up. So a hard link back to the root, a cycle, ends the walk there, yet
//! `g/back/g/back/a` is found, as h5py finds it; and groups that share members, each linked twice
//! from the next, cost one entry a link, where walking every path to them doubled at each level: a
//! file of 4 KB with 21 levels hung (roadmap 1.9.1246, Neon's issue #1767). A soft link names a
//! path, and is listed with that path made absolute, not followed: [`resolved`] follows it when a
//! path through it is looked up, as HDF5 does, through up to [`MOST_LINKS`] soft links. So a
//! file's soft links cost one entry each however they fan out, and a cycle of them costs nothing
//! until a lookup goes round it (roadmap 1.9.253 and 1.9.255). An external link is dangling: h5py
//! lists its name among the group's keys, and `in` finds it, but it cannot open it.

use super::cursor::{Failure, Source, UNDEFINED};
use super::groups::{self, Target};
use super::header::read_header;
use super::messages::LAYOUT;
use super::{Object, attributes, dataset};
use std::collections::HashMap;

/// The most objects and links a file is listed with, so a damaged or hostile file cannot take
/// all memory.
const MOST_OBJECTS: usize = 1 << 20;

/// The deepest a group may lie below the root. Reading a group reads its members, one call inside
/// another, so a damaged file with 20,000 groups each in the one before used up the stack and
/// crashed (roadmap 1.9.1341, Neon's issue #1909). HDF5 sets no limit, and real files nest a few
/// levels.
const DEEPEST: usize = 512;

/// The most soft links one lookup follows, HDF5's own limit (`H5L_NUM_LINKS`), past which
/// h5py reports "too many links": a cycle of soft links never ends otherwise.
const MOST_LINKS: usize = 16;

/// What the walk has found so far.
#[derive(Default)]
pub(super) struct Walk {
    /// How many groups the walk is inside of.
    depth: usize,
    /// The objects listed, the root first and each group's members after it.
    pub(super) objects: Vec<Object>,
    /// The path of each external link, and h5py's reason it cannot be opened.
    pub(super) dangling: Vec<(String, &'static str)>,
    /// Each hard link to a group listed already: its path, and the path the group is listed
    /// under.
    pub(super) aliases: Vec<(String, String)>,
    /// The path each group is listed under, by the address of its object header.
    groups: HashMap<u64, String>,
    /// Each soft link's path and the path it names, made absolute and written as [`normal`]
    /// writes it: a relative path names a path in the group that holds the link.
    pub(super) soft: Vec<(String, String)>,
}

impl Walk {
    /// Lists the object whose header is at `address`, named `path`, and every object below it.
    ///
    /// # Errors
    ///
    /// A damaged object, more than [`MOST_OBJECTS`] objects and links, or a group more than
    /// [`DEEPEST`] levels down is reported.
    pub(super) fn object(
        &mut self,
        source: &mut Source,
        address: u64,
        path: &str,
    ) -> Result<(), Failure> {
        if address == UNDEFINED {
            return Ok(());
        }
        let links = self.aliases.len() + self.soft.len() + self.dangling.len();
        if self.objects.len() + links >= MOST_OBJECTS {
            return Err(too_many());
        }
        if let Some(first) = self.groups.get(&address) {
            self.aliases.push((path.to_owned(), first.clone()));
            return Ok(());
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
        let group = dataset.is_none();
        self.objects.push(Object {
            path: path.to_owned(),
            dataset,
            attributes,
        });
        if group {
            if self.depth > DEEPEST {
                return Err(format!(
                    "the HDF5 file nests groups more than {DEEPEST} deep"
                ));
            }
            self.depth += 1;
            let mut links = groups::links(source, &messages).map_err(within)?;
            links.sort_by(|left, right| left.0.cmp(&right.0));
            self.groups.insert(address, path.to_owned());
            for (name, target) in links {
                let child = joined(path, &name);
                match target {
                    Target::Hard(target) => self.object(source, target, &child)?,
                    Target::Soft(named) => self.soft.push((child, joined(path, &named))),
                    Target::External => self.dangling.push((child, "can't open file")),
                }
            }
            self.depth -= 1;
        }
        Ok(())
    }
}

/// The error for a file that links more than [`MOST_OBJECTS`] objects.
fn too_many() -> Failure {
    format!("the HDF5 file links more than {MOST_OBJECTS} objects")
}

/// The path `path` names once the links on the way are followed: part by part from the root, a
/// part that is a soft link in `soft` is replaced by the parts of the path it names, as HDF5
/// follows them when it looks the path up, and a hard link in `aliases` by the path its group
/// is listed under, which is not counted, since HDF5 counts only soft links.
///
/// `None` when more than [`MOST_LINKS`] soft
/// links are followed, HDF5's "too many links", which is how a cycle of them ends. The path
/// returned may name nothing: the caller looks for the object there.
///
/// Cost: one pass over the links for each part of the path and of each path a link
/// names on the way.
pub(super) fn resolved<'a>(
    path: &'a str,
    soft: &'a [(String, String)],
    aliases: &[(String, String)],
) -> Option<String> {
    // The parts still to take, the next one last.
    let mut rest: Vec<&str> = parts(path).rev().collect();
    let mut current = "/".to_owned();
    let mut followed = 0;
    while let Some(part) = rest.pop() {
        let candidate = joined(&current, part);
        match soft.iter().find(|(link, _)| *link == candidate) {
            Some((_, target)) => {
                followed += 1;
                if followed > MOST_LINKS {
                    return None;
                }
                rest.extend(parts(target).rev());
                "/".clone_into(&mut current);
            }
            None => {
                current = match aliases.iter().find(|(link, _)| *link == candidate) {
                    Some((_, first)) => first.clone(),
                    None => candidate,
                }
            }
        }
    }
    Some(current)
}

/// The names in `path` from the root down, without the empty and `.` parts [`normal`] leaves
/// out, as HDF5 reads a path: a `.` part names the group it is in. Writing splits paths with it
/// too, so a file reads as it is written (roadmap 1.9.280).
pub(super) fn parts(path: &str) -> impl DoubleEndedIterator<Item = &str> {
    path.split('/')
        .filter(|part| !part.is_empty() && *part != ".")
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
    let names: Vec<&str> = parts(path).collect();
    format!("/{}", names.join("/"))
}

#[cfg(test)]
mod tests {
    //! Tests of the paths links give.

    use super::{MOST_LINKS, joined, resolved};

    /// A table of soft links from pairs of a link's path and the path it names.
    fn links(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(link, target)| ((*link).to_owned(), (*target).to_owned()))
            .collect()
    }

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
        let file = links(&[
            ("/soft", "/g/x"),
            ("/chain1", "/chain2"),
            ("/chain2", "/soft"),
            ("/softg", "/g/h"),
            ("/deep", "/softg/y"),
        ]);
        assert_eq!(resolved("/chain1", &file, &[]).as_deref(), Some("/g/x"));
        assert_eq!(resolved("/deep", &file, &[]).as_deref(), Some("/g/h/y"));
        assert_eq!(
            resolved("softg//./y/", &file, &[]).as_deref(),
            Some("/g/h/y")
        );
        assert_eq!(resolved("/softgy", &file, &[]).as_deref(), Some("/softgy"));
        assert_eq!(resolved("/", &file, &[]).as_deref(), Some("/"));
        let cycle = links(&[("/c1", "/c2"), ("/c2", "/c1")]);
        assert_eq!(resolved("/c2", &cycle, &[]), None);
    }

    #[test]
    fn a_path_may_pass_through_one_soft_link_many_times() {
        // `g/s2` leads to `/g/h` and `g/h/s3` back to `/g`; `up` leads to the root (roadmap
        // 1.9.255).
        let file = links(&[
            ("/s1", "/g"),
            ("/g/s2", "/g/h"),
            ("/g/h/s3", "/g"),
            ("/g/h/up", "/"),
        ]);
        assert_eq!(
            resolved("/s1/s2/s3/s2/y", &file, &[]).as_deref(),
            Some("/g/h/y")
        );
        assert_eq!(
            resolved("/g/h/up/g/h/up/d", &file, &[]).as_deref(),
            Some("/d")
        );
    }

    #[test]
    fn a_hard_link_to_a_group_leads_to_the_path_it_is_listed_under() {
        // `g/back` is the root and `g/twin` is `h`; `s` is a soft link through both.
        let aliases = links(&[("/g/back", "/"), ("/g/twin", "/h")]);
        let soft = links(&[("/s", "/g/back/g/twin")]);
        let named = |path| resolved(path, &soft, &aliases);
        assert_eq!(named("/g/back").as_deref(), Some("/"));
        let deep = format!("{}/a", "/g/back".repeat(20));
        assert_eq!(named(&deep).as_deref(), Some("/a"));
        assert_eq!(named("/s/x").as_deref(), Some("/h/x"));
    }

    #[test]
    fn soft_links_inside_a_linked_group_are_followed_whatever_their_names() {
        // `a` sorts before `g` and `z` after it; both reach the links inside (roadmap 1.9.253).
        let file = links(&[
            ("/a", "/g"),
            ("/g/s", "/h/d"),
            ("/g/t", "/g/x"),
            ("/z", "/g"),
        ]);
        for path in ["/a/s", "/z/s"] {
            assert_eq!(resolved(path, &file, &[]).as_deref(), Some("/h/d"));
        }
        assert_eq!(resolved("/a/t", &file, &[]).as_deref(), Some("/g/x"));
    }

    #[test]
    fn a_lookup_follows_at_most_sixteen_soft_links_as_hdf5_does() {
        let chain = |count: usize| -> Vec<(String, String)> {
            (0..count)
                .map(|index| (format!("/l{index}"), format!("/l{}", index + 1)))
                .collect()
        };
        let most = chain(MOST_LINKS);
        assert_eq!(
            resolved("/l0", &most, &[]).as_deref(),
            Some(format!("/l{MOST_LINKS}").as_str())
        );
        assert_eq!(resolved("/l0", &chain(MOST_LINKS + 1), &[]), None);
    }
}
