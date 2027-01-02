//! Calls: to functions, struct constructors, aliases of `Fixed` vectors, number conversions
//! and the language's built-in functions. Method calls are in the `methods` module, and calls
//! of a value, such as a `Callable` parameter, in `value_calls`.

use super::exclusive::Passed;
use super::quantities::written_calls::makes_unit;
use super::{Body, relations};
use crate::outline::{Base, Kind, outline};
use database::{Definition, File, library_module};
use syntax::{NodeId, Role, SyntaxKind};
use types::{
    Call, Callee, Declaration, Item, Key, Mode, Nominal, Parameter, Signature, Type, TypeKind,
};

/// The arguments of one call, as written.
#[derive(Clone)]
pub(super) struct Arguments {
    /// The positional arguments, in order.
    pub(super) positional: Vec<NodeId>,
    /// The keyword arguments: each `Keyword` node's `Name` and `Value`.
    pub(super) keywords: Vec<(NodeId, NodeId)>,
}

impl<'db> Body<'db> {
    /// The type of a call, after checking its arguments. `expected` is the type the context
    /// needs, which gives `Array.zeros(n)` its element type.
    pub(super) fn call(&mut self, node: NodeId, expected: Option<Type<'db>>) -> Type<'db> {
        let listed = self.listed.contains(&node);
        if let Some(list) = listed.then(|| self.walked_call(node)).flatten() {
            return list;
        }
        let arguments = self.arguments(node);
        let Some(function) = self.tree.child(node, Role::Function) else {
            return self.untyped(&arguments);
        };
        let resolved = match self.tree.kind(function) {
            SyntaxKind::Name => self.lowerer.definition(function),
            SyntaxKind::Attribute => (self.tree.child(function, Role::Attribute))
                .and_then(|attribute| self.lowerer.definition(attribute)),
            _ => None,
        };
        let refused = self
            .untyped_call(node, function, &arguments)
            .or_else(|| self.star_outside_value(function, resolved, &arguments))
            .or_else(|| self.generator_outside_builtin(function, resolved, &arguments));
        if let Some(error) = refused {
            return error;
        }
        let callee = self.tree.text(function, self.text).to_owned();
        let ty = match resolved {
            Some(&Definition::Item(file, name)) if self.is_path_class(file, name) => {
                self.path_new(node, &arguments)
            }
            Some(&Definition::Item(file, name)) if self.is_dataset_class(file, name) => {
                self.netcdf_call(node, "Dataset", &arguments)
            }
            Some(&Definition::Item(file, name)) if self.is_h5by_file_class(file, name) => {
                self.h5by_call(node, "File", &arguments)
            }
            Some(&Definition::Item(file, name)) => self
                .expected_constructor(node, (file, name), &arguments, expected)
                .unwrap_or_else(|| self.routed_call(node, &callee, (file, name), &arguments)),
            Some(Definition::Builtin("Array")) => self.array_from_list(node, &arguments, expected),
            Some(Definition::Builtin("DataFrame")) => self.frame_new(node, &arguments, expected),
            Some(Definition::Builtin("open")) => {
                let ty = self.open(node, &arguments);
                self.record_open(node, &arguments, ty);
                ty
            }
            Some(Definition::Builtin("set")) => self.set_call(node, &arguments, expected),
            Some(Definition::Builtin(name)) if makes_unit(name) => {
                self.unit_made(node, name, &arguments)
            }
            Some(Definition::Builtin("next")) => self.next_call(node, &arguments),
            Some(Definition::Builtin(builtin)) => self.builtin(node, builtin, &arguments),
            Some(Definition::Standard {
                module: "math",
                member: Some(member),
            }) => {
                let member = member.clone();
                let ty = self.math(node, &member, &arguments);
                ty.unwrap_or_else(|| self.missing_member(node, ("math", &member), &arguments))
            }
            Some(Definition::Standard {
                module: "random",
                member: Some(member),
            }) if member == "Philox" => self.philox(node, &arguments),
            Some(Definition::Standard {
                module: module @ ("sys" | "os" | "os.path" | "time"),
                member: Some(member),
            }) => {
                let (module, member) = (*module, member.clone());
                self.process_call(node, module, &member, &arguments)
            }
            Some(Definition::Standard {
                module,
                member: Some(member),
            }) if super::module_calls::TYPED_MODULES.contains(module) => {
                let (module, member) = (*module, member.clone());
                self.module_call(node, (module, &member), &arguments, expected)
            }
            Some(Definition::Local(_)) => {
                let ty = self.expression(function, None);
                self.call_value((node, function), &callee, ty, &arguments)
            }
            None if self.environ_value(function) => {
                let method = self.tree.child(function, Role::Attribute);
                let method = method.map_or("", |method| self.tree.text(method, self.text));
                let method = method.to_owned();
                let ty = self.environ_method(node, &method, &arguments);
                self.record_environ(node, &method, &arguments, ty);
                ty
            }
            None if self.tree.kind(function) == SyntaxKind::Attribute => {
                self.attribute_call(node, function, &arguments, expected)
            }
            // Any other expression, such as the result of a call, `p.derivative()(2.0)`, or
            // an element, `fs[0](2.0)`, is called as its value is.
            None if self.tree.kind(function) != SyntaxKind::Name => {
                let ty = self.expression(function, None);
                self.call_value((node, function), &callee, ty, &arguments)
            }
            Some(_) | None => self.unresolved_call(node, resolved, &arguments),
        };
        if !self.typed.calls.contains_key(&Key(node)) {
            self.record_builtin(node, function, &arguments, ty);
        }
        self.deprecated_call(node, function);
        ty
    }

    /// The arguments of a call, split into positional and keyword.
    pub(super) fn arguments(&self, call: NodeId) -> Arguments {
        let mut arguments = Arguments {
            positional: Vec::new(),
            keywords: Vec::new(),
        };
        let items = self
            .tree
            .child(call, Role::Arguments)
            .into_iter()
            .flat_map(|list| self.tree.children_with(list, Role::Item));
        for item in items {
            if self.tree.kind(item) == SyntaxKind::Keyword {
                if let (Some(name), Some(value)) = (
                    self.tree.child(item, Role::Name),
                    self.tree.child(item, Role::Value),
                ) {
                    // A keyword given again is the syntax check's to report, for every call at
                    // once; here the first one stands (roadmap 1.9.1372).
                    let text = |node| self.tree.text(node, self.text);
                    let mut earlier = arguments.keywords.iter();
                    if earlier.all(|&(other, _)| text(other) != text(name)) {
                        arguments.keywords.push((name, value));
                    }
                }
            } else {
                arguments.positional.push(item);
            }
        }
        arguments
    }

    /// The type of a call of the item `name` of `file`, written as `callee`, checked as the
    /// library function its arguments route it to: the events form of `solve_ivp`
    /// (decision 0065). The quantities of `u.allclose` and `u.isclose` become numbers in one
    /// unit first (`closeness.rs`), `u.get_physical_type` is answered from a type, and
    /// `fits.GroupData` takes an array of any rank (`fits_groups.rs`). One that cannot be routed
    /// is reported, and is unknown, as is a frame class given a position (`held_frames.rs`).
    fn routed_call(
        &mut self,
        node: NodeId,
        callee: &str,
        (file, name): (File, NodeId),
        arguments: &Arguments,
    ) -> Type<'db> {
        if let Some(error) = self.frame_given_position(node, callee, (file, name), arguments) {
            return error;
        }
        if let Some(kind) = self.physical_type_called(node, (file, name), arguments) {
            return kind;
        }
        if self.is_group_data_class(file, name) {
            return self.group_data_made(node, arguments);
        }
        let (file, name) = self.sized_choices((file, name), arguments);
        match self.ode_method(file, name, arguments) {
            Ok(item) => self.call_in_one_unit(node, callee, item, arguments),
            Err(error) => error,
        }
    }

