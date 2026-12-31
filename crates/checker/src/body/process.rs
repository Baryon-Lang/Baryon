//! The standard `sys` and `os` modules' view of the running process (decision 0036):
//! `sys.argv`, `sys.exit(status)`, `os.getenv(name)`, and the four ways to read `os.environ`:
//! `os.environ[name]`, `os.environ.get(name)`, `name in os.environ` and `os.environ.copy()`.
//! The environment is read-only, so anything that would change it is reported here.
//!
//! The compiler builds these in until the standard library can define them, as it builds in
//! `math` and `random`, so they are checked here rather than against declared signatures. A
//! member of `sys` or `os` that decision 0036 has and this slice does not build yet, and one
//! Python has that the decision leaves out, are both reported by name, never given another
//! meaning.

use super::Body;
use super::calls::Arguments;
use super::exclusive::Passed;
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Call, Callee, Integer, Key, Mode, Primitive, Type, TypeKind};

/// Why the environment cannot be changed, and what does the job.
pub(super) const READ_ONLY_ENVIRONMENT: &str = "changing it would race with every thread that \
     reads it; to run a program with another environment, pass it one: \
     `subprocess.run(..., env=...)` (decision 0036)";

impl<'db> Body<'db> {
    /// The type of `sys.argv`: a `list[str]`, a new list of the arguments at each read.
    pub(super) fn argv(&self) -> Type<'db> {
        let str = Type::new(self.db, TypeKind::Str);
        Type::new(self.db, TypeKind::List(str))
    }

    /// Whether `node` names `os.environ`, as `os.environ` or as `environ` after
    /// `from os import environ`.
    pub(super) fn is_environ(&self, node: NodeId) -> bool {
        let name = match self.tree.kind(node) {
            SyntaxKind::Name => Some(node),
            SyntaxKind::Attribute => self.tree.child(node, Role::Attribute),
            _ => None,
        };
        name.and_then(|name| self.lowerer.definition(name))
            .is_some_and(|definition| {
                matches!(definition, Definition::Standard { module: "os", member: Some(member) } if member == "environ")
            })
    }

    /// Whether `function`, the callee of a call, is a method of `os.environ`, such as
    /// `os.environ.get`.
    pub(super) fn environ_value(&self, function: NodeId) -> bool {
        self.tree.kind(function) == SyntaxKind::Attribute
            && self
                .tree
                .child(function, Role::Value)
                .is_some_and(|value| self.is_environ(value))
    }

    /// `os.environ[name]`: the variable's value, a `str`. A variable that is not set panics, as
    /// a missing `dict` key does (decision 0036, part 5).
    pub(super) fn environ_item(&mut self, node: NodeId) -> Type<'db> {
        let str = Type::new(self.db, TypeKind::Str);
        if let Some(index) = self.tree.child(node, Role::Index) {
            let found = self.expression(index, Some(str));
            self.expect(index, str, found, "a variable's name is");
        }
        str
    }

    /// Reports `os.environ` used on its own, as a value: the environment has no type of its
    /// own, only the four ways to read it.
    pub(super) fn environ_alone(&mut self, node: NodeId) -> Type<'db> {
        self.lowerer.error(
            node,
            "`os.environ` is not a value on its own",
            "read one variable, or copy them all",
            Some(
                "the environment is read with `os.environ[name]`, `os.environ.get(name)`, \
                 `name in os.environ` and `os.environ.copy()`, which gives a `dict[str, str]` \
                 (decision 0036)",
            ),
        )
    }

    /// Reports the place `node` when changing it would change the environment, as
    /// `os.environ[name] = value` and `del os.environ[name]` would, and returns whether it did:
    /// the environment is read-only (decision 0036, part 5).
    pub(super) fn environ_changed(&mut self, node: NodeId) -> bool {
        let environ = self.tree.kind(node) == SyntaxKind::Subscript
            && self
                .tree
                .child(node, Role::Value)
                .is_some_and(|value| self.is_environ(value));
        if environ {
            self.read_only_environment(node);
        }
        environ
    }

    /// The error for anything that would change the environment.
    fn read_only_environment(&mut self, node: NodeId) -> Type<'db> {
        self.lowerer.error(
            node,
            "the environment is read-only",
            "cannot be changed",
            Some(READ_ONLY_ENVIRONMENT),
        )
    }

    /// Records a typed call of the method `method` of `os.environ`: `get` as a call of the
    /// built-in `os.getenv`, which it means, with its arguments as written, and `copy` as the
    /// built-in `os.environ.copy`.
    pub(super) fn record_environ(
        &mut self,
        node: NodeId,
        method: &str,
        arguments: &Arguments,
        ty: Type<'db>,
    ) {
        if matches!(ty.kind(self.db), TypeKind::Unknown) {
            return;
        }
        let name = if method == "copy" {
            "os.environ.copy"
        } else {
            "os.getenv"
        };
        let call = Call {
            callee: Callee::Builtin(name.to_owned()),
            type_arguments: Vec::new(),
            arguments: arguments
                .positional
                .iter()
                .map(|&argument| Some(Key(argument)))
                .collect(),
        };
        self.typed.calls.insert(Key(node), call);
    }

    /// `module.member(arguments)` for the `sys`, `os`, `os.path` or `time` module:
    /// `sys.exit(status)` with an optional `int` status, `os.getenv(name)` and
    /// `os.getenv(name, default)` with `str`s, `os.path.getsize(path)`, or `sleep` or one of the
    /// clocks of `time` (the `clock` module).
    pub(super) fn process_call(
        &mut self,
        node: NodeId,
        module: &str,
        member: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        match (module, member) {
            ("sys", "exit") => self.exit(node, arguments),
            ("os", "getenv") => self.getenv(node, "`os.getenv`", arguments),
            ("sys", "_from_library") if self.in_library() => self.origin_call(arguments),
            ("sys", private) if private.starts_with('_') => {
                self.missing_member(node, (module, member), arguments)
            }
            ("time", clock) if super::clock::is_clock(clock) => {
                self.clock_call(node, clock, arguments)
            }
            ("time", "_local_offset" | "_system_number") if self.in_library() => {
                self.number_of_number_call(arguments)
            }
            ("time", "sleep") => self.sleep_call(node, arguments),
            ("os.path", member) => self.os_path_call(node, member, arguments),
            ("time", _) => self.missing_member(node, (module, member), arguments),
            ("os", "putenv" | "unsetenv") => {
                self.untyped(arguments);
                self.read_only_environment(node)
            }
            _ => {
                if module == "os"
                    && let Some(ty) = self.directory_call(node, member, arguments)
                {
                    return ty;
                }
                self.untyped(arguments);
                self.not_built(node, module, member)
            }
        }
    }

    /// `sys._from_library(given)`, which only the standard library may call: whether calling
    /// `given`, a function or a struct with methods, runs the library's code alone, a `bool` known
    /// when compiling. A library function that divides its calls among the cores, or the points
    /// among its calls, asks first, since a program's own may print, read a file, end the program or
    /// look at all of its points together (roadmap 4.2.9.21).
    fn origin_call(&mut self, arguments: &Arguments) -> Type<'db> {
        for &given in &arguments.positional {
            self.expression(given, None);
        }
        Type::new(self.db, TypeKind::Primitive(Primitive::Bool))
    }

    /// `os.environ.get(name)` or `os.environ.get(name, default)`, which mean what
    /// `os.getenv` does, or `os.environ.copy()`, a `dict[str, str]` of every variable; any
    /// other method of `os.environ` is reported.
    pub(super) fn environ_method(
        &mut self,
        node: NodeId,
        method: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        if method == "get" {
            return self.getenv(node, "`os.environ.get`", arguments);
        }
        let empty = arguments.positional.is_empty() && arguments.keywords.is_empty();
        if method == "copy" && empty {
            let str = Type::new(self.db, TypeKind::Str);
            let copy = TypeKind::Dict {
                key: str,
                value: str,
            };
            return Type::new(self.db, copy);
        }
        self.untyped(arguments);
        if method == "copy" {
            return self
                .lowerer
                .error(node, "`copy` takes no arguments", "wrong arguments", None);
        }
        self.not_built(node, "os", &format!("environ.{method}"))
    }

    /// `module.member` of `sys`, `os` or `subprocess` read as a value: `sys.argv` is a
    /// `list[str]`, `os.environ` on its own is an error, and any other member is not built.
    pub(super) fn process_value(&mut self, node: NodeId, module: &str, member: &str) -> Type<'db> {
        match (module, member) {
            ("sys", "argv") => self.argv(),
            ("sys", "stdin" | "stdout" | "stderr") => self.standard_stream(),
            ("os", "environ") => self.environ_alone(node),
            _ => self.not_built(node, module, member),
        }
    }

    /// The error for `module.member` of `sys`, `os` or `subprocess` that is not built.
    pub(super) fn not_built(&mut self, node: NodeId, module: &str, member: &str) -> Type<'db> {
        let message = format!("`{module}.{member}` is not in Baryon yet");
        let built = match module {
            "subprocess" => {
                "`subprocess` has `run`, `check_output`, `check_call`, `CompletedProcess` and \
                 `CalledProcessError` (decision 0036)"
            }
            "os.path" => {
                "`os.path` has `join`, `split`, `splitext`, `basename`, `dirname`, `normpath`, \
                 `abspath`, `relpath`, `commonpath`, `commonprefix`, `isabs`, `expanduser`, \
                 `exists`, `isfile`, `isdir`, `islink`, `getsize`, `getmtime`, `getatime` and \
                 `getctime` (decision 0036)"
            }
            _ => {
                "so far `sys` has `argv`, `exit`, `stdin`, `stdout`, `stderr`, `platform`, \
                 `maxsize` and `byteorder`, and `os` has `environ`, `getenv`, `listdir`, `walk`, \
                 `remove`, `rename`, `mkdir`, `makedirs`, `rmdir`, `getcwd`, `getpid`, \
                 `cpu_count`, `name`, `sep`, `linesep`, `path` and `ErrorKind` (decision 0036)"
            }
        };
        self.lowerer.error(node, &message, "not built", Some(built))
    }

    /// Whether `value`, the whole of a statement, is a call of `sys.exit`: the program ends
    /// there, so control never reaches the next statement, as after `return` (roadmap 1.7.135).
    pub(super) fn ends_program(&self, value: NodeId) -> bool {
        matches!(
            self.typed.calls.get(&Key(value)),
            Some(Call { callee: Callee::Builtin(name), .. }) if name == "sys.exit"
        )
    }

    /// `sys.exit()`, `sys.exit(status)` or `sys.exit(message)`: the status, an `int`, defaults
    /// to 0, and a `str` is written to standard error before the program ends with status 1, as
    /// in Python. The call ends the program, so its type is `None`.
    fn exit(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        self.exit_in_loop(node);
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        if !arguments.keywords.is_empty() || arguments.positional.len() > 1 {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                "`sys.exit` takes one status",
                "wrong arguments",
                Some(
                    "for example `sys.exit(2)`, an `int` from 0 to 255, or \
                     `sys.exit(\"no such file\")`",
                ),
            );
        }
        for &status in &arguments.positional {
            let found = self.expression(status, Some(int));
            if !matches!(found.kind(self.db), TypeKind::Str) {
                self.expect(status, int, found, "an exit status is");
            }
        }
        Type::new(self.db, TypeKind::None)
    }

    /// `name` alone gives a `str | None`, `None` when the variable is not set; with a `str`
    /// default it gives a `str`. `what` names the call in messages.
    fn getenv(&mut self, node: NodeId, what: &str, arguments: &Arguments) -> Type<'db> {
        let str = Type::new(self.db, TypeKind::Str);
        if !arguments.keywords.is_empty() || !(1..=2).contains(&arguments.positional.len()) {
            self.untyped(arguments);
            let message = format!("{what} takes a name and an optional default");
            return self.lowerer.error(
                node,
                &message,
                "wrong arguments",
                Some(
                    "for example `os.getenv(\"HOME\")` or `os.getenv(\"OMP_NUM_THREADS\", \"1\")`",
                ),
            );
        }
        for &argument in &arguments.positional {
            let found = self.expression(argument, Some(str));
            self.expect(argument, str, found, "a variable's name and default are");
        }
        // The default is the result when the variable is not set, so it moves into the call
        // (roadmap 1.9.1144): a borrowed or later-used `str` given as one is an error. The
        // name and the default are one call's arguments, so the default may not move a
        // narrowed variable the name reads, `os.getenv(n.tag, n.name)` (roadmap 1.9.1191,
        // Neon's issue #1643).
        if let [name, default] = arguments.positional[..] {
            let passed = |node, mode| Passed {
                node,
                mode,
                ty: str,
            };
            self.pass(&[passed(name, Mode::Borrow), passed(default, Mode::Owned)]);
        }
        if arguments.positional.len() == 2 {
            str
        } else {
            Type::new(self.db, TypeKind::Optional(str))
        }
    }
}
