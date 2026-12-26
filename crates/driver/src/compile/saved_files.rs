//! Which kinds of picture files a program can save (roadmap 2.61): `Image.save` picks the writer by
//! the end of the name, so without this a program that saves one PNG file compiled the writers of
//! 20 formats, a quarter of all its code.
//!
//! The library marks each writer with a call of `written_as(".webp")`, of its internal file
//! `images_endings`. Where every `Image.save` and `Editor.save` in the compiled code says its name
//! or its format in the program's text, the code after a mark for none of them is left out, as an
//! arm of a `match` is for a struct that nothing makes (the [`members`](super::members) module),
//! and panics if it is reached. One name that the program makes as it runs keeps every writer.
//!
//! `save_layers` of `images.layers` picks between the formats that keep layers in the same way, and
//! its marks are asked for by its names alone. So a program that saves layers under a name made as
//! it runs still compiles no writer of `Image.save` for it. `Editor.save` may write either kind.

use mir::{
    Argument, Body, Callee, ConstantValue, Local, Operand, Piece, Place, Rvalue, StatementKind,
    TerminatorKind,
};
use std::collections::BTreeSet;
use types::{Item, TypeDb};

/// The endings of the formats that only `save_layers` writes and that have a mark.
const LAYERED: [&str; 2] = [".psb", ".psd"];

/// The library's module whose `written_as` marks a writer.
const MARKS: &str = "images_endings";

/// The endings that the code compiled so far saves pictures under.
#[derive(Default)]
pub(super) struct Endings {
    /// Those written in the program, in small letters and with their dot.
    known: BTreeSet<String>,
    /// Whether some name of a picture is known only as the program runs.
    any: bool,
    /// Whether some name of a file with layers is.
    any_layered: bool,
}

impl Endings {
    /// Whether a picture may be saved under one of the endings that a mark names.
    pub(super) fn ask(&self, marked: &str) -> bool {
        marked.split(' ').any(|ending| {
            let is_open = if LAYERED.contains(&ending) {
                self.any_layered
            } else {
                self.any
            };
            is_open || self.known.contains(ending)
        })
    }

    /// How many endings are known, which only grows, and more once any may come.
    pub(super) fn count(&self) -> usize {
        self.known.len() + usize::from(self.any) + usize::from(self.any_layered)
    }

    /// Adds what the call `terminator` of `body` saves, when it is one of `Image.save`, whose
    /// picture comes first, then the name and the format, of `Editor.save`, which has no format, or
    /// of `save_layers`, whose name comes first.
    pub(super) fn add(
        &mut self,
        db: &dyn TypeDb,
        body: &Body<'_>,
        terminator: &TerminatorKind<'_>,
    ) {
        let TerminatorKind::Call {
            callee: Callee::Function { item, .. },
            arguments,
            ..
        } = terminator
        else {
            return;
        };
        if let [name, _, ..] = arguments.as_slice()
            && is_of_library(db, *item, "images.layers", "save_layers")
        {
            match value(body, name).and_then(|name| ending(&name)) {
                Some(ending) => {
                    self.known.insert(ending);
                }
                None => self.any_layered = true,
            }
            return;
        }
        let [_, name, format, _, ..] = arguments.as_slice() else {
            return;
        };
        let is_editor = is_of_library(db, *item, "images.editing", "save");
        let format = if is_of_library(db, *item, "images", "save") {
            value(body, format)
        } else if is_editor {
            Some(Known::Nothing)
        } else {
            return;
        };
        let ending = match format {
            Some(Known::Whole(format)) => Some(format!(".{}", format.to_lowercase())),
            Some(Known::Nothing) => value(body, name).and_then(|name| ending(&name)),
            Some(Known::End(_)) | None => None,
        };
        match ending {
            Some(ending) => {
                self.known.insert(ending);
            }
            None => {
                self.any = true;
                self.any_layered |= is_editor;
            }
        }
    }
}

