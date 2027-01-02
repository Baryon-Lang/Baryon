//! How the loops run, in the editor: sessions in which the server builds the program.

use super::*;
use std::io::{BufReader, PipeReader, PipeWriter};
use std::thread::JoinHandle;

/// The program's only file.
const URI: &str = "file:///scratch/main.byn";

/// A program with one loop, in line 3, that runs one element at a time, whatever `clang` is used.
const TEXT: &str = "def last(xs: Array[f64, 1]) -> f64:\n    kept = 0.0\n    for x in xs:\n        \
    kept = 0.5 * kept + x\n    return kept\n\n\ndef main():\n    \
    print(last(Array.linspace(0.0, 1.0, 1000001)))\n";

/// An editor that talks to a server while it runs.
struct Editor {
    /// What the server reads.
    input: PipeWriter,
    /// What the server writes.
    output: BufReader<PipeReader>,
    /// The server.
    server: JoinHandle<io::Result<u8>>,
}

impl Editor {
    /// An editor that can be asked to refresh its hints and links, with `text` open in `main.byn`.
    fn new(text: &str) -> Self {
        let (read, input) = io::pipe().unwrap();
        let (output, written) = io::pipe().unwrap();
        let mut editor = Self {
            input,
            output: BufReader::new(output),
            server: thread::spawn(move || serve(BufReader::new(read), written)),
        };
        let refreshes = json!({"refreshSupport": true});
        let workspace = json!({"inlayHint": refreshes, "codeLens": refreshes});
        let params = json!({"rootUri": null, "capabilities": {"workspace": workspace}});
        editor.ask(1, "initialize", &params);
        editor.send(&open(URI, text));
        editor
    }

    /// Sends `message`.
    fn send(&mut self, message: &Value) {
        transport::write(&mut self.input, message).unwrap();
    }

    /// The server's next message for which `wanted` holds.
    fn next(&mut self, wanted: impl Fn(&Value) -> bool) -> Value {
        loop {
            let body = transport::read(&mut self.output).unwrap().unwrap();
            let message = serde_json::from_slice(&body).unwrap();
            if wanted(&message) {
                return message;
            }
        }
    }

    /// The result of the request `method`, numbered `id`.
    fn ask(&mut self, id: u32, method: &str, params: &Value) -> Value {
        self.send(&request(id, method, params));
        self.next(|message| message["id"] == id)["result"].take()
    }

    /// The hints at the end of the lines of `main.byn` that say how a loop runs: those with a
    /// tooltip.
    fn remarks(&mut self, id: u32) -> Vec<Value> {
        let document = json!({"textDocument": {"uri": URI}});
        let hints = self.ask(id, "textDocument/inlayHint", &document);
        let hints = hints.as_array().unwrap().iter();
        hints
            .filter(|hint| hint["tooltip"].is_string())
            .cloned()
            .collect()
    }

    /// The title of the only link of `main.byn`.
    fn link(&mut self, id: u32) -> Value {
        let document = json!({"textDocument": {"uri": URI}});
        let links = self.ask(id, "textDocument/codeLens", &document);
        assert_eq!(links.as_array().unwrap().len(), 1);
        links[0]["command"]["title"].clone()
    }

    /// Asks how the loops run, as the link does, and waits for the build to end: until the server
    /// asks for a request for the links, which it also does once before it answers.
    fn show_loops(&mut self, id: u32) {
        let params = json!({"command": "baryon.showLoops"});
        self.send(&request(id, "workspace/executeCommand", &params));
        let refresh = |message: &Value| message["method"] == "workspace/codeLens/refresh";
        self.next(refresh);
        assert_eq!(
            self.next(|message| message["id"] == id)["result"],
            json!(null)
        );
        let refresh = self.next(refresh);
        self.send(&json!({"jsonrpc": "2.0", "id": refresh["id"], "result": null}));
    }

    /// Ends the session and returns the exit status.
    fn end(mut self) -> u8 {
        let [shutdown, exit] = goodbye(99);
        self.send(&shutdown);
        self.send(&exit);
        self.server.join().unwrap().unwrap()
    }
}

/// The remark stands at the end of its loop's line, goes when the file changes and comes back when
/// the change is undone.
#[test]
fn a_loops_line_says_how_it_runs() {
    let mut editor = Editor::new(TEXT);
    assert_eq!(editor.link(2), "Show how the loops run");
    assert_eq!(editor.remarks(3), Vec::<Value>::new());
    editor.show_loops(4);
    let message = "this loop runs one element at a time, because each pass needs the `kept` of the pass before";
    let remark = [json!({
        "position": {"line": 2, "character": 16},
        "label": message,
        "tooltip": message,
        "paddingLeft": true,
    })];
    assert_eq!(editor.remarks(5), remark);
    assert_eq!(editor.link(6), "Show how the loops run");
    editor.send(&change(URI, &TEXT.replace("0.5", "0.25")));
    assert_eq!(editor.remarks(7), Vec::<Value>::new());
    editor.send(&change(URI, TEXT));
    assert_eq!(editor.remarks(8), remark);
    assert_eq!(editor.end(), 0);
}

/// A program with errors has no remarks, and the editor says why.
#[test]
fn a_program_with_errors_is_not_built() {
    let mut editor = Editor::new("def main():\n    print(missing)\n");
    editor.show_loops(2);
    let shown = editor.next(|message| message["method"] == "window/showMessage");
    assert_eq!(
        shown["params"]["message"],
        "baryon: how the loops run shows once the program has no errors"
    );
    assert_eq!(editor.end(), 0);
}

/// A command that the server does not have is refused.
#[test]
fn an_unknown_command_is_refused() {
    let params = json!({"command": "baryon.runTest"});
    let (_, replies) = session(&[
        initialize(None),
        request(2, "workspace/executeCommand", &params),
    ]);
    assert_eq!(
        replies[1]["error"],
        json!({"code": -32602, "message": "`baryon.runTest` is not a command of the server"})
    );
}
