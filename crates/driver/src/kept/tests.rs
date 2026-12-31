//! What a folder of kept programs holds, gives back and removes. The behaviour a user sees is
//! tested in `tests/build/kept_programs.rs`.

use super::*;
use crate::BuildOptions;
use driver::Profile;
use std::collections::HashSet;
use std::thread;

/// An empty cache folder for the test `name`.
fn cache(name: &str) -> PathBuf {
    let folder = env::temp_dir().join(format!("baryon-kept-{name}-{}", process::id()));
    let _ = fs::remove_dir_all(&folder);
    DirBuilder::new().mode(0o700).create(&folder).unwrap();
    folder
}

/// The options of a plain build for `profile`.
fn options(profile: Profile) -> BuildOptions {
    BuildOptions {
        profile,
        blas: false,
        timings: false,
        warnings_are_errors: false,
    }
}

/// What a debug build of a package whose `main.byn` holds `text` depends on.
fn inputs(text: &str) -> Inputs {
    let files = [("main.byn".to_owned(), text.to_owned())];
    // A test has no runtime beside it, so its stamp is that of a file made here. Only one of the
    // tests that run at once makes it: a second would change the stamp under the first.
    let compiler = env::current_exe().unwrap();
    let runtime = compiler.with_file_name("libruntime.a");
    if let Err(error) = File::create_new(&runtime) {
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
    }
    Inputs::gather(Path::new("/work/sim"), &files, options(Profile::Debug)).unwrap()
}

/// Keeps a program of `size` bytes built from `text`, last used `hours` ago.
fn keep(programs: &Programs, text: &str, size: usize, hours: u64) {
    let built = programs.folder.with_extension("built");
    fs::write(&built, vec![0; size]).unwrap();
    programs.keep(&inputs(text), &built, stamp(&built).as_deref());
    let listed = programs.place(&inputs(text)).join(INPUTS);
    if let Ok(file) = File::open(listed) {
        let ago = Duration::from_hours(hours);
        file.set_modified(SystemTime::now() - ago).unwrap();
    }
}

#[test]
fn a_program_is_found_by_exactly_its_inputs() {
    let programs = Programs::within(&cache("found"), 1 << 20).unwrap();
    assert!(programs.find(&inputs("a")).is_none());
    keep(&programs, "a", 100, 0);
    let kept = programs.find(&inputs("a")).unwrap();
    assert_eq!(fs::read(&kept.program).unwrap().len(), 100);
    assert!(programs.find(&inputs("b")).is_none());
    assert_eq!(fs::read_dir(&programs.folder).unwrap().count(), 1);
}

#[test]
fn the_ones_used_longest_ago_make_room() {
    let one = inputs("a").bytes().len() as u64 + 1000;
    let programs = Programs::within(&cache("room"), 5 * one).unwrap();
    for (text, hours) in [("a", 5), ("b", 9), ("c", 7), ("d", 1), ("e", 3)] {
        keep(&programs, text, 1000, hours);
    }
    // Finding a program is a use.
    drop(programs.find(&inputs("b")).unwrap());
    keep(&programs, "f", 1000, 0);
    let kept = |text: &str| programs.find(&inputs(text)).is_some();
    assert!(!kept("c"));
    assert!(["a", "b", "d", "e", "f"].into_iter().all(kept));
}

#[test]
fn a_running_program_stays() {
    let one = inputs("a").bytes().len() as u64 + 1000;
    let programs = Programs::within(&cache("running"), 4 * one).unwrap();
    for (text, hours) in [("a", 9), ("b", 5), ("c", 4), ("d", 3)] {
        keep(&programs, text, 1000, hours);
    }
    let running = programs.find(&inputs("a")).unwrap();
    let listed = programs.place(&inputs("a")).join(INPUTS);
    let long_ago = SystemTime::now() - Duration::from_hours(99);
    File::open(listed).unwrap().set_modified(long_ago).unwrap();
    keep(&programs, "e", 1000, 0);
    assert!(running.program.is_file());
    assert!(programs.find(&inputs("b")).is_none());
}

/// On NFS a lock for one process alone is given only on a file open for writing.
#[test]
fn a_lock_is_taken_on_a_file_open_for_writing() {
    let path = cache("lock").join(INPUTS);
    fs::write(&path, "ab").unwrap();
    let held = lock_alone(&path).unwrap();
    held.0.set_len(1).unwrap();
    assert!(lock_alone(&path).is_err(), "it is held");
    drop(held);
    assert!(lock_alone(&path).is_ok());
}

