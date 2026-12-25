//! Whether a struct defines the methods of the traits it names (decision 0031), checked at
//! the class: each method of each trait it names, and of each trait those require, is defined
//! by the struct or an embedded struct, with the trait's parameters, modes and return type,
//! `Self` read as the struct. The receiver's type is not compared, so a method promoted from an
//! embedded struct, whose `self` is that struct, satisfies the trait, unless it takes `self` as
//! `Owned`, which would move the embedded field out of the outer struct.

use crate::body::relations;
use crate::classes::Classes;
use crate::embed::{self, Lookup, Own};
use crate::outline::Entry;
use crate::passing::one_way;
use crate::traits::{self, UserTrait, user_trait};
use diagnostics::Diagnostic;
use syntax::{NodeId, Role};
use types::{Declaration, Item, Mode, Nominal, Signature, Type, TypeDb, TypeKind};

impl<'db> Classes<'db> {
    /// Reports each method of each trait the struct names, or a trait one requires, that the
    /// struct does not define, or defines with another signature. Each trait method is checked
    /// once, at the first base that brings it in.
    pub(crate) fn conformance(
        &self,
        entry: &Entry,
        nominal: &Nominal<'db>,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let implementor = Type::new(self.db, TypeKind::Struct(nominal.clone()));
        let written = self.text(entry.name);
        let bases: Vec<NodeId> = self
            .tree
            .child(entry.statement, Role::Arguments)
            .into_iter()
            .flat_map(|arguments| self.tree.children_with(arguments, Role::Item))
            .collect();
        let mut checked: Vec<Item<'db>> = Vec::new();
        for base in bases {
            let Some(named) = user_trait(self.db, self.package, self.file, base) else {
                continue;
            };
            // The compiler writes `Fields`'s class functions; where it cannot, the field or
            // the type parameter that stops it is reported instead (decision 0096).
            if crate::fields::is_fields_trait(self.db, (named.file, named.name)) {
                continue;
            }
            for user in traits::closure(self.db, self.package, [named]) {
                for method in user.own_methods(self.db, self.package) {
                    if checked.contains(&method) {
                        continue;
                    }
                    checked.push(method);
                    let Declaration::Function(required) = &self.db.declaration(method).declaration
                    else {
                        continue;
                    };
                    let required = self.replace_self(required, user, implementor);
                    let name = self.method_name(method);
                    let trait_name = user.name(self.db);
                    let found = match embed::lookup(self.db, self.package, nominal, &name) {
                        Lookup::Found {
                            member:
                                Own::Method {
                                    item,
                                    parameters,
                                    arguments,
                                },
                            owner,
                            path,
                        } => Some((item, parameters, arguments, owner, path)),
                        Lookup::Ambiguous(_) => continue,
                        Lookup::Found { .. } | Lookup::Missing => None,
                    };
                    let Some((item, parameters, arguments, owner, path)) = found else {
                        diagnostics.push(
                            Diagnostic::error(format!(
                                "`{written}` does not define `{name}`, which the trait \
                                 `{trait_name}` lists"
                            ))
                            .with_primary(self.tree.span(base), "the trait is named here")
                            .with_note(format!(
                                "add `{}` to `{written}`",
                                self.show(&name, &required)
                            )),
                        );
                        continue;
                    };
                    let Some((item, defined)) =
                        self.implementing(item, (&owner, &parameters, &arguments), &required)
                    else {
                        continue;
                    };
                    let promoted_owned = !path.is_empty()
                        && defined
                            .parameters
                            .first()
                            .is_some_and(|receiver| receiver.mode == Mode::Owned);
                    if promoted_owned {
                        diagnostics.push(self.owned_promotion(base, written, &name, &owner));
                    } else if !signature_matches(self.db, &required, (&defined, &owner)) {
                        let owner_name = self.class_name(&owner);
                        let tree = self.db.parse(item.file(self.db)).tree();
                        diagnostics.push(
                            Diagnostic::error(format!(
                                "`{owner_name}.{name}` does not match `{name}` in the trait \
                                 `{trait_name}`"
                            ))
                            .with_primary(self.tree.span(base), "the trait is named here")
                            .with_secondary(tree.span(item.name(self.db)), "defined here")
                            .with_note(format!(
                                "`{trait_name}` lists `{}`",
                                self.show(&name, &required)
                            ))
                            .with_note(format!(
                                "`{owner_name}` defines `{}`",
                                self.show(&name, &defined)
                            )),
                        );
                    } else {
                        diagnostics.extend(self.narrower(
                            (base, &trait_name, &name),
                            (method, &required),
                            (item, &defined, &owner),
                        ));
                    }
                }
            }
        }
    }

