//! The loops of a file as the program writes them: where each stands, what may end it early, and
//! what its text says about the values one pass hands to the next.

use source::{SourceFile, Span};
use syntax::{NodeId, Operator, Role, SyntaxKind, SyntaxTree};

/// The longest piece of source a remark quotes whole, in characters.
const QUOTED: usize = 60;

/// What a loop is in the source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// A `for` loop over anything but `simd` and `prange`.
    For,
    /// `for i in simd(range(n))`.
    Simd,
    /// `for i in prange(n)`.
    Parallel,
    /// A `while` loop.
    While,
    /// A list, set or dictionary comprehension or a generator; its innermost `for`.
    Comprehension,
    /// A statement that computes a whole array, `c = a * b + d`.
    Statement,
}

/// A loop as the program writes it.
#[derive(Clone, Debug)]
pub(super) struct SourceLoop {
    /// What it is.
    pub(super) kind: Kind,
    /// All of it: the whole statement or comprehension.
    pub(super) span: Span,
    /// What decides whether another pass runs: the iterator, the condition or the expression.
    pub(super) header: Span,
    /// The statements that may end it early, `break`, `return` and `raise`, each with its place.
    pub(super) exits: Vec<(&'static str, Span)>,
    /// The variables it only adds to, in statements such as `total += x`.
    pub(super) sums: Vec<String>,
    /// The variables it only moves by a fixed whole number, such as `i += 1`.
    pub(super) counters: Vec<String>,
    /// The elements it reads from arrays it writes at another index, such as `a[i - 1]`, each with
    /// its array.
    pub(super) reread: Vec<(String, String)>,
    /// Whether it is over a written `range(...)`.
    pub(super) is_range: bool,
    /// Whether it is a `while` loop that ends with `i += 1` and tests `i < n`.
    pub(super) is_counting: bool,
}

/// A file's tree and text, to ask about a place in it.
#[derive(Clone, Copy)]
pub(super) struct Source<'a> {
    /// The tree.
    pub(super) tree: &'a SyntaxTree,
    /// The file.
    pub(super) file: &'a SourceFile,
}

impl<'a> Source<'a> {
    /// Every loop of the file but its whole-array statements, outer before inner.
    pub(super) fn loops(self) -> Vec<SourceLoop> {
        let mut loops = Vec::new();
        self.visit(self.tree.root(), &mut |node| {
            loops.extend(self.loop_at(node));
            true
        });
        loops
    }

    /// The text at `span`, on one line, cut short when it is long.
    pub(super) fn quoted(self, span: Span) -> String {
        let text = &self.file.text()[span.start() as usize..span.end() as usize];
        let words: Vec<&str> = text.split_whitespace().collect();
        let line = words.join(" ");
        if line.chars().count() <= QUOTED {
            return line;
        }
        let start: String = line.chars().take(QUOTED - 3).collect();
        format!("{start}...")
    }

    /// The subscript whose index is checked at `index`, as `a[i + 1]` is for `i + 1`, or `index`
    /// itself when none is there.
    pub(super) fn subscript(self, index: Span) -> Span {
        let mut found = index;
        self.visit(self.tree.root(), &mut |node| {
            let span = self.tree.span(node);
            let holds = |outer: Span| outer.start() <= index.start() && index.end() <= outer.end();
            let inside = self.tree.child(node, Role::Index);
            if inside.is_some_and(|inside| holds(self.tree.span(inside))) {
                found = span;
            }
            holds(span)
        });
        found
    }

    /// What the call at `call` does, as a verb and its object: "calls" and `counts.get` for
    /// `counts.get(word, 0)`. Loops and operators make calls that no one writes as such: a `for`
    /// loop asks a file for the next line, and `==` compares two texts, whose call is at the
    /// operator and what follows it.
    pub(super) fn work(self, call: Span) -> (&'static str, String) {
        let mut found = None;
        self.visit(self.tree.root(), &mut |node| {
            let span = self.tree.span(node);
            let (verb, role) = match self.tree.kind(node) {
                SyntaxKind::Call => ("calls", Role::Function),
                SyntaxKind::For => ("asks for the next item of", Role::Iterator),
                _ => ("", Role::Value),
            };
            if span == call && !verb.is_empty() {
                let object = self.tree.child(node, role);
                found = object.map(|object| (verb, self.quoted(self.tree.span(object))));
            }
            span.start() <= call.start() && call.end() <= span.end()
        });
        found.unwrap_or_else(|| {
            let text = self.quoted(call);
            let operators = ["==", "!=", "<=", ">=", "<", ">"];
            match operators.iter().find_map(|it| text.strip_prefix(it)) {
                Some(other) => ("compares a value with", other.trim_start().to_owned()),
                None => ("works out", text),
            }
        })
    }

    /// Calls `look` on `node` and, where it says so, on everything below.
    fn visit(self, node: NodeId, look: &mut impl FnMut(NodeId) -> bool) {
        if look(node) {
            for child in self.tree.children(node) {
                self.visit(child, look);
            }
        }
    }

