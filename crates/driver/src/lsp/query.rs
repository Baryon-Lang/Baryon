//! The requests about a place in a document: hover, go to definition, find references,
//! signature help and completion, each a translation of a [`Session`](driver::Session) query into the protocol; and
//! those about a document or a part of it: inlay hints, rename, fixes and tests.

use super::{Server, convert};
use serde_json::{Value, json};
use source::{Sources, Span};

/// JSON-RPC error: the request's parameters are not what the method needs.
const INVALID_PARAMS: i64 = -32602;

/// The protocol's error for a request that was valid but could not be done, such as renaming
/// something that cannot be renamed; the editor shows its message.
const REQUEST_FAILED: i64 = -32803;

impl Server {
    /// Answers a question about a place in a document: hover, go to definition, find
    /// references, signature help or completion. A document the server does not know gets an empty answer, as one with
    /// nothing at the place would.
    pub(super) fn query(&self, method: &str, params: &Value) -> Result<Value, (i64, String)> {
        let malformed = || {
            (
                INVALID_PARAMS,
                format!("`{method}` needs a document and a position"),
            )
        };
        let uri = params["textDocument"]["uri"]
            .as_str()
            .ok_or_else(malformed)?;
        let line = params["position"]["line"].as_u64().ok_or_else(malformed)?;
        let character = params["position"]["character"]
            .as_u64()
            .ok_or_else(malformed)?;
        let Some(index) = self.find(uri) else {
            return Ok(Value::Null);
        };
        let file = self.documents[index].file;
        let source = self.session.file(self.session.file_id(file));
        let offset = convert::offset(source, line, character);
        Ok(match method {
            "textDocument/hover" => self
                .session
                .hover(file, offset)
                .map_or(Value::Null, |hover| {
                    json!({
                        "contents": {"kind": "markdown", "value": convert::markdown(&hover)},
                        "range": convert::range(&self.session, hover.span),
                    })
                }),
            "textDocument/definition" => self
                .session
                .definition(file, offset)
                .map_or(Value::Null, |span| self.location(span)),
            "textDocument/references" => {
                let places = self.session.references(file, offset);
                let definition = self.session.definition(file, offset);
                let wanted = params["context"]["includeDeclaration"] != false;
                places
                    .into_iter()
                    .filter(|&span| wanted || Some(span) != definition)
                    .map(|span| self.location(span))
                    .collect()
            }
            "textDocument/signatureHelp" => {
                convert::signature_help(&self.session.signatures(file, offset))
            }
            _ => Value::Array(
                self.session
                    .complete(file, offset)
                    .iter()
                    .map(convert::completion)
                    .collect(),
            ),
        })
    }

    /// The protocol's location of `span`: its document and range.
    fn location(&self, span: Span) -> Value {
        json!({
            "uri": self.documents[span.file().index() as usize].uri,
            "range": convert::range(&self.session, span),
        })
    }

    /// Answers `textDocument/inlayHint`: the inferred type of each variable in the document
    /// ([`Session::inlay_hints`](driver::Session::inlay_hints)). Every hint of the document is
    /// sent whatever range the editor asks for, since a document's hints cost one walk of its
    /// functions and the editor keeps those it shows. A document the server does not know has
    /// none.
    pub(super) fn inlay_hints(&self, params: &Value) -> Result<Value, (i64, String)> {
        let uri = params["textDocument"]["uri"].as_str().ok_or_else(|| {
            (
                INVALID_PARAMS,
                "`textDocument/inlayHint` needs a document".to_owned(),
            )
        })?;
        let Some(index) = self.find(uri) else {
            return Ok(Value::Array(Vec::new()));
        };
        let file = self.documents[index].file;
        let source = self.session.file(self.session.file_id(file));
        Ok(Value::Array(
            self.session
                .inlay_hints(file)
                .iter()
                .map(|hint| convert::inlay_hint(source, hint))
                .collect(),
        ))
    }

