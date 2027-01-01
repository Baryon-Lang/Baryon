//! Control flow: which statements can fall through to the next one, and how a `None` check
//! narrows a `T | None` variable to `T` (language reference, "Types", "Optional values").
//!
//! A condition such as `x is not None` gives *facts*: what is known about variables when it is
//! true, and when it is false. A branch starts from the facts of the condition that leads to
//! it, and after an `if` the known types are those that every branch falling through agrees
//! on. So both of these narrow `distance` to `f64` for the rest of the function:
//!
//! ```python
//! if distance is None:
//!     return "unknown"
//! ```
//!
//! ```python
//! if distance is None:
//!     distance = 0.0
//! ```
//!
//! Assigning a `T` narrows a variable too, and assigning `None` or a `T | None` widens it again.
//! A loop body may run many times, so a variable assigned anywhere in a loop loses what was
//! known about it before the loop.
//!
//! The same walk tracks which variables are assigned on every path (the `assignment` module):
//! after an `if`, those every branch that falls through assigns; after a loop, only those
//! assigned before it, as the body may run zero times, or, after `while True:`, those assigned
//! at every `break` (the `loop_exits` module). For each variable some path skips, it
//! remembers where that path starts, so the error can point at it.

use super::Body;
use super::moves::matched;
use std::collections::{BTreeMap, BTreeSet};
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Type, TypeKind};

/// What is known about variables at one point in a function body. Variables are named by the
/// `Name` node of their first binding, which the resolver gives every use.
#[derive(Clone, Debug, Default)]
pub(super) struct State<'db> {
    /// The `T | None` variables known to hold a `T`, with that `T`.
    pub(super) narrowed: BTreeMap<NodeId, Type<'db>>,
    /// The variables assigned on every path that reaches this point.
    pub(super) assigned: BTreeSet<NodeId>,
    /// For a variable some path to this point does not assign, where that path starts.
    pub(super) skipped: BTreeMap<NodeId, Skip>,
    /// The variables moved on some path to this point, each with where it moved (the `moves`
    /// module).
    pub(super) moved: BTreeMap<NodeId, NodeId>,
}

/// Where a path that skips an assignment starts, and what to say about it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Skip {
    /// The node to point at: a condition, a clause, a pattern or a loop's header.
    pub(super) node: NodeId,
    /// The label at that node, such as "not assigned when this is false".
    pub(super) label: &'static str,
}

/// One path that falls through to the end of a branching statement: what is known at its end,
/// and where it starts.
pub(super) struct End<'db> {
    /// What is known at the end of the path.
    pub(super) state: State<'db>,
    /// Where the path starts, to name it when it skips an assignment.
    pub(super) skip: Skip,
}

/// Narrowings that hold when a condition is true, or when it is false.
type Facts<'db> = Vec<(NodeId, Type<'db>)>;

impl<'db> Body<'db> {
    /// What `condition` tells about variables when it is true, and when it is false.
    pub(super) fn facts(&self, condition: NodeId) -> (Facts<'db>, Facts<'db>) {
        match self.tree.kind(condition) {
            SyntaxKind::Compare => self.none_check(condition),
            SyntaxKind::UnaryOperation if self.tree.node(condition).operator() == Operator::Not => {
                let (yes, no) = self
                    .tree
                    .child(condition, Role::Value)
                    .map(|value| self.facts(value))
                    .unwrap_or_default();
                (no, yes)
            }
            SyntaxKind::BooleanOperation => {
                let and = self.tree.node(condition).operator() == Operator::And;
                let mut all = Vec::new();
                for item in self.tree.children_with(condition, Role::Item) {
                    let (yes, no) = self.facts(item);
                    all.extend(if and { yes } else { no });
                }
                if and {
                    (all, Vec::new())
                } else {
                    (Vec::new(), all)
                }
            }
            // `if x:` is refused, and what follows is checked as with the test its note gives.
            SyntaxKind::Name => (self.present(condition), Vec::new()),
            _ => (Vec::new(), Vec::new()),
        }
    }

