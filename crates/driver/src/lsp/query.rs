//! The requests about a place in a document: hover, go to definition and completion, each a
//! translation of the [`Session`](driver::Session) query of the same name into the protocol;
//! and those about a whole document, its inlay hints and links.

use super::{Server, convert};
use serde_json::{Value, json};
use source::Sources;

/// JSON-RPC error: the request's parameters are not what the method needs.
const INVALID_PARAMS: i64 = -32602;

/// The protocol's error for a request that was valid but could not be done, such as renaming
/// something that cannot be renamed; the editor shows its message.
const REQUEST_FAILED: i64 = -32803;

impl Server {
    /// Answers a question about a place in a document: hover, go to definition or completion.
    /// A document the server does not know gets an empty answer, as one with nothing at the
    /// place would.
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
            "textDocument/definition" => {
                self.session
                    .definition(file, offset)
                    .map_or(Value::Null, |span| {
                        json!({
                            "uri": self.documents[span.file().index() as usize].uri,
                            "range": convert::range(&self.session, span),
                        })
                    })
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

    /// Answers `textDocument/inlayHint`: the inferred type of each variable in the document
    /// ([`Session::inlay_hints`](driver::Session::inlay_hints)). Every hint of the document is
    /// sent whatever range the editor asks for, since a document's hints cost one walk of its
    /// functions and the editor keeps those it shows. A document the server does not know has
    /// none. Once the editor has asked how the loops run, the line of each says so too.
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
        let types = self.session.inlay_hints(file);
        let types = types.iter().map(|hint| convert::inlay_hint(source, hint));
        Ok(Value::Array(
            types.chain(self.loops.hints(source)).collect(),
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
        let mut changes = serde_json::Map::new();
        for span in spans {
            let uri = &self.documents[span.file().index() as usize].uri;
            let edit = json!({"range": convert::range(&self.session, span), "newText": new_name});
            if let Value::Array(edits) = changes
                .entry(uri.clone())
                .or_insert_with(|| Value::Array(Vec::new()))
            {
                edits.push(edit);
            }
        }
        Ok(json!({"changes": changes}))
    }

    /// Answers `textDocument/codeLens`: a "Run test" link above each test of the document
    /// ([`Session::test_lenses`](driver::Session::test_lenses)), and above the program's `main` the
    /// link that shows how its loops run. The first names the command `baryon.runTest` with the
    /// test's full name; the VS Code extension registers that command and runs
    /// `baryon test -k <name>` in a terminal. The second names a command of the server's own.
    pub(super) fn lenses(&self, params: &Value) -> Result<Value, (i64, String)> {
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
        let tests = self.session.test_lenses(file).into_iter().map(|lens| {
            let command = json!({
                "title": "Run test",
                "command": "baryon.runTest",
                "arguments": [lens.name],
            });
            (lens.span, command)
        });
        let main = self.session.main_name(file);
        let links = tests.chain(main.map(|span| (span, self.loops.link())));
        Ok(links
            .map(|(span, command)| {
                json!({"range": convert::range(&self.session, span), "command": command})
            })
            .collect())
    }

    /// Answers `workspace/executeCommand`, whose one command is [`COMMAND`](super::loops::COMMAND):
    /// starts the build that says how the loops of the package run, as the editor has it now.
    pub(super) fn execute(&mut self, params: &Value) -> Result<Value, (i64, String)> {
        let command = params["command"].as_str().unwrap_or_default();
        if command != super::loops::COMMAND {
            return Err((
                INVALID_PARAMS,
                format!("`{command}` is not a command of the server"),
            ));
        }
        let files = self.documents.iter().map(|document| {
            let source = self.session.file(self.session.file_id(document.file));
            (source.name().to_owned(), source.text().to_owned())
        });
        let files = files.collect();
        self.show_loops(files);
        Ok(Value::Null)
    }
}
