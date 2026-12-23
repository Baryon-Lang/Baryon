//! Names reached through embedded fields (decision 0031): `ion.m` reads `ion.particle.m` when
//! `Ion` declares `particle: Embed[Particle]`.
//!
//! A name is looked for on the struct itself first, then on the structs it embeds, then on the
//! structs those embed, one depth at a time. The first depth that has the name decides: a name
//! the struct defines itself hides an embedded one, and two embedded structs that both provide
//! it at that depth are ambiguous, which the class check reports at the class. Embedding costs
//! nothing at run time: the path found becomes field projections, the same offsets as writing
//! `ion.particle.m`.

use crate::body::relations;
use crate::outline::{Kind, outline};
use crate::receivers;
use database::Package;
use syntax::NodeId;
use types::{Declaration, Item, Nominal, Signature, Type, TypeDb, TypeKind};

/// A field or method of one struct, found by name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Own<'db> {
    /// A field, with the struct's type arguments substituted into its type.
    Field(Type<'db>),
    /// A method, with the struct's class's type parameters and its type arguments, to
    /// substitute into the method's signature.
    Method {
        /// The method.
        item: Item<'db>,
        /// The `Name` nodes of the class's type parameters.
        parameters: Vec<NodeId>,
        /// The struct's type arguments.
        arguments: Vec<Type<'db>>,
    },
}

/// The result of looking a name up on a struct and the structs it embeds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Lookup<'db> {
    /// Found once at the shallowest depth that has it.
    Found {
        /// The position of each embedded field passed through, outermost first; empty for the
        /// struct's own name.
        path: Vec<u32>,
        /// The struct that has the name, with its type arguments: the outer struct itself, or
        /// the one at the end of `path`.
        owner: Nominal<'db>,
        /// What the name is there.
        member: Own<'db>,
    },
    /// Provided by two or more embedded structs at the same depth, each reached by its path.
    Ambiguous(Vec<Vec<u32>>),
    /// Neither the struct nor any struct it embeds has the name.
    Missing,
}

/// The most depths of embedded fields [`lookup`] searches.
const MOST_DEPTHS: usize = 64;

/// The name `wanted` on the struct `nominal` of `package`, or on a struct it embeds.
///
/// Cost: one cached declaration per struct visited; each depth is searched once, and a struct
/// reached twice, through an embedding cycle that the class check reports, is not searched
/// again.
pub(crate) fn lookup<'db>(
    db: &'db dyn TypeDb,
    package: Package,
    nominal: &Nominal<'db>,
    wanted: &str,
) -> Lookup<'db> {
    let mut level: Vec<(Vec<u32>, Nominal<'db>)> = vec![(Vec::new(), nominal.clone())];
    // Each instantiation is its own struct: kept apart by class alone, `Box[str]` embedded
    // after `Box[f64]` was never searched (roadmap 1.9.893).
    let mut visited: Vec<Nominal<'db>> = Vec::new();
    // A generic struct that embeds itself with a larger type argument makes a new struct at
    // every depth; the class check refuses it, and the search stops at that many depths.
    let mut depth = 0;
    while !level.is_empty() && depth < MOST_DEPTHS {
        depth += 1;
        let mut hits: Vec<(Vec<u32>, Nominal<'db>, Own<'db>)> = Vec::new();
        let mut next = Vec::new();
        for (path, current) in level {
            if visited.contains(&current) {
                continue;
            }
            visited.push(current.clone());
            if let Some(member) = own(db, package, &current, wanted) {
                hits.push((path.clone(), current.clone(), member));
            }
            for (index, inner) in embedded(db, package, &current) {
                let mut deeper = path.clone();
                deeper.push(index);
                next.push((deeper, inner));
            }
        }
        match hits.len() {
            0 => level = next,
            1 => {
                let Some((path, owner, member)) = hits.pop() else {
                    return Lookup::Missing;
                };
                return Lookup::Found {
                    path,
                    owner,
                    member,
                };
            }
            _ => return Lookup::Ambiguous(hits.into_iter().map(|(path, ..)| path).collect()),
        }
    }
    Lookup::Missing
}

