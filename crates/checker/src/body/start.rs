//! Starting a body check: the state [`Body`] begins with, shared by a function's or method's
//! body, a struct field's default (decision 0097), which is checked as a function with no
//! parameters, and a lambda (the `lambdas` module).

use super::{Body, flow};
use crate::lower::Lowerer;
use database::{File, Package};
use std::collections::{BTreeMap, BTreeSet};
use syntax::NodeId;
use types::{Signature, TypeDb, TypedBody};

impl<'db> Body<'db> {
    /// A new body check of the definition `statement` in `file`, inside the class whose `Name`
    /// node is `class`, if any, with the signature `signature`: a function or method, or the
    /// default of a struct field (the `field_defaults` module), which is checked as a function
    /// with no parameters that returns the field's type.
    pub(super) fn start(
        db: &'db dyn TypeDb,
        (package, file): (Package, File),
        class: Option<NodeId>,
        statement: NodeId,
        signature: &Signature<'db>,
    ) -> Body<'db> {
        let mut lowerer = Lowerer::new(db, package, file, class, statement);
        lowerer.bounds = crate::written_bounds::Bounds::Reported;
        Body {
            db,
            tree: lowerer.tree,
            text: lowerer.text,
            lowerer,
            signature: signature.clone(),
            borrowed: None,
            function: statement,
            locals: BTreeMap::new(),
            state: flow::State::default(),
            handled: Vec::new(),
            raised: Vec::new(),
            try_loops: Vec::new(),
            finallies: Vec::new(),
            jumps: Vec::new(),
            caught: Vec::new(),
            mixed_errors: BTreeSet::new(),
            bound: BTreeSet::new(),
            modes: BTreeMap::new(),
            subject: None,
            captures: BTreeMap::new(),
            case: None,
            capture_cases: Vec::new(),
            stored_capture_cases: Vec::new(),
            mistyped_captures: BTreeSet::new(),
            listed_tuples: BTreeSet::new(),
            accessors: BTreeSet::new(),
            copied_items: BTreeSet::new(),
            taken_generators: BTreeSet::new(),
            loops: Vec::new(),
            loop_ends: BTreeSet::new(),
            hdu_reads: Vec::new(),
            held: Vec::new(),
            block_ends: Vec::new(),
            unsafe_blocks: 0,
            with_ends: BTreeSet::new(),
            iterating: None,
            user_loops: BTreeSet::new(),
            listed: BTreeSet::new(),
            iterables: BTreeSet::new(),
            fetch_errors: BTreeMap::new(),
            raising: None,
            unhandled: Vec::new(),
            undeclared_return: None,
            parallel: Vec::new(),
            accumulate: Vec::new(),
            claimed: Vec::new(),
            read_held: Vec::new(),
            passed_arguments: Vec::new(),
            swapped: None,
            conditionals: BTreeSet::new(),
            kept: BTreeSet::new(),
            changed_conditionals: BTreeSet::new(),
            not_lendable: BTreeSet::new(),
            typed: TypedBody::default(),
            initializer: None,
            checked_early: BTreeMap::new(),
            lambda: None,
        }
    }
}