/// A program that another thread starts has the locked file open too for a moment, as a second
/// handle has it here. The next to ask still gets the lock.
#[test]
fn a_lock_goes_though_the_file_is_open_elsewhere() {
    let path = cache("inherited").join(INPUTS);
    fs::write(&path, "ab").unwrap();
    let held = lock_alone(&path).unwrap();
    let inherited = held.0.try_clone().unwrap();
    drop(held);
    assert!(lock_alone(&path).is_ok());
    drop(inherited);
}

/// A program runs while it is copied, and `os.replace("other", sys.argv[0])` puts another file in
/// its place.
#[test]
fn a_file_put_in_the_place_of_the_program_is_not_kept() {
    let programs = Programs::within(&cache("replaced"), 1 << 20).unwrap();
    let (built, other) = (
        programs.folder.with_extension("built"),
        programs.folder.with_extension("other"),
    );
    fs::write(&built, "program").unwrap();
    fs::write(&other, "another").unwrap();
    let as_built = stamp(&built);
    fs::rename(&other, &built).unwrap();
    programs.keep(&inputs("a"), &built, as_built.as_deref());
    assert!(programs.find(&inputs("a")).is_none());
    assert_eq!(fs::read_dir(&programs.folder).unwrap().count(), 0);
    programs.keep(&inputs("a"), &built, None);
    assert!(programs.find(&inputs("a")).is_none());
    programs.keep(&inputs("a"), &built, stamp(&built).as_deref());
    assert!(programs.find(&inputs("a")).is_some());
}

#[test]
fn a_program_too_large_is_not_kept() {
    let programs = Programs::within(&cache("large"), 10_000).unwrap();
    keep(&programs, "a", 2501, 0);
    assert!(programs.find(&inputs("a")).is_none());
    assert_eq!(fs::read_dir(&programs.folder).unwrap().count(), 0);
}

#[test]
fn what_interrupted_runs_left_goes_after_a_day() {
    let programs = Programs::within(&cache("left"), 1 << 20).unwrap();
    let (old, new) = ("writing-1-1", "writing-2-2");
    for name in [old, new] {
        fs::create_dir(programs.folder.join(name)).unwrap();
        fs::write(programs.folder.join(name).join(PROGRAM), "half").unwrap();
    }
    let long_ago = SystemTime::now() - 2 * ABANDONED;
    File::open(programs.folder.join(old))
        .unwrap()
        .set_modified(long_ago)
        .unwrap();
    keep(&programs, "a", 100, 0);
    assert!(!programs.folder.join(old).exists());
    assert!(programs.folder.join(new).exists());
}

#[test]
fn a_damaged_program_makes_way_for_a_new_one() {
    let programs = Programs::within(&cache("damaged"), 1 << 20).unwrap();
    keep(&programs, "a", 100, 0);
    let place = programs.place(&inputs("a"));
    for file in [PROGRAM, INPUTS] {
        fs::remove_file(place.join(file)).unwrap();
        assert!(programs.find(&inputs("a")).is_none());
        keep(&programs, "a", 100, 0);
        assert!(programs.find(&inputs("a")).is_some());
    }
}

#[test]
fn files_others_can_write_are_not_used() {
    let cache = cache("others");
    let programs = Programs::within(&cache, 1 << 20).unwrap();
    keep(&programs, "a", 100, 0);
    let place = programs.place(&inputs("a"));
    let open_to_others = |path: &Path| {
        let mode = fs::metadata(path).unwrap().mode();
        fs::set_permissions(path, Permissions::from_mode(mode | 0o020)).unwrap();
        mode
    };
    for path in [&place, &place.join(PROGRAM), &place.join(INPUTS)] {
        let mode = open_to_others(path);
        assert!(programs.find(&inputs("a")).is_none(), "{}", path.display());
        fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();
        assert!(programs.find(&inputs("a")).is_some());
    }
    open_to_others(&cache);
    assert!(Programs::within(&cache, 1 << 20).is_none());
}

#[test]
fn a_link_in_place_of_a_folder_is_not_used() {
    let cache = cache("link");
    let programs = Programs::within(&cache, 1 << 20).unwrap();
    keep(&programs, "a", 100, 0);
    let place = programs.place(&inputs("a"));
    let elsewhere = cache.join("elsewhere");
    fs::rename(&place, &elsewhere).unwrap();
    std::os::unix::fs::symlink(&elsewhere, &place).unwrap();
    assert!(programs.find(&inputs("a")).is_none());
}

