//! Tests of the filters on their own: matching, parsing, the defaults, the actions and the
//! saved filters of `catch_warnings`.

use super::*;

/// A warning of `category` with `message` at line `line` of `main.byn`.
fn at<'text>(category: &'text str, message: &'text str, line: u32) -> Warning<'text> {
    Warning {
        message,
        category,
        file: "main.byn",
        module: "main",
        line,
    }
}

/// A fresh state with Python's default filters and no environment.
fn fresh() -> State {
    State {
        filters: Some(defaults(None)),
        ..State::default()
    }
}

#[test]
fn shows_a_warning_once_per_place_by_default() {
    let mut state = fresh();
    let warning = at("erfa.ErfaWarning", "dubious year", 12);
    assert_eq!(
        state.decide(&warning),
        Ok(Some("main.byn:12: ErfaWarning: dubious year\n".to_owned()))
    );
    assert_eq!(state.decide(&warning), Ok(None));
    assert!(
        state
            .decide(&at("erfa.ErfaWarning", "dubious year", 13))
            .unwrap()
            .is_some()
    );
}

#[test]
fn ignores_deprecations_outside_the_program_by_default() {
    let mut state = fresh();
    let mut warning = at("DeprecationWarning", "old", 3);
    assert!(state.decide(&warning).unwrap().is_some());
    warning.module = "erfa";
    assert_eq!(state.decide(&warning), Ok(None));
}

#[test]
fn the_first_matching_filter_decides() {
    let mut state = fresh();
    state.add(Filter::every(Action::Ignore), false);
    state.add(
        Filter {
            category: "erfa.ErfaWarning".to_owned(),
            ..Filter::every(Action::Error)
        },
        false,
    );
    assert_eq!(
        state.decide(&at("erfa.ErfaWarning", "x", 1)),
        Err(Action::Error)
    );
    assert_eq!(state.decide(&at("UserWarning", "x", 1)), Ok(None));
}

#[test]
fn always_and_once_show_as_python_shows() {
    let mut state = fresh();
    state.add(Filter::every(Action::Always), false);
    assert!(state.decide(&at("UserWarning", "x", 1)).unwrap().is_some());
    assert!(state.decide(&at("UserWarning", "x", 1)).unwrap().is_some());
    state.add(Filter::every(Action::Once), false);
    assert!(state.decide(&at("UserWarning", "x", 1)).unwrap().is_some());
    assert_eq!(state.decide(&at("UserWarning", "x", 2)), Ok(None));
}

#[test]
fn a_saved_block_puts_the_filters_back() {
    let mut state = fresh();
    let depth = state.save();
    state.add(Filter::every(Action::Error), false);
    state.restore(depth);
    assert!(state.decide(&at("UserWarning", "x", 1)).unwrap().is_some());
    assert_eq!(state.saved.len(), 0);
}

#[test]
fn reset_removes_the_defaults_too() {
    let mut state = fresh();
    state.reset();
    let mut warning = at("DeprecationWarning", "old", 3);
    warning.module = "erfa";
    assert!(state.decide(&warning).unwrap().is_some());
}

#[test]
fn filters_match_message_starts_modules_and_lines() {
    let filter = Filter {
        message: "dubious".to_owned(),
        module: "astropy".to_owned(),
        line: 7,
        ..Filter::every(Action::Ignore)
    };
    let mut warning = at("UserWarning", "Dubious year", 7);
    warning.module = "astropy.time";
    assert!(filter.matches(&warning));
    // Python matches the start of the name, not whole parts of it (roadmap 1.9.2127).
    warning.module = "astropyx";
    assert!(filter.matches(&warning));
    warning.module = "xastropy";
    assert!(!filter.matches(&warning));
    warning.module = "astropy";
    warning.line = 8;
    assert!(!filter.matches(&warning));
}

#[test]
fn main_and_python_s_name_for_it_both_match_the_main_module() {
    let mut warning = at("UserWarning", "plain", 3);
    warning.module = "main";
    for module in ["main", "__main__"] {
        let filter = Filter {
            module: module.to_owned(),
            ..Filter::every(Action::Ignore)
        };
        assert!(filter.matches(&warning));
    }
}

