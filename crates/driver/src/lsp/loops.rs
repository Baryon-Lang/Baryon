//! How the program's loops run, shown in the editor (roadmap 3.38): what
//! `baryon build --release --remarks` prints, each line at the end of its loop's line.
//!
//! The remarks come from a release build, which takes seconds, so the editor gets them when the
//! user asks, with the link above `main`, and not on each keystroke. The build runs in a thread of
//! its own with a [`Session`] of its own, filled with the files as the editor has them, so a file
//! need not be saved and editing goes on meanwhile. When it has ended, the server asks the editor to
//! ask again for its inlay hints, and answers with the remarks among them.
//!
//! A remark is about the text that was built. So a file shows its remarks while its text is that
//! text: an edit takes them away, and undoing it brings them back.

use super::Server;
use crate::{optimized, parts};
use diagnostics::Severity;
use driver::{Profile, Remark, Session};
use serde_json::{Value, json};
use source::SourceFile;
use std::collections::BTreeMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

/// The command that the link above `main` names, which the server itself runs.
pub(super) const COMMAND: &str = "baryon.showLoops";

/// The stack of the thread that builds, in bytes: what the main thread of a process has, in which
/// `baryon build` compiles.
const STACK: usize = 8 << 20;

/// The folder that the debug information names, without which no instruction has a line. Nothing is
/// read from it, and no program is written that would show it.
const DIRECTORY: &str = "/";

/// How the loops of the files of one build run.
#[derive(Debug, Default)]
struct Built {
    /// The text of each file that was built, by its name in the package.
    texts: BTreeMap<String, String>,
    /// One remark for each loop.
    remarks: Vec<Remark>,
}

/// What the server knows of the program's loops, and the build that finds out.
#[derive(Debug)]
pub(super) struct Loops {
    /// Where a build sends what the editor should hear.
    sender: Sender<Option<Value>>,
    /// The result of the build that is running, when one is, or why there is none.
    running: Option<Receiver<Result<Built, String>>>,
    /// What the last build found.
    built: Built,
    /// The requests that make this editor ask again for its inlay hints and its links, of those
    /// it knows.
    refreshes: Vec<&'static str>,
}

impl Loops {
    /// No remarks yet, and builds that send through `sender`.
    pub(super) fn new(sender: Sender<Option<Value>>) -> Self {
        Self {
            sender,
            running: None,
            built: Built::default(),
            refreshes: Vec::new(),
        }
    }

    /// Notes what the editor can do, from the `workspace` part of its capabilities.
    pub(super) fn editor(&mut self, workspace: &Value) {
        let known = [
            ("inlayHint", "workspace/inlayHint/refresh"),
            ("codeLens", "workspace/codeLens/refresh"),
        ];
        self.refreshes = known
            .into_iter()
            .filter(|(feature, _)| workspace[feature]["refreshSupport"] == true)
            .map(|(_, method)| method)
            .collect();
    }

    /// The protocol's command of the link above `main`, whose title says when a build is running.
    pub(super) fn link(&self) -> Value {
        let title = if self.running.is_some() {
            "Building, to show how the loops run"
        } else {
            "Show how the loops run"
        };
        json!({"title": title, "command": COMMAND})
    }

    /// The protocol's inlay hints for the loops of `file`, each at the end of its loop's line: none
    /// once the text is no longer what was built. What would make a loop faster is in the tooltip,
    /// with the remark once more, since an editor may cut a long hint.
    pub(super) fn hints(&self, file: &SourceFile) -> impl Iterator<Item = Value> {
        let built = self.built.texts.get(file.name()).map(String::as_str) == Some(file.text());
        let remarks = self.built.remarks.iter();
        remarks
            .filter(move |remark| built && remark.file == file.name())
            .map(|remark| {
                let line = file.line(remark.line).unwrap_or_default();
                let end = line.trim_end_matches(['\r', '\n']).encode_utf16().count();
                let mut tooltip = remark.message.clone();
                if let Some(advice) = &remark.advice {
                    tooltip.push_str("\n\n");
                    tooltip.push_str(advice);
                }
                json!({
                    "position": {"line": remark.line.saturating_sub(1), "character": end},
                    "label": remark.message,
                    "tooltip": tooltip,
                    "paddingLeft": true,
                })
            })
    }

    /// Asks the editor to ask again for what has changed.
    fn refresh(&self) {
        for method in &self.refreshes {
            let request = json!({"jsonrpc": "2.0", "id": method, "method": method});
            // Nobody listens any more once the server has ended.
            let _ = self.sender.send(Some(request));
        }
    }
}

impl Server {
    /// Starts a build of `files`, each a name in the package and its text, that finds out how the
    /// loops run. Does nothing while one is running.
    pub(super) fn show_loops(&mut self, files: Vec<(String, String)>) {
        if self.loops.running.is_some() {
            return;
        }
        let (result, running) = mpsc::channel();
        let editor = Loops {
            refreshes: self.loops.refreshes.clone(),
            ..Loops::new(self.loops.sender.clone())
        };
        let started = thread::Builder::new()
            .name("loops".to_owned())
            .stack_size(STACK)
            .spawn(move || {
                // The server may have ended meanwhile, and then nobody waits for the result.
                let _ = result.send(build(files));
                editor.refresh();
            });
        match started {
            Ok(_) => {
                self.loops.running = Some(running);
                self.loops.refresh();
            }
            Err(error) => self.show(Severity::Error, &format!("baryon: {error}")),
        }
    }

    /// Takes the result of the build in the background, if it has ended.
    pub(super) fn take_loops(&mut self) {
        let Some(running) = &self.loops.running else {
            return;
        };
        let result = match running.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => Err("the build stopped".to_owned()),
        };
        self.loops.running = None;
        match result {
            Ok(built) => {
                if built.remarks.is_empty() {
                    let none = "baryon: the program has no loop of its own to say anything about";
                    self.show(Severity::Note, none);
                }
                self.loops.built = built;
            }
            Err(message) => self.show(Severity::Error, &format!("baryon: {message}")),
        }
    }
}

/// Builds `files`, each a name in the package and its text, as a release build does, and returns how
/// their loops run. No executable is linked.
///
/// # Errors
///
/// Fails with a message when the package has errors, which the editor shows already, or when
/// `clang` is missing or fails.
fn build(files: Vec<(String, String)>) -> Result<Built, String> {
    let mut session = Session::new();
    for (name, text) in &files {
        session
            .add_file(name.as_str(), text.as_str())
            .map_err(|error| error.to_string())?;
    }
    let (modules, loops) = session
        .compile_with_remarks(Some(DIRECTORY), parts(Profile::Release))
        .map_err(|_| "how the loops run shows once the program has no errors".to_owned())?;
    Ok(Built {
        remarks: loops.remarks(&optimized::read(&modules)?),
        texts: files.into_iter().collect(),
    })
}