    /// The fact that the variable `name`, a `T | None`, holds a `T`; none for any other name.
    fn present(&self, name: NodeId) -> Facts<'db> {
        let Some(&database::Definition::Local(binding)) = self.lowerer.definition(name) else {
            return Vec::new();
        };
        let held = self.locals.get(&binding);
        held.and_then(|&held| self.without_none(held))
            .map(|value| (binding, value))
            .into_iter()
            .collect()
    }

    /// The facts of `x is None`, `x is not None`, `x == None` and `x != None`, with `None` on
    /// either side, where `x` is a `T | None` variable or a variable of a union with a `None`
    /// member, which narrows to the union of its other members (roadmap 1.9.305, 1.9.312).
    fn none_check(&self, compare: NodeId) -> (Facts<'db>, Facts<'db>) {
        let nothing = (Vec::new(), Vec::new());
        let comparators: Vec<NodeId> = self.tree.children_with(compare, Role::Item).collect();
        let ([comparator], Some(left)) =
            (comparators.as_slice(), self.tree.child(compare, Role::Left))
        else {
            return nothing;
        };
        let operator = self.tree.node(*comparator).operator();
        let Some(right) = self.tree.child(*comparator, Role::Right) else {
            return nothing;
        };
        let name = match (self.tree.kind(left), self.tree.kind(right)) {
            (SyntaxKind::Name, SyntaxKind::None) => left,
            (SyntaxKind::None, SyntaxKind::Name) => right,
            _ => return nothing,
        };
        if !matches!(
            operator,
            Operator::Is | Operator::IsNot | Operator::Equal | Operator::NotEqual
        ) {
            return nothing;
        }
        let fact = self.present(name);
        if matches!(operator, Operator::IsNot | Operator::NotEqual) {
            (fact, Vec::new())
        } else {
            (Vec::new(), fact)
        }
    }

    /// What a value of type `held` holds when it is not `None`: the `T` of a `T | None`, or a
    /// union's other members when one of them is `None`. `None` for any other type, and for a
    /// union of 256 or more other members: its tag is wider than theirs alone, so the narrowed
    /// union would not read the same memory, and it is not narrowed, as lowering does not
    /// narrow it (roadmap 1.9.327).
    pub(super) fn without_none(&self, held: Type<'db>) -> Option<Type<'db>> {
        match held.kind(self.db) {
            TypeKind::Optional(value) => Some(*value),
            TypeKind::Union(members)
                if members.len() <= 0x100
                    && members
                        .iter()
                        .any(|member| matches!(member.kind(self.db), TypeKind::None)) =>
            {
                let others = members
                    .iter()
                    .copied()
                    .filter(|member| !matches!(member.kind(self.db), TypeKind::None));
                Some(types::union(self.db, others))
            }
            _ => None,
        }
    }

    /// The variable `node` names, when it is a local narrowed here, with its narrowed type.
    pub(super) fn narrowed_local(&self, node: NodeId) -> Option<(NodeId, Type<'db>)> {
        if self.tree.kind(node) != SyntaxKind::Name {
            return None;
        }
        let Some(&database::Definition::Local(binding)) = self.lowerer.definition(node) else {
            return None;
        };
        self.state
            .narrowed
            .get(&binding)
            .map(|&narrowed| (binding, narrowed))
    }

    /// Records `facts` as known from here on.
    pub(super) fn assume(&mut self, facts: &Facts<'db>) {
        self.state.narrowed.extend(facts.iter().copied());
    }

    /// Continues after a branching statement whose paths that fall through end as `ends`, and
    /// returns whether there are any. What is known is what they all agree on; a variable
    /// that some of them assign is remembered as skipped by the others. With no path falling
    /// through, what follows cannot run, and `entry` is kept.
    pub(super) fn merge(&mut self, entry: State<'db>, ends: &[End<'db>]) -> bool {
        let Some(first) = ends.first() else {
            self.state = entry;
            return false;
        };
        let mut joined = first.state.clone();
        for end in &ends[1..] {
            joined
                .narrowed
                .retain(|binding, ty| end.state.narrowed.get(binding) == Some(ty));
            joined
                .assigned
                .retain(|binding| end.state.assigned.contains(binding));
        }
        for end in ends {
            for (&binding, &skip) in &end.state.skipped {
                joined.skipped.entry(binding).or_insert(skip);
            }
            for (&binding, &site) in &end.state.moved {
                joined.moved.entry(binding).or_insert(site);
            }
        }
        for end in ends {
            for other in ends {
                for &binding in &other.state.assigned {
                    if !end.state.assigned.contains(&binding) {
                        joined.skipped.entry(binding).or_insert(end.skip);
                    }
                }
            }
        }
        self.state = joined;
        true
    }

    /// Updates what is known about the variable `binding`, declared with the type `held`, after
    /// it is assigned a value of type `ty`.
    pub(super) fn assigned(&mut self, binding: NodeId, held: Type<'db>, ty: Type<'db>) {
        self.state.narrowed.remove(&binding);
        let Some(value) = self.without_none(held) else {
            return;
        };
        // A union with a `None` member narrows to its other members when assigned any value
        // that holds no `None`, as `x = Cat("a")` does for a `Cat | Dog | None` (roadmap
        // 1.9.310): lowering reads the narrowed union from the same place.
        let narrows = match held.kind(self.db) {
            TypeKind::Optional(_) => ty == value,
            _ => {
                ty != held
                    && self.without_none(ty).is_none()
                    && !matches!(ty.kind(self.db), TypeKind::None)
            }
        };
        if narrows {
            self.state.narrowed.insert(binding, value);
        }
    }

    /// Forgets what is known about every variable assigned anywhere inside `node`. Only a
    /// name that is assigned counts: a target, or a name inside a tuple or list target. A name
    /// read as a call's argument or a collection's item is not assigned, so `x` stays
    /// narrowed in `for i in range(len(x)):` (roadmap 1.9.81).
    pub(super) fn forget_assigned(&mut self, node: NodeId) {
        if self.state.narrowed.is_empty() {
            return;
        }
        match self.tree.node(node).role() {
            Role::Target => self.forget_target(node),
            Role::Name => self.forget_name(node),
            _ => {}
        }
        let children: Vec<NodeId> = self.tree.children(node).collect();
        for child in children {
            self.forget_assigned(child);
        }
    }

    /// Forgets what is known about the variables the target `node` assigns: a name, or each
    /// name inside a tuple, a list or a starred item of one. A subscript or attribute target
    /// assigns a part of a variable, which keeps what is known about the variable itself.
    fn forget_target(&mut self, node: NodeId) {
        match self.tree.kind(node) {
            SyntaxKind::Name => self.forget_name(node),
            SyntaxKind::Tuple | SyntaxKind::List | SyntaxKind::Starred => {
                let children: Vec<NodeId> = self.tree.children(node).collect();
                for child in children {
                    self.forget_target(child);
                }
            }
            _ => {}
        }
    }

    /// Forgets what is known about the variable the name `node` defines, if it is a local.
    fn forget_name(&mut self, node: NodeId) {
        if self.tree.kind(node) == SyntaxKind::Name
            && let Some(&database::Definition::Local(binding)) = self.lowerer.definition(node)
        {
            self.state.narrowed.remove(&binding);
        }
    }

    /// `if`, `elif` and `else`: each branch starts from what its condition, and the conditions
    /// before it being false, tell. Returns whether any branch falls through.
    pub(super) fn if_statement(&mut self, statement: NodeId) -> bool {
        let entry = self.state.clone();
        let mut branches = vec![(self.tree.child(statement, Role::Condition), statement)];
        branches.extend(
            self.tree
                .children_with(statement, Role::Else)
                .map(|clause| (self.tree.child(clause, Role::Condition), clause)),
        );
        let mut ends = Vec::new();
        let mut last_condition = None;
        for (condition, parent) in branches {
            let (yes, no, skip) = if let Some(condition) = condition {
                self.condition(Some(condition));
                last_condition = Some(condition);
                let (yes, no) = self.facts(condition);
                let label = "not assigned when this is true";
                (
                    yes,
                    no,
                    Skip {
                        node: condition,
                        label,
                    },
                )
            } else {
                last_condition = None;
                let label = "not assigned in this `else` branch";
                (
                    Vec::new(),
                    Vec::new(),
                    Skip {
                        node: parent,
                        label,
                    },
                )
            };
            let before = self.state.clone();
            self.assume(&yes);
            if self.block(parent, Role::Body) {
                ends.push(End {
                    state: self.state.clone(),
                    skip,
                });
            }
            self.state = before;
            self.assume(&no);
        }
        if let Some(condition) = last_condition {
            let label = "not assigned when this is false";
            ends.push(End {
                state: self.state.clone(),
                skip: Skip {
                    node: condition,
                    label,
                },
            });
        }
        self.merge(entry, &ends)
    }

    /// `while condition:` and its `else`. The body runs with the condition's facts. Returns
    /// whether the loop can end: `while True:` ends only through a `break`.
    pub(super) fn while_statement(&mut self, statement: NodeId) -> bool {
        let condition = self.tree.child(statement, Role::Condition);
        let header = condition.unwrap_or(statement);
        self.repeated(statement, header, |body| {
            // The condition runs again after each pass and at each `continue`, so what it can
            // fail with leaves from there too, as a `for` loop's next value does (roadmap
            // 1.9.392).
            let outer = body.raising.replace(Vec::new());
            body.condition(condition);
            let raised = std::mem::replace(&mut body.raising, outer).unwrap_or_default();
            if let Some(outer) = &mut body.raising {
                outer.extend(raised.iter().copied());
            }
            if let Some(jumps) = body.jumps.last_mut() {
                jumps.fetch.extend(raised);
            }
            let (yes, _) = condition
                .map(|condition| body.facts(condition))
                .unwrap_or_default();
            let entry = body.state.clone();
            body.assume(&yes);
            let falls = body.block(statement, Role::Body);
            if falls {
                body.fetch_raises();
            }
            // The loop runs out where the condition is checked, but what the body moved stays
            // moved: the next pass and the code after the loop see it (roadmap 1.9.120).
            let end = std::mem::replace(&mut body.state, entry);
            if let Some(jumps) = body.jumps.last_mut() {
                jumps.assigned = end.assigned;
            }
            for (binding, site) in end.moved {
                body.state.moved.entry(binding).or_insert(site);
            }
            falls
        })
    }

    /// Checks a loop, whose body may run any number of times, including none, with `check`.
    /// Afterwards, what is known is what was known before it, less what it assigns: a variable
    /// first assigned in the loop is skipped by the path that runs the body zero times, which
    /// starts at `header`. `check` returns whether the body can fall through to its end; when
    /// it cannot, as `eat(s); break` cannot, what it moved reaches the next pass and the code
    /// after the loop only through its `continue`s and `break`s (roadmap 1.9.127), and through
    /// what `header` moved, which every way out passes. Returns whether the code after the loop
    /// is reached (`after_loop`).
    pub(super) fn repeated(
        &mut self,
        statement: NodeId,
        header: NodeId,
        mut check: impl FnMut(&mut Self) -> bool,
    ) -> bool {
        self.forget_assigned(statement);
        let entry = self.state.clone();
        self.jumps.push(self.loop_jumps(statement));
        let before = self.hdu_reads.len();
        let falls = check(self);
        self.hdu_reads_repeated(statement, before);
        let jumps = self.jumps.pop().unwrap_or_default();
        let mut inside = std::mem::replace(&mut self.state, entry.clone());
        let mut header_moves = Vec::new();
        if !falls {
            // The end of the body is never reached. Only what holds for every way out of the
            // loop stays: the marks a `for` loop leaves on its borrowed variable, and a move in
            // `header`, a `while` condition or a `for` loop's iterable, which runs before the
            // loop can end, `while (x, 1)[1] == 0:` (roadmap 1.9.1168). The header's moves
            // reach only the code after the loop: no pass runs after a body that cannot end.
            let ends = &self.loop_ends;
            let header_span = (header != statement).then(|| self.tree.span(header));
            let in_header = |site: NodeId| {
                header_span.is_some_and(|outer| {
                    let span = self.tree.span(site);
                    outer.start() <= span.start() && span.end() <= outer.end()
                })
            };
            header_moves.extend(
                inside
                    .moved
                    .iter()
                    .filter(|&(_, &site)| in_header(site))
                    .map(|(&binding, &site)| (binding, site)),
            );
            inside.moved.retain(|_, site| ends.contains(site));
        }
        self.moved_in_loop(statement, &self.state.clone(), &inside, &jumps.continues);
        self.later_passes(statement, &inside, &jumps.continues, &mut check);
        // Where the loop runs out, a move at the end of the body or at a `continue` counts.
        // One at a `break` counts after the loop, past its `else` (`after_loop`).
        for (&binding, &site) in inside
            .moved
            .iter()
            .chain(&jumps.continues)
            .chain(header_moves.iter().map(|(binding, site)| (binding, site)))
        {
            self.state.moved.entry(binding).or_insert(site);
        }
        self.after_loop((statement, header), entry, &inside, jumps)
    }

    /// Reports `ty`, the type of `node`, when it is a `T | None` used where only a `T` will do,
    /// and returns whether it was.
    pub(super) fn maybe_none(&mut self, node: NodeId, ty: Type<'db>) -> bool {
        if !matches!(ty.kind(self.db), TypeKind::Optional(_)) {
            return false;
        }
        let (message, hint) = if self.tree.kind(node) == SyntaxKind::Name {
            let name = self.tree.text(node, self.text);
            (
                format!("`{name}` may be `None`"),
                format!("check it first: `if {name} is not None:`"),
            )
        } else if self.held_optional(ty)
            && self.place(node).is_some()
            && !self.reads_new_value(node, ty)
        {
            let place = self.tree.text(node, self.text);
            ("this value may be `None`".to_owned(), matched(place))
        } else {
            (
                "this value may be `None`".to_owned(),
                "give it a name and check it first: `if value is not None:`".to_owned(),
            )
        };
        let label = format!("has type `{}`", self.show(ty));
        self.lowerer.error(node, &message, &label, Some(&hint));
        true
    }
}