/// Homes on a cluster's small disk often have `.cache` as a link to a larger one.
#[test]
fn the_cache_folder_itself_may_be_a_link() {
    let home = cache("linked");
    fs::create_dir(home.join("large")).unwrap();
    fs::set_permissions(home.join("large"), Permissions::from_mode(0o700)).unwrap();
    std::os::unix::fs::symlink(home.join("large"), home.join("cache")).unwrap();
    let programs = Programs::within(&home.join("cache"), 1 << 20).unwrap();
    keep(&programs, "a", 100, 0);
    assert!(programs.find(&inputs("a")).is_some());
    assert!(home.join("large/baryon/run").is_dir());
}

#[test]
fn nothing_is_written_where_others_can_write() {
    let cache = cache("untouched");
    fs::set_permissions(&cache, Permissions::from_mode(0o777)).unwrap();
    assert!(Programs::within(&cache, 1 << 20).is_none());
    assert_eq!(fs::read_dir(&cache).unwrap().count(), 0);
}

/// Whoever may rename the cache folder can put one of their own in its place after it was checked.
/// In a folder like `/tmp` only its owner may.
#[test]
fn nothing_is_kept_below_a_folder_others_can_write() {
    let above = cache("above");
    let cache = above.join("one/cache");
    assert!(Programs::within(&cache, 1 << 20).is_some());
    for (mode, kept) in [
        (0o777, false),
        (0o770, false),
        (0o1777, true),
        (0o755, true),
    ] {
        fs::set_permissions(&above, Permissions::from_mode(mode)).unwrap();
        let programs = Programs::within(&cache, 1 << 20);
        assert_eq!(programs.is_some(), kept, "{mode:o}");
    }
    // Only root can give a folder away.
    if std::os::unix::fs::chown(&above, Some(12345), None).is_ok() {
        assert!(Programs::within(&cache, 1 << 20).is_none());
    }
}

/// As when `sudo baryon run` keeps the home of the user who called it.
#[test]
fn nothing_is_created_in_a_folder_of_another_user() {
    let home = cache("root");
    let other = home.join("other");
    fs::create_dir(&other).unwrap();
    // Only root can give a folder away. Anyone else finds root's own.
    let other = match std::os::unix::fs::chown(&other, Some(12345), None) {
        Ok(()) => other,
        Err(_) => PathBuf::from("/usr"),
    };
    let cache = other.join("baryon-test-cache");
    assert!(Programs::within(&cache, 1 << 20).is_none());
    assert!(!cache.exists());
}

#[test]
fn a_cache_folder_that_is_a_file_keeps_nothing() {
    let file = cache("file").join("taken");
    fs::write(&file, "").unwrap();
    assert!(Programs::within(&file, 1 << 20).is_none());
}

#[test]
fn every_piece_of_the_inputs_counts() {
    let _ = inputs("");
    let of = |root: &str, files: &[(&str, &str)], profile| {
        let files: Vec<_> = files
            .iter()
            .map(|&(name, text)| (name.to_owned(), text.to_owned()))
            .collect();
        let inputs = Inputs::gather(Path::new(root), &files, options(profile)).unwrap();
        assert!(inputs.still_hold(Path::new(root), options(profile)));
        inputs.bytes().to_vec()
    };
    let all = [
        of("/sim", &[("main.byn", "ab")], Profile::Debug),
        of("/work", &[("main.byn", "ab")], Profile::Debug),
        of("/sim", &[("main.byn", "ac")], Profile::Debug),
        of("/sim", &[("main.byna", "b")], Profile::Debug),
        of("/sim", &[("main.byn", "ab"), ("a.byn", "")], Profile::Debug),
        of("/sim", &[("main.byn", "ab")], Profile::Release),
    ];
    for (position, one) in all.iter().enumerate() {
        assert!(!all[..position].contains(one), "{position}");
    }
    assert_eq!(all[0], of("/sim", &[("main.byn", "ab")], Profile::Debug));
}

/// The linker looks for the BLAS in more places than are compared.
#[test]
fn a_program_with_blas_is_always_built() {
    let blas = BuildOptions {
        blas: true,
        ..options(Profile::Debug)
    };
    assert!(Inputs::gather(Path::new("/sim"), &[], blas).is_none());
}

/// Tests run at once in one process, and a Mac's clock counts microseconds.
#[test]
fn threads_give_different_names_at_the_same_time() {
    let names = || -> HashSet<String> { (0..20_000).map(|_| new_name("probe")).collect() };
    let made: Vec<HashSet<String>> = thread::scope(|scope| {
        let threads = [names; 4].map(|names| scope.spawn(names));
        threads.map(|thread| thread.join().unwrap()).into()
    });
    let all: HashSet<&String> = made.iter().flatten().collect();
    assert_eq!(all.len(), made.iter().map(HashSet::len).sum::<usize>());
}
