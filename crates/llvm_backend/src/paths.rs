//! Paths and directories (decision 0036, parts 1 and 7): each [`PathMethod`] is a call of the
//! runtime.
//!
//! A path is passed as its text, `ptr bytes, i64 count`. A method that makes text stores the
//! new `str` the runtime returns; a question stores the `i1` it returns. A method that can fail
//! raises as a file call does (the `files` module): its last parameter is the address of the
//! error edge's local, a `Raises[None, OSError]`, it returns an `i1` that is true when it
//! failed, and a result goes through an `out` pointer, the destination's address.
//!
//! | Method | Runtime call |
//! | --- | --- |
//! | [`New`](PathMethod::New), [`Name`](PathMethod::Name), [`Stem`](PathMethod::Stem), [`Suffix`](PathMethod::Suffix), [`Parent`](PathMethod::Parent) | `baryon_rt_path_part(path, length, part)`, `part` 0 to 4 in that order |
//! | [`Join`](PathMethod::Join) | `baryon_rt_path_join(path, length, other, other_length)` |
//! | [`Exists`](PathMethod::Exists), [`IsFile`](PathMethod::IsFile), [`IsDirectory`](PathMethod::IsDirectory) | `baryon_rt_path_is(path, length, what)`, `what` 0 to 2 in that order |
//! | [`ListDirectory`](PathMethod::ListDirectory), [`IterateDirectory`](PathMethod::IterateDirectory) | `baryon_rt_path_list(path, length, joined, out, error)`, `joined` for `iterdir` |
//! | [`ListEntries`](PathMethod::ListEntries) | `baryon_rt_path_entries(path, length, out, error)` |
//! | [`Glob`](PathMethod::Glob) | `baryon_rt_path_glob(path, length, pattern, pattern_length, location, out, error)` |
//! | [`Remove`](PathMethod::Remove) | `baryon_rt_path_remove(path, length, error)` |
//! | [`Rename`](PathMethod::Rename) | `baryon_rt_path_rename(source, length, destination, destination_length, error)` |
//! | [`MakeDirectory`](PathMethod::MakeDirectory), [`MakeDirectories`](PathMethod::MakeDirectories), [`MakePath`](PathMethod::MakePath) | `baryon_rt_path_make_directory(path, length, parents, exist_ok, error)`, `parents` for `makedirs` and both as given for `mkdir` of a path |
//! | [`RemoveDirectory`](PathMethod::RemoveDirectory), [`RemoveTree`](PathMethod::RemoveTree) | `baryon_rt_path_remove_directory(path, length, tree, error)`, `tree` for `rmtree` |
//! | [`Copy`](PathMethod::Copy) | `baryon_rt_path_copy(source, length, destination, destination_length, what, error)` |
//! | [`CurrentDirectory`](PathMethod::CurrentDirectory) | `baryon_rt_current_directory(out, error)` |
//! | [`FileFact`](PathMethod::FileFact) | `baryon_rt_path_fact(path, length, what, out, error)` |

use crate::Unsupported;
use crate::function::{Function, block_label};
use crate::text::TEXT;
use mir::{Argument, BlockId, ErrorEdge, PathMethod, Place};

/// How many texts the arguments of `method` start with: two for a join, a rename, a copy and a
/// search, none for the current directory, one for the rest.
const fn texts(method: PathMethod) -> usize {
    match method {
        PathMethod::Join | PathMethod::Rename | PathMethod::Copy | PathMethod::Glob => 2,
        PathMethod::CurrentDirectory => 0,
        _ => 1,
    }
}

/// The number the runtime knows `method` by, among those that give a part of a path and among
/// those that ask what a path is.
const fn part(method: PathMethod) -> u8 {
    match method {
        PathMethod::New | PathMethod::Exists => 0,
        PathMethod::Name | PathMethod::IsFile => 1,
        PathMethod::Stem | PathMethod::IsDirectory => 2,
        PathMethod::Suffix => 3,
        _ => 4,
    }
}