    /// The text of `node`.
    fn text(self, node: NodeId) -> &'a str {
        self.tree.text(node, self.file.text())
    }

    /// The loop that `node` is, if it is one.
    fn loop_at(self, node: NodeId) -> Option<SourceLoop> {
        let tree = self.tree;
        let (kind, header) = match tree.kind(node) {
            SyntaxKind::For => {
                let iterator = tree.child(node, Role::Iterator)?;
                let kind = match self.called(iterator) {
                    Some("prange") => Kind::Parallel,
                    Some("simd") => Kind::Simd,
                    _ => Kind::For,
                };
                (kind, iterator)
            }
            SyntaxKind::While => (Kind::While, tree.child(node, Role::Condition)?),
            SyntaxKind::ListComprehension
            | SyntaxKind::SetComprehension
            | SyntaxKind::DictionaryComprehension
            | SyntaxKind::Generator => {
                let innermost = tree.children_with(node, Role::Item).last()?;
                (Kind::Comprehension, tree.child(innermost, Role::Iterator)?)
            }
            _ => return None,
        };
        let body: Vec<NodeId> = tree.children_with(node, Role::Body).collect();
        let (sums, counters) = self.added(&body);
        Some(SourceLoop {
            kind,
            span: tree.span(node),
            header: tree.span(header),
            exits: self.exits(&body),
            sums,
            counters,
            reread: self.reread(&body),
            is_range: kind == Kind::For && self.called(header) == Some("range"),
            is_counting: kind == Kind::While && self.is_counting(header, &body),
        })
    }

    /// The name that `node` calls, when it is a call of a name.
    fn called(self, node: NodeId) -> Option<&'a str> {
        (self.tree.kind(node) == SyntaxKind::Call).then_some(())?;
        Some(self.text(self.tree.child(node, Role::Function)?))
    }

    /// The statements in `body` that may leave its loop.
    fn exits(self, body: &[NodeId]) -> Vec<(&'static str, Span)> {
        let mut exits = Vec::new();
        for &statement in body {
            self.visit(statement, &mut |node| {
                let word = match self.tree.kind(node) {
                    SyntaxKind::Break => "break",
                    SyntaxKind::Return => "return",
                    SyntaxKind::Raise => "raise",
                    SyntaxKind::FunctionDefinition | SyntaxKind::Lambda => return false,
                    _ => return true,
                };
                exits.push((word, self.tree.span(node)));
                false
            });
        }
        exits
    }

    /// The variables that `body` names only to add to them: first those in statements such as
    /// `total += x`, then those that only move by a whole number the program writes, as `i += 1`.
    fn added(self, body: &[NodeId]) -> (Vec<String>, Vec<String>) {
        let mut mentions: Vec<&str> = Vec::new();
        let mut steps: Vec<(&str, bool)> = Vec::new();
        let mut assigned: Vec<&str> = Vec::new();
        for &statement in body {
            self.visit(statement, &mut |node| {
                let target = self.tree.child(node, Role::Target);
                let target = target.filter(|&it| self.tree.kind(it) == SyntaxKind::Name);
                match self.tree.kind(node) {
                    SyntaxKind::AugmentedAssign
                        if matches!(
                            self.tree.node(node).operator(),
                            Operator::Add | Operator::Subtract
                        ) =>
                    {
                        let value = self.tree.child(node, Role::Value);
                        let whole =
                            value.is_some_and(|it| self.tree.kind(it) == SyntaxKind::Integer);
                        steps.extend(target.map(|target| (self.text(target), whole)));
                    }
                    SyntaxKind::Name => mentions.push(self.text(node)),
                    _ => assigned.extend(target.map(|target| self.text(target))),
                }
                true
            });
        }
        let count = |name: &str| mentions.iter().filter(|it| **it == name).count();
        let (mut sums, mut counters) = (Vec::new(), Vec::new());
        for &(name, _) in &steps {
            let added = steps.iter().filter(|(it, _)| *it == name);
            let (added, whole) =
                added.fold((0, true), |(n, all), &(_, whole)| (n + 1, all && whole));
            let list = if whole && !assigned.contains(&name) {
                &mut counters
            } else if count(name) == added {
                &mut sums
            } else {
                continue;
            };
            if !list.iter().any(|known| known == name) {
                list.push(name.to_owned());
            }
        }
        (sums, counters)
    }

    /// The elements that `body` reads from arrays it writes at another index, each with its array.
    fn reread(self, body: &[NodeId]) -> Vec<(String, String)> {
        let mut written: Vec<(&str, &str)> = Vec::new();
        let mut named: Vec<(&str, &str, Span)> = Vec::new();
        for &statement in body {
            self.visit(statement, &mut |node| {
                let base = |node: NodeId| {
                    let value = self.tree.child(node, Role::Value)?;
                    (self.tree.kind(node) == SyntaxKind::Subscript).then(|| self.text(value))
                };
                for target in self.tree.children_with(node, Role::Target) {
                    written.extend(base(target).map(|array| (array, self.text(target))));
                }
                let element =
                    base(node).map(|array| (array, self.text(node), self.tree.span(node)));
                named.extend(element);
                true
            });
        }
        let mut reread = Vec::new();
        for &(array, element, span) in &named {
            let is_written = written.iter().any(|&(other, _)| other == array);
            if is_written && !written.contains(&(array, element)) {
                let read = (self.quoted(span), array.to_owned());
                if !reread.contains(&read) {
                    reread.push(read);
                }
            }
        }
        reread
    }

    /// Whether `condition` is `i < n`, and `body` ends with `i += 1` and moves `i` nowhere else.
    fn is_counting(self, condition: NodeId, body: &[NodeId]) -> bool {
        let tree = self.tree;
        let parts = || {
            let counter = tree.child(condition, Role::Left)?;
            let mut links = tree.children_with(condition, Role::Item);
            let link = links.next().filter(|_| links.next().is_none())?;
            let last = *body.last()?;
            let target = tree.child(last, Role::Target)?;
            let step = tree.child(last, Role::Value)?;
            let is_step = tree.node(link).operator() == Operator::Less
                && tree.kind(last) == SyntaxKind::AugmentedAssign
                && tree.node(last).operator() == Operator::Add
                && self.text(step) == "1"
                && tree.kind(counter) == SyntaxKind::Name
                && self.text(target) == self.text(counter);
            is_step.then(|| self.text(counter))
        };
        let Some(counter) = parts() else {
            return false;
        };
        let mut moves = 0;
        let mut goes_on = false;
        for &statement in body {
            self.visit(statement, &mut |node| {
                let mut targets = tree.children_with(node, Role::Target);
                moves += usize::from(targets.any(|target| self.text(target) == counter));
                goes_on |= tree.kind(node) == SyntaxKind::Continue;
                true
            });
        }
        moves == 1 && !goes_on
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ::source::FileId;

    /// What `look` finds in the file `text`.
    fn with<T>(text: &str, look: impl FnOnce(Source<'_>) -> T) -> T {
        let file = SourceFile::new("main.byn", text).unwrap();
        let parsed = parser::parse(FileId::from_index(0), file.text());
        let source = Source {
            tree: parsed.tree(),
            file: &file,
        };
        look(source)
    }

    #[test]
    fn a_loop_tells_what_ends_it_and_what_it_adds_to() {
        let text = "def f(a: Array[f64, 1]) -> f64:\n    total = 0.0\n    count = 0\n    \
                    for x in a:\n        if x < 0.0:\n            break\n        total += x\n        \
                    count += 1\n        last = count\n    return total\n";
        let found = with(text, |source| source.loops().remove(0));
        assert_eq!(found.kind, Kind::For);
        assert_eq!(
            found.exits.iter().map(|exit| exit.0).collect::<Vec<_>>(),
            ["break"]
        );
        assert_eq!(found.sums, ["total"]);
        assert_eq!(found.counters, ["count"]);
        assert!(!found.is_range);
    }

    #[test]
    fn only_a_while_loop_that_steps_once_at_its_end_counts() {
        let counts = |condition: &str, body: &str| {
            let text = format!("def f(n: int):\n    i = 0\n    while {condition}:\n{body}");
            with(&text, |source| source.loops()[0].is_counting)
        };
        assert!(counts("i < n - 1", "        print(i)\n        i += 1\n"));
        assert!(!counts("i < n - 1", "        print(i)\n        i += 2\n"));
        assert!(!counts("i * i < n", "        print(i)\n        i += 1\n"));
        assert!(!counts("i < n", "        i += 1\n        print(i)\n"));
        assert!(!counts(
            "i < n",
            "        if i == 3:\n            i = 7\n        i += 1\n"
        ));
        let skips = "        if i == 3:\n            continue\n        i += 1\n";
        assert!(!counts("i < n", skips));
    }

    #[test]
    fn an_index_leads_to_its_whole_subscript() {
        let text = "def main():\n    print(table[index[i]])\n";
        let quoted = with(text, |source| {
            let start = u32::try_from(text.find("index[i]").unwrap()).unwrap();
            let index = Span::new(FileId::from_index(0), start, start + 8);
            source.quoted(source.subscript(index))
        });
        assert_eq!(quoted, "table[index[i]]");
    }

    #[test]
    fn a_call_is_told_by_what_the_program_writes() {
        let text = "def main():\n    for line in file:\n        total += line.strip() == \"a\"\n        \
                    shown = erf(x) + y\n";
        let work = |call: &str| {
            with(text, |source| {
                let start = text.find(call).unwrap();
                let place = |at: usize| u32::try_from(at).unwrap();
                let file = FileId::from_index(0);
                let (verb, object) =
                    source.work(Span::new(file, place(start), place(start + call.len())));
                format!("{verb} {object}")
            })
        };
        let whole = text[text.find("for").unwrap()..].trim_end();
        assert_eq!(work(whole), "asks for the next item of file");
        assert_eq!(work("line.strip()"), "calls line.strip");
        assert_eq!(work("== \"a\""), "compares a value with \"a\"");
        assert_eq!(work("erf(x) + y"), "works out erf(x) + y");
    }
}