/// The endings, with a space between two, of the writer that the call `terminator` of `body` marks,
/// or `None` for anything else.
pub(super) fn mark(
    db: &dyn TypeDb,
    body: &Body<'_>,
    terminator: &TerminatorKind<'_>,
) -> Option<String> {
    let TerminatorKind::Call {
        callee: Callee::Function { item, .. },
        arguments,
        ..
    } = terminator
    else {
        return None;
    };
    let [endings] = arguments.as_slice() else {
        return None;
    };
    if !is_of_library(db, *item, MARKS, "written_as") {
        return None;
    }
    match value(body, endings)? {
        Known::Whole(endings) => Some(endings),
        Known::End(_) | Known::Nothing => None,
    }
}

/// Whether `item` is the function or method `name` of the library's `module`.
fn is_of_library(db: &dyn TypeDb, item: Item<'_>, module: &str, name: &str) -> bool {
    let file = item.file(db);
    let source = file.source(db);
    database::library_module(source.name()) == Some(module)
        && db.parse(file).tree().text(item.name(db), source.text()) == name
}

/// What the program's text says about a `str` or a `str | None`.
enum Known {
    /// All of it.
    Whole(String),
    /// How it ends, after values that come as the program runs.
    End(String),
    /// That it is `None`.
    Nothing,
}

/// The ending of a file's name, with its dot and in small letters, as `Path.suffix` gives it, or an
/// empty one, which no writer has. `None` when it is not known.
fn ending(name: &Known) -> Option<String> {
    let (text, is_whole) = match name {
        Known::Whole(text) => (text, true),
        Known::End(text) => (text, false),
        Known::Nothing => return None,
    };
    // `Path` passes over a `/` or a `/.` at the end, so what is before them says the ending.
    if text.ends_with(['.', '/']) {
        return None;
    }
    match text.rfind(['.', '/']) {
        Some(place) if text[place..].starts_with('.') => Some(text[place..].to_lowercase()),
        Some(_) => Some(String::new()),
        None => is_whole.then(String::new),
    }
}

/// What is known of the text passed as `argument` in `body`.
fn value(body: &Body<'_>, argument: &Argument<'_>) -> Option<Known> {
    match argument {
        Argument::Borrow(place) => held(body, place),
        Argument::Owned(operand) => operand_value(body, operand),
        Argument::InOut(_) | Argument::Spread(_) => None,
    }
}

/// What is known of the text `operand`.
fn operand_value(body: &Body<'_>, operand: &Operand<'_>) -> Option<Known> {
    match operand {
        Operand::Copy(place) | Operand::Move(place) => held(body, place),
        Operand::Constant(constant) => match &constant.value {
            ConstantValue::Str(text) => Some(Known::Whole(text.clone())),
            ConstantValue::None => Some(Known::Nothing),
            _ => None,
        },
    }
}

/// What is known of the text in the variable `place`: something where the body gives it a value in
/// one statement alone, so that it holds this one wherever it is read. A parameter has its
/// caller's.
fn held(body: &Body<'_>, place: &Place) -> Option<Known> {
    let local = place.local.index();
    if !place.projections.is_empty() || (1..=body.parameter_count as usize).contains(&local) {
        return None;
    }
    let mut given = None;
    for block in &body.blocks {
        for statement in &block.statements {
            if let StatementKind::Assign(target, rvalue) = &statement.kind
                && target.local == place.local
            {
                if given.is_some() || !target.projections.is_empty() {
                    return None;
                }
                given = Some(rvalue);
            }
        }
        if changes(&block.terminator.kind, place.local) {
            return None;
        }
    }
    match given? {
        // A variable is given before it is read, so this ends.
        Rvalue::Use(operand) => operand_value(body, operand),
        // A text put in a `str | None`.
        Rvalue::Aggregate(_, parts) => match parts.as_slice() {
            [operand] => operand_value(body, operand),
            _ => None,
        },
        Rvalue::Format(pieces) => match pieces.as_slice() {
            [.., Piece::Text(end)] => Some(Known::End(end.clone())),
            _ => None,
        },
        _ => None,
    }
}

/// Whether the call or loop that `terminator` is may give `local` a value.
fn changes(terminator: &TerminatorKind<'_>, local: Local) -> bool {
    let arguments = match terminator {
        TerminatorKind::Call { destination, .. } if destination.local == local => return true,
        TerminatorKind::Call { arguments, .. } | TerminatorKind::ParallelFor { arguments, .. } => {
            arguments
        }
        _ => return false,
    };
    (arguments.iter())
        .any(|argument| matches!(argument, Argument::InOut(place) if place.local == local))
}