impl<'db> Function<'_, '_, 'db> {
    /// Writes a call of the path operation `method`, storing its result at `destination` and
    /// going to `target`, or, for a method that can fail, to the error edge's block with the
    /// `OSError` in its local.
    pub(crate) fn path_call(
        &mut self,
        method: PathMethod,
        arguments: &[Argument<'db>],
        destination: &Place,
        target: BlockId,
        error: Option<&ErrorEdge>,
    ) -> Result<(), Unsupported> {
        if method == PathMethod::Sort {
            return self.list_sort(arguments, target, true);
        }
        let name = method.name();
        let wrong = || Unsupported::new(format!("`{name}` with these arguments"));
        let texts = texts(method);
        let flags = match method {
            PathMethod::MakeDirectories | PathMethod::Copy | PathMethod::FileFact => 1,
            PathMethod::MakePath => 2,
            _ => 0,
        };
        if arguments.len() != texts + flags {
            return Err(wrong());
        }
        let mut parameters = Vec::new();
        for text in &arguments[..texts] {
            let (bytes, length) = self.text_argument(text)?;
            parameters.extend([format!("ptr {bytes}"), format!("i64 {length}")]);
        }
        let (symbol, returns) = match method {
            PathMethod::New
            | PathMethod::Name
            | PathMethod::Stem
            | PathMethod::Suffix
            | PathMethod::Parent => {
                let part = part(method);
                parameters.push(format!("i8 zeroext {part}"));
                ("baryon_rt_path_part", Some(TEXT))
            }
            PathMethod::Join => ("baryon_rt_path_join", Some(TEXT)),
            PathMethod::Exists | PathMethod::IsFile | PathMethod::IsDirectory => {
                parameters.push(format!("i8 zeroext {}", part(method)));
                ("baryon_rt_path_is", Some("i1"))
            }
            PathMethod::ListDirectory | PathMethod::IterateDirectory => {
                let joined = method == PathMethod::IterateDirectory;
                let (out, _) = self.place(destination)?;
                parameters.extend([format!("i1 zeroext {joined}"), format!("ptr {out}")]);
                ("baryon_rt_path_list", None)
            }
            PathMethod::Glob => {
                let location = self.constants.location(self.span);
                let (out, _) = self.place(destination)?;
                parameters.extend([format!("ptr {location}"), format!("ptr {out}")]);
                ("baryon_rt_path_glob", None)
            }
            PathMethod::Remove => ("baryon_rt_path_remove", None),
            PathMethod::Rename => ("baryon_rt_path_rename", None),
            PathMethod::MakeDirectory | PathMethod::MakeDirectories | PathMethod::MakePath => {
                parameters.extend(self.directory_flags(method, &arguments[texts..])?);
                ("baryon_rt_path_make_directory", None)
            }
            PathMethod::RemoveDirectory | PathMethod::RemoveTree => {
                let tree = method == PathMethod::RemoveTree;
                parameters.push(format!("i1 zeroext {tree}"));
                ("baryon_rt_path_remove_directory", None)
            }
            PathMethod::Copy | PathMethod::FileFact => {
                let Argument::Owned(what) = &arguments[texts] else {
                    return Err(wrong());
                };
                parameters.push(format!("i64 {}", self.value(what)?.0));
                if method == PathMethod::Copy {
                    ("baryon_rt_path_copy", None)
                } else {
                    parameters.push(format!("ptr {}", self.place(destination)?.0));
                    ("baryon_rt_path_fact", None)
                }
            }
            PathMethod::CurrentDirectory | PathMethod::ListEntries => {
                let (out, _) = self.place(destination)?;
                parameters.push(format!("ptr {out}"));
                let function = match method {
                    PathMethod::CurrentDirectory => "baryon_rt_current_directory",
                    _ => "baryon_rt_path_entries",
                };
                (function, None)
            }
            PathMethod::Sort => return Err(wrong()),
        };
        let Some(stored) = returns else {
            return self.raising_path_call(symbol, parameters, target, error, name);
        };
        let declared = if stored == "i1" { "zeroext i1" } else { stored };
        self.declare(
            symbol,
            &format!(
                "declare {declared} @{symbol}({}) nounwind",
                parameter_types(&parameters)
            ),
        );
        let result = self.emit(&format!(
            "call {declared} @{symbol}({})",
            parameters.join(", ")
        ));
        let (address, _) = self.place(destination)?;
        self.line(&format!("store {stored} {result}, ptr {address}"));
        self.line(&format!("br label %{}", block_label(target)));
        Ok(())
    }

    /// The `parents` and `exist_ok` parameters of `baryon_rt_path_make_directory` for `method`,
    /// whose own flags are `given`: neither for `os.mkdir`, `exist_ok` for `os.makedirs`, which
    /// always makes the parents, and both for `Path.mkdir`.
    fn directory_flags(
        &mut self,
        method: PathMethod,
        given: &[Argument<'db>],
    ) -> Result<Vec<String>, Unsupported> {
        let mut flags = match method {
            PathMethod::MakeDirectory => vec!["false".to_owned(), "false".to_owned()],
            PathMethod::MakeDirectories => vec!["true".to_owned()],
            _ => Vec::new(),
        };
        for flag in given {
            let Argument::Owned(flag) = flag else {
                let name = method.name();
                return Err(Unsupported::new(format!("`{name}` with these arguments")));
            };
            flags.push(self.value(flag)?.0);
        }
        Ok(flags
            .into_iter()
            .map(|flag| format!("i1 zeroext {flag}"))
            .collect())
    }

    /// Writes the call of the runtime function `symbol`, which can fail, with `parameters` and
    /// then the address of the error edge's local, and branches on the flag it returns: to the
    /// edge's block when it failed, to `target` otherwise. `name` names the method in the error
    /// for a call that has no edge.
    fn raising_path_call(
        &mut self,
        symbol: &str,
        mut parameters: Vec<String>,
        target: BlockId,
        error: Option<&ErrorEdge>,
        name: &str,
    ) -> Result<(), Unsupported> {
        let edge = error.ok_or_else(|| Unsupported::new(format!("`{name}` with no error edge")))?;
        let (address, _) = self.place(&edge.error.into())?;
        parameters.push(format!("ptr {address}"));
        self.declare(
            symbol,
            &format!(
                "declare zeroext i1 @{symbol}({}) nounwind",
                parameter_types(&parameters)
            ),
        );
        let failed = self.emit(&format!(
            "call zeroext i1 @{symbol}({})",
            parameters.join(", ")
        ));
        self.line(&format!(
            "br i1 {failed}, label %{}, label %{}",
            block_label(edge.target),
            block_label(target)
        ));
        Ok(())
    }
}

/// The types of `parameters`, each written `type operand`, for a declaration: `ptr, i64`.
fn parameter_types(parameters: &[String]) -> String {
    let types: Vec<&str> = parameters
        .iter()
        .map(|parameter| parameter.rsplit_once(' ').map_or("", |(ty, _)| ty))
        .collect();
    types.join(", ")
}