    /// The error for the method `name` of `owner`, `defined`, when it refuses a call that the
    /// method `required` of the trait `trait_name`, named at `base`, takes: it has a parameter
    /// passed by name only, or by position only, that the trait's method takes the other way, or
    /// no default where the trait's has one.
    fn narrower(
        &self,
        (base, trait_name, name): (NodeId, &str, &str),
        (method, required): (Item<'db>, &Signature<'db>),
        (item, defined, owner): (Item<'db>, &Signature<'db>, &Nominal<'db>),
    ) -> Option<Diagnostic> {
        let (asked, taken) = (one_way(self.db, method), one_way(self.db, item));
        let mut pairs = required.parameters.iter().zip(&defined.parameters).skip(1);
        let narrowed = pairs.find_map(|(wanted, found)| {
            let parameter = &found.name;
            if taken.by_name(parameter) && !asked.by_name(&wanted.name) {
                Some((parameter, "name", "*"))
            } else if taken.by_position(parameter) && !asked.by_position(&wanted.name) {
                Some((parameter, "position", "/"))
            } else {
                None
            }
        });
        let Some((parameter, only, mark)) = narrowed else {
            return self.without_default(
                (base, trait_name, name),
                required,
                (item, defined, owner),
            );
        };
        let owner_name = self.class_name(owner);
        let tree = self.db.parse(item.file(self.db)).tree();
        Some(
            Diagnostic::error(format!(
                "`{owner_name}.{name}` does not take every call of `{name}` in the trait \
                 `{trait_name}`"
            ))
            .with_primary(self.tree.span(base), "the trait is named here")
            .with_secondary(tree.span(item.name(self.db)), "defined here")
            .with_note(format!(
                "it takes `{parameter}` by {only} only: write `{mark}` in the trait's method too"
            )),
        )
    }

    /// The error for the method `name` of `owner`, `defined`, when it has no default for a parameter
    /// that has one in the method `required` of the trait `trait_name`, named at `base`: a call
    /// through the trait may leave that argument out, and takes the default of this method.
    fn without_default(
        &self,
        (base, trait_name, name): (NodeId, &str, &str),
        required: &Signature<'db>,
        (item, defined, owner): (Item<'db>, &Signature<'db>, &Nominal<'db>),
    ) -> Option<Diagnostic> {
        let (_, found) = required
            .parameters
            .iter()
            .zip(&defined.parameters)
            .find(|(wanted, found)| wanted.default && !found.default)?;
        let parameter = &found.name;
        let owner_name = self.class_name(owner);
        let tree = self.db.parse(item.file(self.db)).tree();
        Some(
            Diagnostic::error(format!(
                "`{owner_name}.{name}` has no default for `{parameter}`, which `{name}` in the \
                 trait `{trait_name}` has"
            ))
            .with_primary(self.tree.span(base), "the trait is named here")
            .with_secondary(tree.span(item.name(self.db)), "defined here")
            .with_note(format!(
                "a call through the trait may leave `{parameter}` out and takes the default of \
                 `{owner_name}.{name}`: give it one"
            )),
        )
    }

    /// The error for a trait method that a struct gets from an embedded struct, `owner`, whose
    /// method takes its `self` as `Owned`: called through the trait, it would move the embedded
    /// field out of the outer struct.
    fn owned_promotion(
        &self,
        base: NodeId,
        written: &str,
        name: &str,
        owner: &Nominal<'db>,
    ) -> Diagnostic {
        let owner_name = self.class_name(owner);
        Diagnostic::error(format!(
            "`{written}` gets `{name}` from the embedded `{owner_name}`, which takes it as `Owned`"
        ))
        .with_primary(self.tree.span(base), "the trait is named here")
        .with_note(format!(
            "called through the trait, it would move the `{owner_name}` out of a `{written}`; \
             define `{name}` on `{written}` itself"
        ))
    }

    /// The definition of `item`'s name, a method of `owner` whose class has the type
    /// `parameters` set to `arguments`, that implements the trait method `required`, with its
    /// signature: of a method defined more than once, the one with the trait's signature
    /// (decision 0086, point 5), and otherwise `item`.
    fn implementing(
        &self,
        item: Item<'db>,
        (owner, parameters, arguments): (&Nominal<'db>, &[NodeId], &[Type<'db>]),
        required: &Signature<'db>,
    ) -> Option<(Item<'db>, Signature<'db>)> {
        let (item, defined) =
            embed::matching_overload(self.db, self.package, owner, item, required);
        if let Some(defined) = defined {
            return Some((item, defined));
        }
        let Declaration::Function(defined) = &self.db.declaration(item).declaration else {
            return None;
        };
        let defined =
            relations::substitute_signature(self.db, defined, owner.file, parameters, arguments);
        Some((item, defined))
    }

    /// The name of the method `method`.
    fn method_name(&self, method: Item<'db>) -> String {
        let file = method.file(self.db);
        self.db
            .parse(file)
            .tree()
            .text(method.name(self.db), file.source(self.db).text())
            .to_owned()
    }

    /// `signature`, a method of the trait `user`, with `Self` replaced by `implementor`.
    fn replace_self(
        &self,
        signature: &Signature<'db>,
        user: UserTrait,
        implementor: Type<'db>,
    ) -> Signature<'db> {
        relations::substitute_signature(self.db, signature, user.file, &[user.name], &[implementor])
    }