/// The field or method named `wanted` that the struct `nominal` declares itself.
pub(crate) fn own<'db>(
    db: &'db dyn TypeDb,
    package: Package,
    nominal: &Nominal<'db>,
    wanted: &str,
) -> Option<Own<'db>> {
    let item = Item::new(db, package, nominal.file, nominal.name);
    let parameters = class_parameters(db, nominal);
    let Declaration::Struct {
        fields, methods, ..
    } = &db.declaration(item).declaration
    else {
        return None;
    };
    if let Some(field) = fields.iter().find(|field| field.name == wanted) {
        let ty = relations::substitute(db, field.ty, nominal.file, &parameters, &nominal.arguments);
        return Some(Own::Field(ty));
    }
    methods
        .iter()
        .filter(|&&method| receivers::applies(db, method, nominal))
        .find(|&&method| item_name(db, method) == wanted)
        .map(|&method| Own::Method {
            item: method,
            parameters,
            arguments: nominal.arguments.clone(),
        })
}

/// Every method named `wanted` that the struct `nominal` defines itself, in source order, as
/// [`Own::Method`]s. More than one only for an operator method defined once per operand type
/// (record 0081); [`own`] gives the first.
pub(crate) fn own_methods<'db>(
    db: &'db dyn TypeDb,
    package: Package,
    nominal: &Nominal<'db>,
    wanted: &str,
) -> Vec<Own<'db>> {
    let item = Item::new(db, package, nominal.file, nominal.name);
    let Declaration::Struct { methods, .. } = &db.declaration(item).declaration else {
        return Vec::new();
    };
    let parameters = class_parameters(db, nominal);
    methods
        .iter()
        .filter(|&&method| item_name(db, method) == wanted)
        .filter(|&&method| receivers::applies(db, method, nominal))
        .map(|&method| Own::Method {
            item: method,
            parameters: parameters.clone(),
            arguments: nominal.arguments.clone(),
        })
        .collect()
}

/// The fields the struct `nominal` declares itself, in declaration order, each with the
/// struct's type arguments substituted into its type: what a class pattern such as
/// `Dirichlet(value=v)` takes apart (decision 0032). An embedded field is one field here.
pub(crate) fn fields<'db>(
    db: &'db dyn TypeDb,
    package: Package,
    nominal: &Nominal<'db>,
) -> Vec<(String, Type<'db>)> {
    let item = Item::new(db, package, nominal.file, nominal.name);
    let Declaration::Struct { fields, .. } = &db.declaration(item).declaration else {
        return Vec::new();
    };
    let parameters = class_parameters(db, nominal);
    fields
        .iter()
        .filter(|field| !field.kept)
        .map(|field| {
            let ty =
                relations::substitute(db, field.ty, nominal.file, &parameters, &nominal.arguments);
            (field.name.clone(), ty)
        })
        .collect()
}