#[test]
fn parses_python_warnings_entries() {
    assert_eq!(
        Filter::parse("error::erfa.ErfaWarning"),
        Ok(Filter {
            category: "erfa.ErfaWarning".to_owned(),
            ..Filter::every(Action::Error)
        })
    );
    assert_eq!(Filter::parse("i"), Ok(Filter::every(Action::Ignore)));
    assert_eq!(
        Filter::parse("e::Warning"),
        Ok(Filter::every(Action::Error))
    );
    assert_eq!(
        Filter::parse("a:: UserWarning:main:7"),
        Ok(Filter {
            category: "UserWarning".to_owned(),
            module: "main".to_owned(),
            whole_module: true,
            line: 7,
            ..Filter::every(Action::Always)
        })
    );
    assert_eq!(
        Filter::parse("").map(|filter| filter.action),
        Ok(Action::Default)
    );
    let filters = defaults(Some("error,ignore::UserWarning"));
    assert_eq!(filters[0].category, "UserWarning");
    assert_eq!(filters[1], Filter::every(Action::Error));
}

/// Python 3.13.18's lines for the same `PYTHONWARNINGS`; an empty entry is passed over.
#[test]
fn entries_that_cannot_be_read_are_named_in_python_s_words() {
    assert_eq!(
        complaints(Some("eror,,ignore,error::::x,a:b:c:d:1:2")),
        "Invalid -W option ignored: invalid action: 'eror'\n\
         Invalid -W option ignored: invalid lineno 'x'\n\
         Invalid -W option ignored: too many fields (max 5): 'a:b:c:d:1:2'\n"
    );
    assert_eq!(complaints(Some("error,ignore::UserWarning,")), "");
    assert_eq!(complaints(None), "");
}

/// An entry's module is a whole name, as Python takes it, with the modules inside it.
#[test]
fn an_entry_s_module_is_a_whole_name() {
    let filter = Filter::parse("ignore:::erfa").unwrap();
    let mut warning = at("UserWarning", "x", 1);
    for (module, matches) in [("erfa", true), ("erfa.time", true), ("erfax", false)] {
        warning.module = module;
        assert_eq!(filter.matches(&warning), matches);
    }
}

#[test]
fn a_block_forgets_what_was_shown_before_it() {
    let mut state = fresh();
    let warning = at("UserWarning", "x is negative", 6);
    assert!(state.decide(&warning).unwrap().is_some());
    assert_eq!(state.decide(&warning), Ok(None));
    state.save();
    assert!(state.decide(&warning).unwrap().is_some());
}

#[test]
fn a_filter_appended_again_keeps_its_place() {
    let mut state = fresh();
    state.add(Filter::every(Action::Always), false);
    state.add(Filter::every(Action::Ignore), true);
    let before = state.filters().clone();
    state.add(Filter::every(Action::Always), true);
    assert_eq!(*state.filters(), before);
    state.add(Filter::every(Action::Ignore), false);
    assert_eq!(state.filters()[0], Filter::every(Action::Ignore));
    assert_eq!(state.filters().len(), before.len());
}

#[test]
fn names_modules_by_file() {
    assert_eq!(module_of("<std>/erfa.byn"), "erfa");
    assert_eq!(module_of("physics/nbody.byn"), "physics.nbody");
    assert_eq!(module_of("main.byn"), "main");
    assert_eq!(module_of("<std>/erfa_time.byn"), "erfa.time");
    assert_eq!(
        module_of("<std>/astrobaryon_time_scales.byn"),
        "astrobaryon.time_scales"
    );
    let public = module_of("<std>/photutils.psf_matching.byn");
    assert_eq!(public, "photutils.psf_matching");
    assert_eq!(module_of("my_tools.byn"), "my_tools");
}

#[test]
fn a_recording_block_logs_until_it_ends_and_its_log_outlives_it() {
    let mut state = fresh();
    let outer = state.save();
    let log = state.start_log();
    let warning = at("erfa.ErfaWarning", "dubious year", 4);
    assert!(state.decide(&warning).unwrap().is_some());
    assert!(state.record(&warning));
    let inner = state.save();
    assert!(state.record(&warning), "a block inside keeps recording");
    state.restore(inner);
    state.restore(outer);
    assert!(!state.record(&warning), "the block has ended");
    assert_eq!(state.log(log).len(), 2);
    assert_eq!(state.log(log)[0].category, "erfa.ErfaWarning");
    assert_eq!(state.log(log)[0].line, 4);
    state.close_log(log);
    assert!(state.log(log).is_empty());
    assert!(state.logs.is_empty());
}

#[test]
fn a_tuple_of_categories_matches_any_of_them() {
    let filter = Filter {
        category: "erfa.ErfaWarning,builtins.RuntimeWarning".to_owned(),
        ..Filter::every(Action::Ignore)
    };
    assert!(filter.matches(&at("erfa.ErfaWarning", "a", 1)));
    assert!(filter.matches(&at("builtins.RuntimeWarning", "a", 1)));
    assert!(!filter.matches(&at("builtins.UserWarning", "a", 1)));
}

