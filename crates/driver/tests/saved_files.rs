//! A program compiles the writers of the picture formats that it saves (roadmap 2.61): the
//! compiler reads the endings from the names in the program's text, and keeps every writer where
//! one name is made as the program runs.

use driver::{Profile, Session};

/// Which of the writers of QOI, JPEG and GIF files are in the program whose `main` is `body`, for
/// an `image` and a `name` that comes from outside.
fn writers(body: &str) -> Result<Vec<&'static str>, String> {
    let module = compiled(body)?;
    Ok([
        "qoi_write.write_qoi",
        "jpeg_write.write_jpeg",
        "gif_write.gif_file",
    ]
    .into_iter()
    .filter(|writer| {
        (module.lines()).any(|line| line.starts_with("define ") && line.contains(writer))
    })
    .collect())
}

/// The module of the program whose `main` is `body`, as text.
fn compiled(body: &str) -> Result<String, String> {
    let program = format!(
        "import sys\nfrom io import BytesIO\nfrom pathlib import Path\n\nfrom images import \
         Image\nfrom images.editing import Editor\n\n\ndef main() -> Raises[None, OSError | \
         ValueError]:\n    image = \
         Image.new(\"RGB\", (2, 2))\n    name = sys.argv[1].copy()\n    {}\n",
        body.replace('\n', "\n    ")
    );
    let mut session = Session::new();
    session
        .add_file("main.byn", program)
        .map_err(|error| format!("{error:?}"))?;
    session
        .compile(None, Profile::Debug)
        .map_err(|errors| format!("{errors:?}"))
}

/// Every writer that [`writers`] looks for.
const ALL: [&str; 3] = [
    "qoi_write.write_qoi",
    "jpeg_write.write_jpeg",
    "gif_write.gif_file",
];

/// The ending counts wherever the text of the program has it: in the name itself, in capitals, in
/// a variable given once, at the end of an f-string, and as the format.
#[test]
fn a_name_in_the_programs_text_keeps_its_writer_alone() {
    for (body, found) in [
        ("image.save(\"a.png\")", &[][..]),
        ("image.save(\"folder.v2/a.QOI\")", &ALL[..1]),
        ("path = \"a.jpg\"\nimage.save(path)", &ALL[1..2]),
        (
            "for k in range(3):\n    image.save(f\"{name}{k}.gif\")",
            &ALL[2..],
        ),
        ("image.save(\"a.jpeg\")\nimage.save(\"b.qoi\")", &ALL[..2]),
        ("image.save(\"a.png\", format=\"JPEG\")", &ALL[1..2]),
        ("image.save(name, format=\"qoi\")", &ALL[..1]),
        ("file = BytesIO()\nimage.save(file, \"JPEG\")", &ALL[1..2]),
        ("print(image.size)", &[]),
    ] {
        assert_eq!(writers(body).as_deref(), Ok(found), "{body}");
    }
}

/// A name that comes from outside, one that a variable holds in turn with others, one that ends in
/// a value, in `/` or in `/.`, a format that is not known, and a `Path`: any of them may ask for any
/// format, whatever the others say.
#[test]
fn a_name_made_as_the_program_runs_keeps_every_writer() {
    for body in [
        "image.save(name)",
        "image.save(\"a.png\")\nimage.save(name)",
        "path = \"a.png\"\nif len(name) > 3:\n    path = \"a.qoi\"\nimage.save(path)",
        "for path in [\"a.png\", \"a.qoi\"]:\n    image.save(path)",
        "image.save(f\"a.{name}\")",
        "image.save(\"a.png\", format=name)",
        "image.save(Path(\"a.png\"))",
        "image.save(\"out/a.jpg/\")",
        "image.save(\"out/a.jpg/.\")",
        "image.save(f\"{name}/a.jpg/\")",
        "image.save(f\"{name}.\")",
    ] {
        assert_eq!(writers(body).as_deref(), Ok(&ALL[..]), "{body}");
    }
}

/// `Editor.save` gives its name to the library, which saves the picture, so the names of the
/// program's own calls count, and those of `Image.save` beside them. An `.xcf` file has a writer of
/// its own.
#[test]
fn an_editor_keeps_the_writers_that_its_program_names() -> Result<(), String> {
    for (body, found, has_layers) in [
        ("editor.save(\"a.png\")", &[][..], false),
        ("editor.save(\"a.JPG\", quality=90)", &ALL[1..2], false),
        ("editor.save(\"a.xcf\")", &[], true),
        (
            "editor.save(\"a.png\")\nimage.save(\"b.qoi\")",
            &ALL[..1],
            false,
        ),
        ("editor.save(name)", &ALL[..], true),
        ("image.save(name)\neditor.save(\"a.png\")", &ALL[..], true),
    ] {
        let body = format!("editor = Editor.from_image(image)\n{body}");
        assert_eq!(writers(&body)?, found, "{body}");
        let module = compiled(&body)?;
        let layers = (module.lines())
            .any(|line| line.starts_with("define ") && line.contains("xcf_write.written"));
        assert_eq!(layers, has_layers, "{body}");
    }
    Ok(())
}

/// What was left out panics with a message that asks for a report, should the compiler have missed
/// a way to ask for it; a program with every writer has no such message.
#[test]
fn a_writer_left_out_asks_for_a_report() {
    let message = "this picture's format was left out by the compiler; please report this as a \
                   bug in Baryon";
    let one = compiled("image.save(\"a.png\")");
    assert_eq!(one.map(|module| module.contains(message)), Ok(true));
    let all = compiled("image.save(name)");
    assert_eq!(all.map(|module| module.contains(message)), Ok(false));
}
