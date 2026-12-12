//! Tests of writing HDF5 files: each scenario in the driver's `tests/fixtures/hdf5/writes.txt`
//! is a list of changes, applied here change by change to an open file, and the file must have
//! the size and digest of the one h5py 3.16 wrote with the same calls (`README.md` there holds
//! the script).

use super::*;
use std::fs;

/// The scenarios: each one's name, size, digest and log.
fn scenarios() -> Vec<(String, u64, u64, Vec<String>)> {
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../driver/tests/fixtures/hdf5/writes.txt"
    ))
    .unwrap();
    let mut scenarios = Vec::new();
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        if let Some(head) = line.strip_prefix("== ") {
            let fields: Vec<&str> = head.split(' ').collect();
            scenarios.push((
                fields[0].to_owned(),
                fields[1].parse().unwrap(),
                u64::from_str_radix(fields[2], 16).unwrap(),
                Vec::new(),
            ));
        } else if !line.is_empty() {
            scenarios.last_mut().unwrap().3.push(line.to_owned());
        }
    }
    scenarios
}

/// The 64-bit FNV-1a digest of `bytes`.
fn digest(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The values the scenarios give a dataset `line` makes: 0, 1, 2 and so on in its element
/// type, little-endian.
fn values(line: &str) -> Vec<u8> {
    let fields: Vec<&str> = line.split('\t').collect();
    if fields[0] != "D" {
        return Vec::new();
    }
    let count: u64 = lengths(fields[3]).unwrap().iter().product();
    let element = Element::parse(fields[2]).unwrap();
    let mut bytes = Vec::new();
    for value in 0..count {
        match element {
            #[expect(clippy::cast_precision_loss, reason = "small test values")]
            Element::Float(4) => bytes.extend_from_slice(&(value as f32).to_le_bytes()),
            #[expect(clippy::cast_precision_loss, reason = "small test values")]
            Element::Float(_) => bytes.extend_from_slice(&(value as f64).to_le_bytes()),
            Element::Signed(size) | Element::Unsigned(size) => {
                bytes.extend_from_slice(&value.to_le_bytes()[..usize::from(size)]);
            }
        }
    }
    bytes
}

/// A path for one scenario's file, named after it and this process.
fn file(name: &str) -> String {
    let path = std::env::temp_dir().join(format!(
        "baryon-hdf5-write-{}-{name}.h5",
        std::process::id()
    ));
    path.to_str().unwrap().to_owned()
}

/// The file the changes `log` make, each with its values in `given`, written change by change
/// to an open file at `path`, which is then removed; and whether the lines the changes gave
/// back describe the file as reading it does, in any order.
fn written(path: &str, log: &[&str], given: &[Vec<u8>]) -> (Vec<u8>, bool) {
    let mut file = WritingFile::create(path).unwrap();
    let mut lines = vec!["G\t/".to_owned()];
    for (line, values) in log.iter().zip(given) {
        lines.extend(file.change(line, values).unwrap());
    }
    drop(file);
    let bytes = fs::read(path).unwrap();
    let mut read = super::super::describe(&super::super::read_file(path).unwrap());
    fs::remove_file(path).unwrap();
    // An attribute set again is described again; the last line for it holds.
    let mut kept: Vec<String> = Vec::new();
    for line in lines.into_iter().rev() {
        // An attribute is its owner's path and its name, fields 1 and 4.
        let key = |line: &str| {
            let fields: Vec<&str> = line.split('\t').collect();
            (fields[1].to_owned(), fields[4].to_owned())
        };
        let same = |other: &String| other.starts_with("A\t") && key(other) == key(&line);
        if !(line.starts_with("A\t") && kept.iter().any(same)) {
            kept.push(line);
        }
    }
    kept.sort();
    read.sort();
    (bytes, kept == read)
}

/// The file the changes `log` make, built in memory at once from the emulation: every
/// structure, and each dataset's values from `given`, zeros everywhere else. What the open
/// file writes change by change must come to the same bytes.
fn encoded(log: &[&str], given: &[Vec<u8>]) -> Vec<u8> {
    let mut writer = Writer::new();
    let mut made = Vec::new();
    for (line, values) in log.iter().zip(given) {
        if let Some(index) = apply(&mut writer, parse(line).unwrap()).unwrap() {
            made.push((index, values));
        }
    }
    let (end, mut structures) = writer.encode();
    for (index, values) in made {
        structures.extend(
            disk::place(&writer.objects[index].kind, values)
                .into_iter()
                .map(|(address, bytes)| (address, bytes.into_owned())),
        );
    }
    let mut bytes = vec![0; header::to_usize(end)];
    for (address, block) in structures {
        let start = header::to_usize(address);
        bytes[start..start + block.len()].copy_from_slice(&block);
    }
    bytes
}

#[test]
fn every_scenario_matches_h5py_byte_for_byte() {
    let mut failures = Vec::new();
    for (name, size, expected, log) in scenarios() {
        // A `V` line holds the values of the line before it, a gzip dataset's deflated chunks
        // as h5py deflated them; other datasets' values are made by `values`.
        let mut lines: Vec<&str> = Vec::new();
        let mut given: Vec<Vec<u8>> = Vec::new();
        for line in &log {
            if let Some(hex) = line.strip_prefix("V\t") {
                *given.last_mut().unwrap() = from_hex(hex).unwrap();
            } else {
                lines.push(line);
                given.push(values(line));
            }
        }
        // Written change by change, as a program writes them, which also shows that only
        // what each change touched needed writing: the same bytes as the whole file encoded
        // at once.
        let (bytes, described) = written(&file(&name), &lines, &given);
        if !described {
            failures.push(format!("{name}: the changes described another file"));
        }
        if bytes != encoded(&lines, &given) {
            failures.push(format!(
                "{name}: the changes wrote other bytes than the whole file"
            ));
        }
        if (bytes.len() as u64, digest(&bytes)) != (size, expected) {
            failures.push(format!(
                "{name}: {} bytes, digest {:016x}",
                bytes.len(),
                digest(&bytes)
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The message of the failure the change that is the last of `log` meets, with `last` as
/// its values.
fn refusal(name: &str, log: &[&str], last: &[u8]) -> String {
    // Its own prefix keeps its file apart from a scenario's of the same name, whose test runs
    // in another thread of this process at the same time.
    let path = file(&format!("refused-{name}"));
    let mut file = WritingFile::create(&path).unwrap();
    let (last_line, before) = log.split_last().unwrap();
    for line in before {
        file.change(line, &values(line)).unwrap();
    }
    let bytes = fs::read(&path).unwrap();
    let failure = file.change(last_line, last).unwrap_err();
    // A refused change leaves the file, and the open file, as they were: the next change
    // writes what it would have written without the refused one.
    assert_eq!(fs::read(&path).unwrap(), bytes);
    file.change("G\tafter", &[]).unwrap();
    let mut expected = before.to_vec();
    expected.push("G\tafter");
    let given: Vec<Vec<u8>> = expected.iter().map(|line| values(line)).collect();
    assert_eq!(fs::read(&path).unwrap(), encoded(&expected, &given));
    drop(file);
    fs::remove_file(&path).unwrap();
    let ChangeFailure::Refused(message) = failure else {
        panic!("{failure:?}");
    };
    message
}

#[test]
fn a_name_already_taken_is_refused_as_h5py_refuses_it() {
    assert_eq!(
        refusal("taken", &["G\tg", "G\tg"], &[]),
        "Unable to synchronously create group (name already exists)"
    );
    assert_eq!(
        refusal("taken_by_a_group", &["G\tg", "D\tg\t<f8\t1"], &[0; 8]),
        "Unable to synchronously create dataset (name already exists)"
    );
}

#[test]
fn a_member_of_a_dataset_is_refused() {
    assert_eq!(
        refusal("under", &["D\tx\t<f8\t1", "G\tx/b"], &[]),
        "Unable to synchronously create group (message type not found)"
    );
}

#[test]
fn values_that_do_not_fill_the_dataset_are_refused() {
    assert_eq!(
        refusal("short", &["D\tx\t<f8\t2"], &[0; 8]),
        "the dataset holds 16 bytes of values, not 8"
    );
}

#[test]
fn a_line_the_log_does_not_hold_is_refused() {
    assert_eq!(
        refusal("unknown", &["X\tx"], &[]),
        "not a change to an HDF5 file: \"X\\tx\""
    );
    assert_eq!(refusal("type", &["D\tx\t>f8\t2"], &[]), "an element type");
    assert_eq!(
        refusal("length", &["D\tx\t<f8\ttwo"], &[]),
        "not a length: \"two\""
    );
}

#[test]
fn chunks_h5py_refuses_are_refused() {
    let line = |chunk: &str| format!("D\tx\t<f8\t10\t{chunk}\t");
    assert_eq!(
        refusal("wide", &[&line("20")], &[]),
        "Chunk shape must not be greater than data shape in any dimension. \
         (20,) is not compatible with (10,)"
    );
    assert_eq!(
        refusal("rank", &[&line("2,2")], &[]),
        "'chunks' must have same rank as dataset shape"
    );
    assert_eq!(
        refusal("zero", &[&line("0")], &[]),
        "All chunk dimensions must be positive (all chunk dimensions must be positive)"
    );
    assert_eq!(
        refusal("scalar", &["D\tx\t<f8\t\t\tshuffle"], &[]),
        "Scalar datasets don't support chunk/filter options"
    );
    assert_eq!(
        refusal("filter", &["D\tx\t<f8\t10\t\tszip"], &[]),
        "not a filter: \"szip\""
    );
}

#[test]
fn the_written_file_reads_back() {
    let path = file("reads");
    let log = ["G\truns", "D\truns/t\t<i4\t2,2", "A\truns/t\tunits\tstr\tK"];
    let mut writing = WritingFile::create(&path).unwrap();
    let mut lines = vec!["G\t/".to_owned()];
    for line in log {
        lines.extend(writing.change(line, &values(line)).unwrap());
    }
    let file = super::super::read_file(&path).unwrap();
    fs::remove_file(&path).unwrap();
    let expected = [
        "G\t/",
        "G\t/runs",
        "D\t/runs/t\t<i4\t2,2",
        "A\t/runs/t\tstr\t\tunits\tK",
    ];
    assert_eq!(super::super::describe(&file), expected);
    assert_eq!(lines, expected);
}

#[test]
fn a_change_describes_the_groups_on_the_way() {
    let path = file("ways");
    let mut writing = WritingFile::create(&path).unwrap();
    assert_eq!(
        writing.change("G\ta/b/", &[]).unwrap(),
        ["G\t/a", "G\t/a/b"]
    );
    let lines = writing.change("D\ta/c/d/x\t|u1\t", &[7]).unwrap();
    assert_eq!(lines, ["G\t/a/c", "G\t/a/c/d", "D\t/a/c/d/x\t|u1\t"]);
    drop(writing);
    fs::remove_file(&path).unwrap();
}

#[test]
fn an_int_or_a_float_is_stored_as_h5py_stores_pythons() {
    let path = file("python");
    let mut writing = WritingFile::create(&path).unwrap();
    let int = writing.change("A\t\tcount\tint\t-3", &[]).unwrap();
    let float = writing.change("A\t/\tscale\tfloat\t0.1", &[]).unwrap();
    let small = writing.change("A\t\tsmall\t<f4\t2", &[0, 0, 0xc0, 0x3f, 0, 0, 0x20, 0x41]);
    let wide = writing
        .change("A\t\twide\t<i2\t", &(-2_i16).to_le_bytes())
        .unwrap();
    assert_eq!(int, ["A\t/\tint\t\tcount\t-3"]);
    assert_eq!(float, ["A\t/\tfloat\t\tscale\t0.1"]);
    assert_eq!(small.unwrap(), ["A\t/\tfloat\t2\tsmall\t1.5\t10.0"]);
    assert_eq!(wide, ["A\t/\tint\t\twide\t-2"]);
    let failure = writing.change("A\t\tcount\tint\tmany", &[]).unwrap_err();
    assert!(matches!(failure, ChangeFailure::Refused(_)), "{failure:?}");
    drop(writing);
    let file = super::super::read_file(&path).unwrap();
    fs::remove_file(&path).unwrap();
    let mut read = super::super::describe(&file);
    read.sort();
    assert_eq!(
        read,
        [
            "A\t/\tfloat\t\tscale\t0.1",
            "A\t/\tfloat\t2\tsmall\t1.5\t10.0",
            "A\t/\tint\t\tcount\t-3",
            "A\t/\tint\t\twide\t-2",
            "G\t/",
        ]
    );
}

/// `bytes` as a zlib stream of one stored block, not compressed: valid deflated data, but
/// not the bytes h5py's zlib makes.
fn stored_zlib(bytes: &[u8]) -> Vec<u8> {
    let length = u16::try_from(bytes.len()).unwrap();
    let mut stream = vec![0x78, 0x01, 0x01];
    stream.extend_from_slice(&length.to_le_bytes());
    stream.extend_from_slice(&(!length).to_le_bytes());
    stream.extend_from_slice(bytes);
    let (mut low, mut high) = (1_u32, 0_u32);
    for &byte in bytes {
        low = (low + u32::from(byte)) % 65521;
        high = (high + low) % 65521;
    }
    stream.extend_from_slice(&((high << 16) | low).to_be_bytes());
    stream
}

#[test]
fn chunks_deflated_by_another_zlib_read_back() {
    // Ten doubles in chunks of four, the last chunk padded with zeros, each chunk deflated as
    // one stored block: what card 35 promises for gzip, a file readable whatever zlib made
    // its chunks.
    let path = file("deflated");
    let ten: Vec<Vec<u8>> = values("D\tz\t<f8\t10")
        .chunks(32)
        .map(|chunk| {
            let mut chunk = chunk.to_vec();
            chunk.resize(32, 0);
            stored_zlib(&chunk)
        })
        .collect();
    let sizes: Vec<String> = ten.iter().map(|chunk| chunk.len().to_string()).collect();
    let line = format!("D\tz\t<f8\t10\t4\tgzip=4,fletcher32\t{}", sizes.join(","));
    WritingFile::create(&path)
        .unwrap()
        .change(&line, &ten.concat())
        .unwrap();
    let file = super::super::read_file(&path).unwrap();
    let dataset = file.find("/z").unwrap().dataset.as_ref().unwrap();
    let mut memory = vec![0; 80];
    let mut inflate = |stream: &[u8]| -> Result<Vec<u8>, String> {
        let length = usize::from(u16::from_le_bytes([stream[3], stream[4]]));
        Ok(stream[7..7 + length].to_vec())
    };
    super::super::values::read_dataset(
        &path,
        &file,
        ("z", dataset, &[]),
        crate::files::fits::Pixel::F64,
        &mut memory,
        &mut inflate,
    )
    .unwrap();
    fs::remove_file(&path).unwrap();
    assert_eq!(memory, values("D\tz\t<f8\t10"));
}

#[test]
fn an_attributes_numbers_may_come_with_the_change() {
    // The same attribute twice: its bytes in the line, then given as a dataset's values.
    let lines = ["D\tx\t<f8\t1", "A\tx\tscale\t<f8\t\t000000000000f83f"];
    let given: Vec<Vec<u8>> = lines.iter().map(|line| values(line)).collect();
    let path = file("numbers");
    let mut writing = WritingFile::create(&path).unwrap();
    writing.change(lines[0], &given[0]).unwrap();
    writing
        .change("A\tx\tscale\t<f8\t", &1.5_f64.to_le_bytes())
        .unwrap();
    let failure = writing.change("A\tx\tscale\t<f8\t2", &[0; 8]).unwrap_err();
    assert!(
        matches!(&failure, ChangeFailure::Refused(message)
            if message == "the attribute holds 16 bytes of values, not 8"),
        "{failure:?}"
    );
    drop(writing);
    let bytes = fs::read(&path).unwrap();
    fs::remove_file(&path).unwrap();
    assert_eq!(bytes, encoded(&lines, &given));
}

#[test]
fn a_checksum_whose_sums_are_all_ones_reads_back() {
    // Two bytes of 255 make one word of 0xffff, so both Fletcher-32 sums are 0xffff and the
    // stored checksum is 0xffffffff, as h5py writes it. A reader that reduced the sums modulo
    // 65535 would get 0 and refuse the chunk (roadmap 1.9.89, Neon's 1.9.601).
    let path = file("all-ones");
    WritingFile::create(&path)
        .unwrap()
        .change("D\tf\t|u1\t2\t2\tfletcher32", &[255, 255])
        .unwrap();
    let stored = fs::read(&path).unwrap();
    assert!(stored.windows(6).any(|bytes| bytes == [255; 6]));
    let file = super::super::read_file(&path).unwrap();
    let dataset = file.find("/f").unwrap().dataset.as_ref().unwrap();
    let mut memory = vec![0; 16];
    let mut inflate = |_: &[u8]| -> Result<Vec<u8>, String> { unreachable!() };
    super::super::values::read_dataset(
        &path,
        &file,
        ("f", dataset, &[]),
        crate::files::fits::Pixel::F64,
        &mut memory,
        &mut inflate,
    )
    .unwrap();
    fs::remove_file(&path).unwrap();
    assert_eq!(
        memory,
        [255.0_f64.to_le_bytes(), 255.0_f64.to_le_bytes()].concat()
    );
}

#[test]
fn a_dot_part_names_the_group_it_is_in() {
    let path = file("dots");
    let log = [
        "D\t./temp\t|u1\t",
        "G\t/./a/./b",
        "D\tb/./d/c\t|u1\t",
        "D\ta/./x\t|u1\t",
        "A\t./temp\tunits\tstr\tK",
    ];
    let mut writing = WritingFile::create(&path).unwrap();
    let mut lines = vec!["G\t/".to_owned()];
    for line in log {
        lines.extend(writing.change(line, &[7]).unwrap());
    }
    let file = super::super::read_file(&path).unwrap();
    fs::remove_file(&path).unwrap();
    let expected = [
        "G\t/",
        "D\t/temp\t|u1\t",
        "G\t/a",
        "G\t/a/b",
        "G\t/b",
        "G\t/b/d",
        "D\t/b/d/c\t|u1\t",
        "D\t/a/x\t|u1\t",
        "A\t/temp\tstr\t\tunits\tK",
    ];
    assert_eq!(lines, expected);
    let read = super::super::describe(&file);
    assert!(read.len() == expected.len() && read.iter().all(|line| expected.contains(&&**line)));
}

#[test]
fn a_dot_h5py_refuses_is_refused() {
    // HDF5 makes a dataset's groups on the way one at a time, and looks a `.` after one this
    // change makes up as a group to make; after a group that is there already it is not refused.
    for (name, line, what) in [
        ("dot", "G\t.", "group"),
        ("dot_last", "D\ta/.\t|u1\t", "dataset"),
        ("dot_new", "D\ta/./b\t|u1\t", "group"),
    ] {
        let taken = format!("Unable to synchronously create {what} (name already exists)");
        assert_eq!(refusal(name, &[line], &[7]), taken);
    }
    let path = file("dot_old");
    let mut writing = WritingFile::create(&path).unwrap();
    writing.change("G\ta", &[]).unwrap();
    assert_eq!(
        writing.change("D\ta/./b\t|u1\t", &[7]).unwrap(),
        ["D\t/a/b\t|u1\t"]
    );
    drop(writing);
    fs::remove_file(&path).unwrap();
}
