//! Quick fixes, as an editor asks for them and gets them.

use super::*;

/// A `textDocument/codeAction` request for the cursor at `line` and `character` of `uri`.
fn actions_at(id: u32, uri: &str, line: u32, character: u32) -> Value {
    let place = json!({"line": line, "character": character});
    request(
        id,
        "textDocument/codeAction",
        &json!({
            "textDocument": {"uri": uri},
            "range": {"start": place, "end": place},
            "context": {"diagnostics": []},
        }),
    )
}

/// The editor is offered the fix where the error is shown, with edits at the place they go,
/// another line here, and nothing anywhere else.
#[test]
fn a_fix_is_offered_where_its_diagnostic_is() {
    let uri = "untitled:moves";
    let text = "def main() -> None:\n    ψ = [1]\n    b = ψ\n    print(ψ, b)\n";
    let [shutdown, exit] = goodbye(5);
    let (_, replies) = session(&[
        initialize(None),
        open(uri, text),
        actions_at(2, uri, 3, 10),
        actions_at(3, uri, 1, 4),
        actions_at(4, "untitled:other", 0, 0),
        shutdown,
        exit,
    ]);
    let published = replies
        .iter()
        .find(|reply| reply["method"] == "textDocument/publishDiagnostics")
        .unwrap();
    assert_eq!(
        *result(&replies, 2),
        json!([{
            "title": "Write `b = ψ.copy()`",
            "kind": "quickfix",
            "isPreferred": true,
            "diagnostics": [published["params"]["diagnostics"][0]],
            "edit": {"changes": {uri: [{
                "range": {
                    "start": {"line": 2, "character": 8},
                    "end": {"line": 2, "character": 9},
                },
                "newText": "ψ.copy()",
            }]}},
        }])
    );
    assert_eq!(*result(&replies, 3), json!([]));
    assert_eq!(*result(&replies, 4), json!([]));
}

#[test]
fn a_request_without_a_range_is_refused() {
    let request = request(
        2,
        "textDocument/codeAction",
        &json!({"textDocument": {"uri": "untitled:a"}}),
    );
    let (_, replies) = session(&[initialize(None), request]);
    let reply = replies.iter().find(|reply| reply["id"] == 2).unwrap();
    assert_eq!(
        reply["error"],
        json!({
            "code": -32602,
            "message": "`textDocument/codeAction` needs a document and a range",
        })
    );
}