/// Chunks that finish out of order still give their warnings in iteration order, and a filter
/// the loop thread set before the loop reaches them.
#[test]
fn loop_warnings_replay_in_chunk_order() {
    static HERE: Location = Location::new("main.byn", 6, 9);
    with_state(|state| state.add(Filter::parse("ignore::RuntimeWarning").unwrap(), false));
    let warnings = LoopWarnings::new(true).unwrap();
    let outer = warnings.enter();
    assert!(LoopWarnings::new(false).is_none());
    for (index, message) in [(2, "third"), (0, "first"), (1, "second")] {
        warnings.chunk(index);
        warn(Message::Plain(message), "UserWarning", &HERE);
        warn(Message::Plain("hidden"), "RuntimeWarning", &HERE);
    }
    warnings.leave(outer);
    let log = with_state(|state| {
        state.save();
        state.add(Filter::every(Action::Always), false);
        state.start_log()
    });
    warnings.replay();
    let messages: Vec<String> = with_state(|state| {
        state
            .log(log)
            .iter()
            .map(|record| record.message.clone())
            .collect()
    });
    assert_eq!(messages, ["first", "second", "third"]);
}

/// A counted warning is shown once for the loop, where it was first issued, with the number of
/// times any chunk issued it, and one that differs in its text is its own warning.
#[test]
fn a_loop_adds_up_a_counted_warning() {
    static HERE: Location = Location::new("<std>/erfa_common.byn", 90, 5);
    let counted = |before| Message::Counted {
        before,
        after: " of \"dubious year\"",
    };
    let warnings = LoopWarnings::new(true).unwrap();
    let outer = warnings.enter();
    for index in [1, 0] {
        warnings.chunk(index);
        for _ in 0..3 {
            warn(Message::Plain("plain"), "UserWarning", &HERE);
            warn(counted("utctai yielded "), "erfa.ErfaWarning", &HERE);
        }
        if index == 1 {
            warn(counted("dat yielded "), "erfa.ErfaWarning", &HERE);
        }
    }
    warnings.leave(outer);
    let log = with_state(|state| {
        state.save();
        state.add(Filter::every(Action::Always), false);
        state.start_log()
    });
    warnings.replay();
    warn(counted("dat yielded "), "erfa.ErfaWarning", &HERE);
    let messages: Vec<String> = with_state(|state| {
        let counted = |record: &&Record| record.message != "plain";
        let log = state.log(log).iter().filter(counted);
        log.map(|record| record.message.clone()).collect()
    });
    assert_eq!(
        messages,
        [
            "utctai yielded 6 of \"dubious year\"",
            "dat yielded 1 of \"dubious year\"",
            "dat yielded 1 of \"dubious year\"",
        ]
    );
}

/// A long loop that warns the same in every iteration holds one entry, whichever of the thread's
/// chunks it comes from, while `"always"` and a filter changed in the body keep every one.
#[test]
fn a_loop_holds_a_repeated_warning_once() {
    static HERE: Location = Location::new("main.byn", 6, 9);
    static THERE: Location = Location::new("main.byn", 7, 9);
    let held = |action, refilter: bool| {
        with_state(|state| {
            state.save();
            state.add(Filter::every(action), false);
        });
        let warnings = LoopWarnings::new(true).unwrap();
        let outer = warnings.enter();
        for index in 0..4 {
            warnings.chunk(index);
            if refilter {
                with_state(|state| state.add(Filter::every(action), false));
            }
            for _ in 0..1000 {
                warn(Message::Plain("same"), "UserWarning", &HERE);
                warn(Message::Plain("same"), "RuntimeWarning", &HERE);
                warn(Message::Plain("same"), "UserWarning", &THERE);
            }
        }
        warnings.leave(outer);
        with_state(|state| state.restore(0));
        warnings.entries()
    };
    for action in [Action::Default, Action::Module, Action::Once, Action::Error] {
        assert_eq!(held(action, false), 3, "{action:?}");
    }
    assert_eq!(held(Action::Always, false), 12_000);
    assert_eq!(held(Action::Default, true), 12_000);
}

/// A number no line has matches no warning, where a negative one is refused before it is a filter
/// (issue #2285).
#[test]
fn a_line_past_every_file_matches_nothing() {
    let filter = Filter {
        line: 1_000_000_000_000,
        ..Filter::every(Action::Ignore)
    };
    assert!(!filter.matches(&at("builtins.UserWarning", "a", 1)));
    let entry = Filter::parse("ignore::::1000000000000").unwrap();
    assert!(!entry.matches(&at("builtins.UserWarning", "a", 1)));
}