    /// A method's signature as a program writes it: `def energy(self) -> f64`.
    fn show(&self, name: &str, signature: &Signature<'db>) -> String {
        let parameters: Vec<String> = signature
            .parameters
            .iter()
            .enumerate()
            .map(|(position, parameter)| {
                let ty = parameter.ty.display(self.db).to_string();
                let ty = match parameter.mode {
                    Mode::Borrow => ty,
                    Mode::InOut => format!("InOut[{ty}]"),
                    Mode::Owned => format!("Owned[{ty}]"),
                };
                // A first parameter of a type no struct is, `this: list[i64]`, is shown with
                // it, since that type is why the method does not match (roadmap 1.9.1104).
                let receiver = position == 0
                    && (matches!(parameter.ty.kind(self.db), TypeKind::Struct(_))
                        || relations::is_unknown(self.db, parameter.ty));
                match (position, parameter.mode) {
                    (0, _) if !receiver => format!("{}: {ty}", parameter.name),
                    (0, Mode::Borrow) => parameter.name.clone(),
                    (0, Mode::InOut) => format!("{}: InOut[Self]", parameter.name),
                    (0, Mode::Owned) => format!("{}: Owned[Self]", parameter.name),
                    _ => format!("{}: {ty}", parameter.name),
                }
            })
            .collect();
        let returns = match signature.returns.kind(self.db) {
            TypeKind::None => String::new(),
            TypeKind::Fallible { value, errors } if signature.borrows => {
                let errors: Vec<String> = errors
                    .iter()
                    .map(|error| error.display(self.db).to_string())
                    .collect();
                let value = value.display(self.db);
                format!(" -> Raises[Borrow[{value}], {}]", errors.join(" | "))
            }
            _ if signature.borrows => {
                format!(" -> Borrow[{}]", signature.returns.display(self.db))
            }
            _ => format!(" -> {}", signature.returns.display(self.db)),
        };
        format!("def {name}({}){returns}", parameters.join(", "))
    }
}

/// Whether the method `defined`, which the struct `owner` declares, matches the required one:
/// the same number of parameters, the same modes, a receiver of `owner` itself, the same types
/// after it, the same return type, and no type parameters. A type unknown from an earlier
/// error matches anything. A first parameter of another type, `def deref(this: list[i64])`,
/// is a function of the class, not a method, and a call through a trait would pass the struct
/// as that type (roadmap 1.9.1104, Neon's issue #1520).
pub(crate) fn signature_matches<'db>(
    db: &'db dyn TypeDb,
    required: &Signature<'db>,
    (defined, owner): (&Signature<'db>, &Nominal<'db>),
) -> bool {
    let same = |a: Type<'db>, b: Type<'db>| {
        a == b || relations::is_unknown(db, a) || relations::is_unknown(db, b)
    };
    // A trait's class function, such as `Fields.fields()` (decision 0096), takes no receiver,
    // so every parameter is compared; a method's receiver, which may be an embedded struct's
    // own, only has to be the struct.
    let defines_method = takes_owner(db, defined, owner);
    let method = defines_method || takes_owner(db, required, owner);
    defined.type_parameters.is_empty()
        && (!method || defines_method)
        && required.parameters.len() == defined.parameters.len()
        && required
            .parameters
            .iter()
            .zip(&defined.parameters)
            .enumerate()
            .all(|(position, (wanted, found))| {
                wanted.mode == found.mode
                    && ((method && position == 0) || same(wanted.ty, found.ty))
            })
        && same(required.returns, defined.returns)
        && required.borrows == defined.borrows
}

/// Whether the first parameter of `signature`, a method the struct `owner` declares, takes a
/// value of `owner` itself, as `self` does, or a type unknown from an earlier error. A call
/// through a value or a type parameter passes the struct there, so any other type would read
/// the struct's bytes as something else (roadmap 1.9.1104 and 1.9.1105).
pub(crate) fn takes_owner<'db>(
    db: &'db dyn TypeDb,
    signature: &Signature<'db>,
    owner: &Nominal<'db>,
) -> bool {
    signature.parameters.first().is_some_and(|first| {
        relations::is_unknown(db, first.ty)
            || matches!(
                first.ty.kind(db),
                TypeKind::Struct(own) if (own.file, own.name) == (owner.file, owner.name)
            )
    })
}
