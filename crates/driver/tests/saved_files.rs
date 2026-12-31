//! A program compiles the writers of the picture formats that it saves (roadmap 2.61), and the
//! readers of the files with layers that its editors open (roadmap 2.64): the compiler reads the
//! endings from the names in the program's text, and keeps every one where one name is made as the
//! program runs.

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
         Image\nfrom images.editing import Editor\nfrom images.layers import Layer, \
         open_layers, save_layers\n\n\ndef main() -> Raises[None, OSError | ValueError]:\n    image = \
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

/// `Image.save_all` has a writer of WebP files only for a name that ends so or is made as the
/// program runs, and asks for no other: what it gets says nothing about the names that
/// `Image.save` gets.
#[test]
fn an_animation_keeps_the_writer_that_its_name_says() -> Result<(), String> {
    for (body, is_webp, has_others) in [
        ("Image.save_all(\"a.gif\", [image])", false, false),
        ("Image.save_all(\"a.webp\", [image])", true, false),
        ("Image.save_all(\"a.webp\", [image], [40])", true, false),
        ("Image.save_all(name, [image])", true, false),
        (
            "Image.save_all(\"a.gif\", [image.copy()])\nimage.save(\"a.webp\")",
            true,
            false,
        ),
        (
            "Image.save_all(\"a.gif\", [image.copy()])\nimage.save(name)",
            true,
            true,
        ),
    ] {
        let module = compiled(body)?;
        let has = |writer: &str| {
            (module.lines()).any(|line| line.starts_with("define ") && line.contains(writer))
        };
        assert_eq!(has("webp_write.write_webp"), is_webp, "{body}");
        assert_eq!(has("qoi_write.write_qoi"), has_others, "{body}");
    }
    Ok(())
}

/// The functions that write a file with layers: Photoshop's and GIMP's.
const LAYERS: [&str; 2] = ["psd_write.save_photoshop", "xcf_write.save_xcf"];

/// `Editor.save` gives its name to the library, which saves the picture, so the names of the
/// program's own calls count, and those of `Image.save` beside them. The two formats with layers
/// have writers of their own.
#[test]
fn an_editor_keeps_the_writers_that_its_program_names() -> Result<(), String> {
    for (body, found, layered) in [
        ("editor.save(\"a.png\")", &[][..], &LAYERS[..0]),
        ("editor.save(\"a.JPG\", quality=90)", &ALL[1..2], &[]),
        ("editor.save(\"a.xcf\")", &[], &LAYERS[1..]),
        ("editor.save(\"a.PSB\")", &[], &LAYERS[..1]),
        (
            "editor.save(\"a.png\")\nimage.save(\"b.qoi\")",
            &ALL[..1],
            &[],
        ),
        ("editor.save(name)", &ALL[..], &LAYERS[..]),
        (
            "image.save(name)\neditor.save(\"a.png\")",
            &ALL[..],
            &LAYERS[1..],
        ),
    ] {
        let body = format!("editor = Editor.from_image(image)\n{body}");
        assert_eq!(writers(&body)?, found, "{body}");
        let module = compiled(&body)?;
        let has = |writer: &&&str| {
            (module.lines()).any(|line| line.starts_with("define ") && line.contains(**writer))
        };
        let kept: Vec<&str> = LAYERS.iter().filter(has).copied().collect();
        assert_eq!(kept, layered, "{body}");
    }
    Ok(())
}

/// `Editor.open` picks the readers of files with layers by the end of the name, so a program has them
/// only where one of its names ends so or is made as it runs. Saving such a file asks for no reader,
/// and `open_layers`, which looks at what is in the file, keeps them whatever the names.
#[test]
fn an_editor_keeps_the_readers_that_its_program_names() -> Result<(), String> {
    for (body, is_read) in [
        ("Editor.open(\"a.png\")", false),
        ("Editor.open(path=\"a.JPG\").save(\"b.xcf\")", false),
        ("Editor.open(\"a.xcf\")", true),
        ("Editor.open(\"a.PSD\")", true),
        ("Editor.open(\"a.png\")\nEditor.open(\"a.psb\")", true),
        ("Editor.open(name)", true),
        ("Editor.open(\"a.png\")\nopen_layers(\"b.png\")", true),
    ] {
        let module = compiled(body)?;
        for reader in ["psd_read.read_psd", "xcf_read.read_xcf"] {
            let has =
                (module.lines()).any(|line| line.starts_with("define ") && line.contains(reader));
            assert_eq!(has, is_read, "{reader} in {body}");
        }
    }
    Ok(())
}

/// `save_layers` compiles the writer of Photoshop files for a name that ends so, or that is made as
/// the program runs, and never one of `Image.save`.
#[test]
fn a_file_with_layers_keeps_the_writer_of_its_format() {
    for (path, has_writer) in [
        ("\"a.xcf\"", false),
        ("\"a.psd\"", true),
        ("\"a.PSB\"", true),
        ("name", true),
        ("f\"{name}.xcf\"", false),
    ] {
        let body = format!(
            "image.save(\"a.png\")\nlayers = [Layer(image)]\nsave_layers({path}, layers, (2, 2))"
        );
        let module = compiled(&body).unwrap_or_default();
        let has = |writer: &str| {
            (module.lines()).any(|line| line.starts_with("define ") && line.contains(writer))
        };
        assert!(has("xcf_write.save_xcf"), "{path}");
        assert_eq!(has("psd_write.save_photoshop"), has_writer, "{path}");
        assert!(!has(ALL[0]), "{path}");
    }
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