    /// Answers `textDocument/rename`: the edits that rename what the name at the position
    /// refers to, in every document it is named in ([`Session::rename`](driver::Session::rename)),
    /// as a workspace edit. What cannot be renamed is answered with an error the editor shows.
    pub(super) fn rename(&self, params: &Value) -> Result<Value, (i64, String)> {
        let malformed = || {
            (
                INVALID_PARAMS,
                "`textDocument/rename` needs a document, a position and a new name".to_owned(),
            )
        };
        let uri = params["textDocument"]["uri"]
            .as_str()
            .ok_or_else(malformed)?;
        let line = params["position"]["line"].as_u64().ok_or_else(malformed)?;
        let character = params["position"]["character"]
            .as_u64()
            .ok_or_else(malformed)?;
        let new_name = params["newName"].as_str().ok_or_else(malformed)?;
        let index = self
            .find(uri)
            .ok_or_else(|| (REQUEST_FAILED, "this document is not open".to_owned()))?;
        let file = self.documents[index].file;
        let source = self.session.file(self.session.file_id(file));
        let offset = convert::offset(source, line, character);
        let spans = self
            .session
            .rename(file, offset, new_name)
            .map_err(|message| (REQUEST_FAILED, message))?;
        Ok(self.workspace_edit(spans.into_iter().map(|span| (span, new_name))))
    }

    /// Answers `textDocument/codeAction`: the fix of each diagnostic in the document whose place
    /// touches the range the editor asks about, which is the cursor's place when nothing is
    /// selected. Each comes with its diagnostic as it was published, by which the editor puts
    /// it under that problem, and as the preferred one, since a diagnostic has one at most. A
    /// document the server does not know has none.
    ///
    /// Cost: one walk of the package's diagnostics, which the session keeps from its last check.
    pub(super) fn code_actions(&self, params: &Value) -> Result<Value, (i64, String)> {
        let malformed = || {
            (
                INVALID_PARAMS,
                "`textDocument/codeAction` needs a document and a range".to_owned(),
            )
        };
        let uri = params["textDocument"]["uri"]
            .as_str()
            .ok_or_else(malformed)?;
        let place = |end: &str| {
            let at = &params["range"][end];
            at["line"].as_u64().zip(at["character"].as_u64())
        };
        let (start, end) = place("start").zip(place("end")).ok_or_else(malformed)?;
        let Some(index) = self.find(uri) else {
            return Ok(Value::Array(Vec::new()));
        };
        let file = self.session.file_id(self.documents[index].file);
        let source = self.session.file(file);
        let start = convert::offset(source, start.0, start.1);
        let end = convert::offset(source, end.0, end.1);
        let uri_of = |span: Span| self.documents[span.file().index() as usize].uri.clone();
        let mut actions = Vec::new();
        for diagnostic in self.session.check() {
            let (Some(fix), Some(label)) = (diagnostic.fix(), diagnostic.primary()) else {
                continue;
            };
            let span = label.span();
            if span.file() != file || span.start() > end || span.end() < start {
                continue;
            }
            let edits = fix.edits().iter().map(|edit| (edit.span(), edit.text()));
            actions.push(json!({
                "title": fix.title(),
                "kind": "quickfix",
                "isPreferred": true,
                "diagnostics": [convert::diagnostic(&diagnostic, span, &self.session, uri_of)],
                "edit": self.workspace_edit(edits),
            }));
        }
        Ok(Value::Array(actions))
    }

    /// The protocol's workspace edit that puts each text in the place of its span, in whichever
    /// documents those are.
    fn workspace_edit<'a>(&self, edits: impl Iterator<Item = (Span, &'a str)>) -> Value {
        let mut changes = serde_json::Map::new();
        for (span, text) in edits {
            let uri = &self.documents[span.file().index() as usize].uri;
            let edit = json!({"range": convert::range(&self.session, span), "newText": text});
            if let Value::Array(edits) = changes
                .entry(uri.clone())
                .or_insert_with(|| Value::Array(Vec::new()))
            {
                edits.push(edit);
            }
        }
        json!({"changes": changes})
    }

    /// Answers `textDocument/codeLens`: a "Run test" lens above each test of the document
    /// ([`Session::test_lenses`](driver::Session::test_lenses)). The lens names the command
    /// `baryon.runTest` with the test's full name; the VS Code extension registers that command
    /// and runs `baryon test -k <name>` in a terminal, so the server itself runs nothing.
    pub(super) fn test_lenses(&self, params: &Value) -> Result<Value, (i64, String)> {
        let uri = params["textDocument"]["uri"].as_str().ok_or_else(|| {
            (
                INVALID_PARAMS,
                "`textDocument/codeLens` needs a document".to_owned(),
            )
        })?;
        let Some(index) = self.find(uri) else {
            return Ok(Value::Array(Vec::new()));
        };
        let file = self.documents[index].file;
        Ok(Value::Array(
            self.session
                .test_lenses(file)
                .iter()
                .map(|lens| {
                    json!({
                        "range": convert::range(&self.session, lens.span),
                        "command": {
                            "title": "Run test",
                            "command": "baryon.runTest",
                            "arguments": [lens.name],
                        },
                    })
                })
                .collect(),
        ))
    }
}
