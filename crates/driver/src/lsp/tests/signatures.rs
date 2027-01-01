//! Signature help, as an editor asks for it and gets it.

use super::*;

/// The ways to call a function come with the places of their parameters, in UTF-16 code units,
/// and the one that the next argument is for.
#[test]
fn the_call_being_written_shows_what_it_takes() {
    let uri = "untitled:call";
    let text = "def scale(ψ: f64, by: f64 = 2.0) -> f64:\n    \"\"\"`ψ` times `by`.\"\"\"\n    \
                return ψ * by\n\n\ndef main():\n    print(scale(3.0, ))\n";
    let [shutdown, exit] = goodbye(5);
    let (_, replies) = session(&[
        initialize(None),
        open(uri, text),
        at(2, "textDocument/signatureHelp", uri, 6, 21),
        at(3, "textDocument/signatureHelp", uri, 6, 4),
        shutdown,
        exit,
    ]);
    assert_eq!(
        *result(&replies, 2),
        json!({
            "activeParameter": 1,
            "activeSignature": 0,
            "signatures": [{
                "label": "def scale(ψ: f64, by: f64 = ...) -> f64",
                "activeParameter": 1,
                "parameters": [{"label": [10, 16]}, {"label": [18, 31]}],
                "documentation": {"kind": "markdown", "value": "`ψ` times `by`."},
            }],
        })
    );
    assert_eq!(*result(&replies, 3), Value::Null);
}