    /// Types every argument with no expectation, for a call this slice cannot check, and gives
    /// the call an unknown type. The name of a class or of a built-in type is passed over: the
    /// call, `bytest.raises(ValueError)` or `a.astype(int, f32)`, may be one that takes types, and
    /// it has its own error.
    pub(super) fn untyped(&mut self, arguments: &Arguments) -> Type<'db> {
        let keywords = arguments.keywords.iter().map(|&(_, value)| value);
        for argument in arguments.positional.iter().copied().chain(keywords) {
            // `list[Star]` names a type as `Star` does.
            let named = match self.tree.kind(argument) {
                SyntaxKind::Subscript => self.tree.child(argument, Role::Value),
                _ => Some(argument),
            };
            let is_type = named.is_some_and(|named| self.names_type(named));
            // A lambda takes its parameters' types from the call, which is the one at fault.
            if !is_type && self.tree.kind(argument) != SyntaxKind::Lambda {
                self.expression(argument, None);
            }
        }
        self.lowerer.unknown()
    }

    /// A call to a module-level definition: a function, a struct's constructor, or an alias.
    pub(super) fn call_item(
        &mut self,
        node: NodeId,
        callee: &str,
        file: File,
        name: NodeId,
        arguments: &Arguments,
    ) -> Type<'db> {
        self.take_iterables((file, name), arguments);
        let overloads = self.overloads(file, name);
        let name = if overloads.is_empty() {
            if library_module(file.source(self.db).name()).is_some()
                && let Err(error) = self.single_function_literals(callee, file, name, arguments)
            {
                self.untyped(arguments);
                return error;
            }
            name
        } else {
            match self.choose_overload(node, callee, file, &overloads, arguments) {
                Ok(chosen) => chosen,
                Err(error) => {
                    self.untyped(arguments);
                    return error;
                }
            }
        };
        let Some(kind) = outline(self.db, file)
            .get(name)
            .map(|entry| entry.kind.clone())
        else {
            return self.untyped(arguments);
        };
        if let Some(first) = self.initializer(&kind, file, name) {
            return self.overloaded_initialized(node, callee, (file, name), first, arguments);
        }
        let item = Item::new(self.db, self.lowerer.package, file, name);
        let declaration = self.db.declaration(item).declaration.clone();
        match (kind, declaration) {
            (Kind::Function, Declaration::Function(signature)) => {
                let (function, before) = (Callee::Function(item), self.lowerer.diagnostics.len());
                let returns = self.check_call(node, callee, &signature, None, function, arguments);
                self.unfixed_type_argument((node, before), callee, &signature, arguments)
                    .unwrap_or(returns)
            }
            (Kind::Class(class), Declaration::Struct { fields, .. })
                if class.base != Base::Enum =>
            {
                let type_parameters: Vec<Type<'db>> = class
                    .type_parameters
                    .iter()
                    .map(|&parameter| {
                        Type::new(
                            self.db,
                            TypeKind::Parameter {
                                file,
                                name: parameter,
                            },
                        )
                    })
                    .collect();
                let nominal = Nominal {
                    file,
                    name,
                    arguments: type_parameters.clone(),
                };
                let parameters = fields
                    .into_iter()
                    .map(|field| Parameter {
                        name: field.name,
                        ty: field.ty,
                        mode: Mode::Owned,
                        default: field.default,
                    })
                    .collect();
                let constructor = Signature {
                    type_parameters,
                    parameters,
                    returns: Type::new(self.db, TypeKind::Struct(nominal)),
                    borrows: false,
                };
                let (built, before) = (Callee::Constructor(item), self.lowerer.diagnostics.len());
                let returns = self.check_call(node, callee, &constructor, None, built, arguments);
                self.unfixed_type_argument((node, before), callee, &constructor, arguments)
                    .unwrap_or(returns)
            }
            (Kind::Class(_), Declaration::Enum { .. }) => {
                self.member_of_value(node, callee, item, arguments)
            }
            (Kind::Alias, Declaration::Alias(ty)) => self.construct(node, callee, ty, arguments),
            (Kind::Class(_), Declaration::Trait { .. }) => {
                self.untyped(arguments);
                let message = format!("`{callee}` is a trait, which cannot be built");
                self.lowerer.error(
                    node,
                    &message,
                    "not a struct",
                    Some("build a struct that implements it instead"),
                )
            }
            (Kind::Constant, declaration) => {
                self.constant_called(node, callee, &declaration, arguments)
            }
            _ => self.untyped(arguments),
        }
    }

    /// A call to a constant, which only a unit that is a logarithm takes, `u.mag(u.ct / u.s)`.
    fn constant_called(
        &mut self,
        node: NodeId,
        callee: &str,
        declaration: &Declaration<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        if let Declaration::Constant { ty, .. } = declaration
            && let TypeKind::Unit(unit) = ty.kind(self.db)
        {
            return self.unit_with_reference(node, unit, arguments);
        }
        self.untyped(arguments);
        let message = format!("`{callee}` is a constant, which cannot be called");
        self.lowerer.error(node, &message, "not a function", None)
    }

    /// A call to a type an alias names: `Vec3(1.0, 0.0, 0.0)` builds a `Fixed` vector from
    /// its elements, and an alias of a struct builds the struct.
    fn construct(
        &mut self,
        node: NodeId,
        callee: &str,
        ty: Type<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        match ty.kind(self.db) {
            TypeKind::Struct(nominal) => self.aliased_constructor(node, nominal, arguments),
            TypeKind::Fixed { element, shape } => {
                let (element, shape) = (*element, shape.clone());
                for &(_, value) in &arguments.keywords {
                    self.expression(value, None);
                }
                let matched = arguments.keywords.is_empty()
                    && self.fixed_elements(&arguments.positional, element, shape.lengths());
                if !matched {
                    let message = format!("`{callee}` needs its elements in the shape `{shape}`");
                    let hint = if shape.rank() == 1 {
                        format!(
                            "for example `{callee}({})`",
                            vec!["0.0"; usize::try_from(shape.elements()).unwrap_or(0).min(4)]
                                .join(", ")
                        )
                    } else {
                        "write each row as a tuple: `Mat3((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))`".to_owned()
                    };
                    return self.lowerer.error(
                        node,
                        &message,
                        "wrong number of elements",
                        Some(&hint),
                    );
                }
                ty
            }
            _ => self.untyped(arguments),
        }
    }

    /// Reports the parameters of `callee` with no default that no argument was `given` for, and
    /// returns the error's type when there are any.
    fn missing(
        &mut self,
        node: NodeId,
        callee: &str,
        parameters: &[Parameter],
        given: &[bool],
    ) -> Option<Type<'db>> {
        let missing: Vec<String> = parameters
            .iter()
            .zip(given)
            .filter(|(parameter, given)| !**given && !parameter.default)
            .map(|(parameter, _)| format!("`{}`", parameter.name))
            .collect();
        if missing.is_empty() {
            return None;
        }
        let plural = if missing.len() == 1 { "" } else { "s" };
        let message = format!(
            "`{callee}` is missing the argument{plural} {}",
            missing.join(", ")
        );
        let hint = self.missing_hint(callee, parameters);
        Some(
            self.lowerer
                .error(node, &message, "missing arguments", hint),
        )
    }

    /// Checks a call's arguments against `signature`, and returns the call's type. A method
    /// call's `receiver` is already checked, and given for the first parameter, `self`. A
    /// generic signature's type arguments are inferred from the arguments. Then the
    /// arguments, the receiver among them, are checked for exclusivity (the `exclusive`
    /// module), and the call is recorded as calling `target` for the stages after the checker.
    pub(super) fn check_call(
        &mut self,
        node: NodeId,
        callee: &str,
        signature: &Signature<'db>,
        receiver: Option<Passed<'db>>,
        target: Callee<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        if signature.borrows {
            self.untyped(arguments);
            return self.borrowed_by_name(node, callee);
        }
        let skip = usize::from(receiver.is_some());
        let parameters = signature.parameters.get(skip..).unwrap_or_default();
        if arguments.positional.len() > parameters.len() {
            return self.too_many_arguments(node, callee, &target, parameters.len(), arguments);
        }
        let mut pairs: Vec<(NodeId, usize)> =
            arguments.positional.iter().copied().zip(0..).collect();
        let mut given = vec![false; parameters.len()];
        given[..pairs.len()].fill(true);
        for &(name, value) in &arguments.keywords {
            let written = self.tree.text(name, self.text);
            match parameters
                .iter()
                .position(|parameter| parameter.name == written)
            {
                Some(index) if given[index] => {
                    self.expression(value, None);
                    let message = format!("`{written}` is given twice");
                    self.lowerer
                        .error(name, &message, "already given by position", None);
                }
                Some(index) => {
                    given[index] = true;
                    pairs.push((value, index));
                }
                None => {
                    self.expression(value, None);
                    let message = format!("`{callee}` has no parameter `{written}`");
                    let advice = self.unknown_parameter_note(&target, callee, written, parameters);
                    self.lowerer
                        .error(name, &message, "unknown parameter", advice.as_deref());
                }
            }
        }
        self.passed_the_wrong_way(node, callee, &target, parameters, arguments);
        let refused = self.missing(node, callee, parameters, &given);
        let (returns, found, type_arguments) = if signature.type_parameters.is_empty() {
            let (each, rows) = (self.is_elementwise(&target), self.takes_rows(&target));
            let file = self.callee_file(&target);
            let found: Vec<Type<'db>> = pairs
                .iter()
                .map(|&(argument, index)| match &parameters[index] {
                    parameter if rows => self.row_argument(argument, parameter),
                    parameter => self.argument(argument, parameter, each, file),
                })
                .collect();
            let returns = self.applied(node, callee, signature.returns, &found, each);
            (returns, found, Vec::new())
        } else {
            self.generic_call(node, callee, signature, parameters, &pairs)
        };
        self.through_parameters(node, callee, &target, signature, &type_arguments);
        let mut slots = vec![None; signature.parameters.len()];
        for (slot, argument) in receiver
            .as_ref()
            .map(|receiver| (0, receiver.node))
            .into_iter()
            .chain(
                pairs
                    .iter()
                    .map(|&(argument, index)| (index + skip, argument)),
            )
        {
            if let Some(slot) = slots.get_mut(slot) {
                *slot = Some(Key(argument));
            }
        }
        self.typed.calls.insert(
            Key(node),
            Call {
                callee: target,
                type_arguments,
                arguments: slots,
            },
        );
        let passed: Vec<Passed<'db>> = receiver
            .into_iter()
            .chain(pairs.iter().zip(found).map(|(&(node, index), ty)| Passed {
                node,
                mode: parameters[index].mode,
                ty,
            }))
            .collect();
        self.pass(&passed);
        // A method that returns nothing was taken for one that does, as `ax2 = ax.twinx()` is, so
        // what is done with the result says nothing new.
        match refused {
            Some(error) if matches!(returns.kind(self.db), TypeKind::None) => error,
            _ => returns,
        }
    }

    /// Checks one argument against its parameter, and returns the argument's type. For an
    /// `@elementwise` function, `each`, an array's element is checked instead. `file` is the
    /// callee's, when it is a function or a method: a library's may take a unit's name.
    pub(super) fn argument(
        &mut self,
        argument: NodeId,
        parameter: &Parameter<'db>,
        each: bool,
        file: Option<File>,
    ) -> Type<'db> {
        if let Some(refused) =
            file.and_then(|file| self.refused_setting(file, &parameter.name, argument))
        {
            return refused;
        }
        if self.takes_json(parameter, file) {
            return self.json_argument(argument, parameter);
        }
        let found = self.expression(argument, Some(parameter.ty));
        if file.is_some_and(|file| self.takes_unit_name(file, parameter, found)) {
            return found;
        }
        let element = if each { self.element_of(found) } else { found };
        let converted = !each && self.unit_expected(argument, parameter.ty, found);
        if !converted
            && !relations::compatible(self.db, parameter.ty, element)
            && !self.unchecked(argument, parameter.ty, found)
        {
            let message = format!(
                "`{}` has type `{}`, found `{}`",
                parameter.name,
                self.show(parameter.ty),
                self.show(found)
            );
            let label = format!("type `{}`", self.show(found));
            let note = self
                .callable_struct_note(parameter.ty, found)
                .map(str::to_owned)
                .or_else(|| self.conversion_note(argument, parameter.ty, found))
                .or_else(|| self.function_note(parameter.ty, found))
                .or_else(|| self.one_number_note(file, parameter.ty, found))
                .or_else(|| {
                    let note = self.colorbar_note(file, parameter, found);
                    let note = note.or_else(|| self.day_note(file, found));
                    note.map(str::to_owned)
                });
            self.lowerer
                .error(argument, &message, &label, note.as_deref());
        } else if parameter.mode == Mode::InOut {
            // A narrowed variable is changed as the type it was narrowed to, though it may be
            // read whole: the call may store `None` in a `Cat | Dog | None` that the caller
            // still takes for a `Cat | Dog` (roadmap 1.9.313).
            let changed = self.narrowed_local(argument).map_or(found, |(_, ty)| ty);
            self.in_out_argument(argument, parameter, changed);
        }
        found
    }
}