/// Every name the struct `nominal` declares itself: its fields, then its methods, each name
/// once. A method defined once per signature (decision 0086) is one name, so embedding its
/// struct does not make the name look ambiguous (roadmap 1.9.988, Neon's issue #1238), and a
/// method whose receiver names another instantiation (record 0087) is none, so `Box[f64]` and
/// `Box[str]` embedded side by side do not both provide `only_str` (roadmap 1.9.893).
pub(crate) fn own_names(db: &dyn TypeDb, package: Package, nominal: &Nominal<'_>) -> Vec<String> {
    let item = Item::new(db, package, nominal.file, nominal.name);
    let Declaration::Struct {
        fields, methods, ..
    } = &db.declaration(item).declaration
    else {
        return Vec::new();
    };
    let mut names: Vec<String> = Vec::new();
    let own = fields.iter().filter(|field| !field.kept);
    let declared = own.map(|field| field.name.clone()).chain(
        methods
            .iter()
            .filter(|&&method| receivers::applies(db, method, nominal))
            .map(|&method| item_name(db, method).to_owned()),
    );
    for name in declared {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

/// The embedded fields of the struct `nominal`, each with its position among the fields and
/// the embedded struct's type, the outer struct's type arguments substituted.
pub(crate) fn embedded<'db>(
    db: &'db dyn TypeDb,
    package: Package,
    nominal: &Nominal<'db>,
) -> Vec<(u32, Nominal<'db>)> {
    let item = Item::new(db, package, nominal.file, nominal.name);
    let Declaration::Struct { fields, .. } = &db.declaration(item).declaration else {
        return Vec::new();
    };
    let parameters = class_parameters(db, nominal);
    fields
        .iter()
        .zip(0_u32..)
        .filter(|(field, _)| field.embedded)
        .filter_map(|(field, index)| {
            let ty =
                relations::substitute(db, field.ty, nominal.file, &parameters, &nominal.arguments);
            match ty.kind(db) {
                TypeKind::Struct(inner) => Some((index, inner.clone())),
                _ => None,
            }
        })
        .collect()
}

/// The names of the embedded fields `path` steps through from the struct `nominal`, the path
/// [`lookup`] found a promoted name through: `["inner"]` for `o.items` with
/// `inner: Embed[Inner]`. `None` when a position is not an embedded struct field. The place
/// checks spell a promoted field out this way, so `o.items` and `o.inner.items` are one
/// place (roadmap 1.9.148).
pub(crate) fn embedded_names<'db>(
    db: &'db dyn TypeDb,
    package: Package,
    nominal: &Nominal<'db>,
    path: &[u32],
) -> Option<Vec<&'db str>> {
    let mut current = nominal.clone();
    let mut names = Vec::with_capacity(path.len());
    for &position in path {
        let item = Item::new(db, package, current.file, current.name);
        let Declaration::Struct { fields, .. } = &db.declaration(item).declaration else {
            return None;
        };
        names.push(fields.get(usize::try_from(position).ok()?)?.name.as_str());
        current = embedded(db, package, &current)
            .into_iter()
            .find(|&(index, _)| index == position)?
            .1;
    }
    Some(names)
}

/// The `Name` nodes of the type parameters of the class `nominal` names.
fn class_parameters(db: &dyn TypeDb, nominal: &Nominal<'_>) -> Vec<NodeId> {
    match outline(db, nominal.file)
        .get(nominal.name)
        .map(|entry| &entry.kind)
    {
        Some(Kind::Class(class)) => class.type_parameters.clone(),
        _ => Vec::new(),
    }
}

/// Of the methods `owner` defines with the name of `first`, the one whose signature, with the
/// class's type arguments in place, matches `required`, a trait method's (decision 0086, point
/// 5), with that signature; `first` and `None` when the class defines the name once, or none
/// of its definitions matches, so the caller reports `first`.
pub(crate) fn matching_overload<'db>(
    db: &'db dyn TypeDb,
    package: Package,
    owner: &Nominal<'db>,
    first: Item<'db>,
    required: &Signature<'db>,
) -> (Item<'db>, Option<Signature<'db>>) {
    let name = item_name(db, first);
    let overloads = own_methods(db, package, owner, name);
    if overloads.len() < 2 {
        return (first, None);
    }
    overloads
        .into_iter()
        .find_map(|own| {
            let Own::Method {
                item,
                parameters,
                arguments,
            } = own
            else {
                return None;
            };
            let Declaration::Function(defined) = &db.declaration(item).declaration else {
                return None;
            };
            let defined =
                relations::substitute_signature(db, defined, owner.file, &parameters, &arguments);
            crate::conformance::signature_matches(db, required, (&defined, owner))
                .then_some((item, Some(defined)))
        })
        .unwrap_or((first, None))
}

/// The name of the method or function `item` as written, read from the file that declares it:
/// a struct's methods are in its own file, but the class functions of a struct that names
/// `Fields` are in the file the application wrote for it (decision 0096).
pub(crate) fn item_name<'db>(db: &'db dyn TypeDb, item: Item<'db>) -> &'db str {
    let file = item.file(db);
    db.parse(file)
        .tree()
        .text(item.name(db), file.source(db).text())
}
