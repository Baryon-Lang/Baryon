//! Finding every use of a name and renaming it, as an editor asks for them and gets them.

use super::*;

/// The places come with their documents, and the definition among them unless the editor leaves
/// it out.
#[test]
fn every_use_is_listed_with_or_without_the_definition() {
    let uri = "untitled:uses";
    let text = "def half(x: f64) -> f64:\n    return x / 2\n\n\ndef main():\n    \
                print(half(x=half(3.0)))\n";
    let ask = |id: u32, line: u32, character: u32, declaration: bool| {
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "textDocument/references",
            "params": {
                "textDocument": {"uri": uri},
                "position": {"line": line, "character": character},
                "context": {"includeDeclaration": declaration},
            },
        })
    };
    let [shutdown, exit] = goodbye(6);
    let (_, replies) = session(&[
        initialize(None),
        open(uri, text),
        ask(2, 5, 11, true),
        ask(3, 5, 11, false),
        ask(4, 0, 9, true),
        ask(5, 2, 0, true),
        shutdown,
        exit,
    ]);
    let place = |line: u32, start: u32, end: u32| {
        json!({
            "uri": uri,
            "range": {
                "start": {"line": line, "character": start},
                "end": {"line": line, "character": end},
            },
        })
    };
    let calls = [place(5, 10, 14), place(5, 17, 21)];
    assert_eq!(
        *result(&replies, 2),
        json!([place(0, 4, 8), calls[0], calls[1]])
    );
    assert_eq!(*result(&replies, 3), json!(calls));
    assert_eq!(
        *result(&replies, 4),
        json!([place(0, 9, 10), place(1, 11, 12), place(5, 15, 16)])
    );
    assert_eq!(*result(&replies, 5), json!([]));
}

/// A rename answers with an edit of every place the variable is named, and a name that cannot
/// be renamed with an error the editor shows.
#[test]
fn rename_edits_every_use_or_says_why_not() {
    let uri = "file:///rename/main.byn";
    let text = "def main():\n    total = 1\n    print(total)\n";
    let rename = |id: u32, line: u32, character: u32| {
        request(
            id,
            "textDocument/rename",
            &json!({
                "textDocument": {"uri": uri},
                "position": {"line": line, "character": character},
                "newName": "accumulated",
            }),
        )
    };
    let [shutdown, exit] = goodbye(4);
    let (_, replies) = session(&[
        initialize(None),
        open(uri, text),
        rename(2, 2, 11),
        rename(3, 2, 5),
        shutdown,
        exit,
    ]);
    let replacement = |line: u32, character: u32| {
        json!({
            "range": {
                "start": {"line": line, "character": character},
                "end": {"line": line, "character": character + 5},
            },
            "newText": "accumulated",
        })
    };
    assert_eq!(
        result(&replies, 2),
        &json!({"changes": {uri: [replacement(1, 4), replacement(2, 10)]}})
    );
    let refused = replies
        .iter()
        .find(|reply| reply["id"] == json!(3))
        .unwrap();
    assert_eq!(
        refused["error"],
        json!({
            "code": -32803,
            "message": "this name is part of the language or its standard library",
        })
    );
}
