//! Every place the package names one thing (roadmap 1.16.7): a variable, a parameter, a
//! definition, a field, a method or an enum member, or a name the language or the standard
//! library provides. [`Session::references`] lists the places, and [`Session::rename`] changes
//! them.
//!
//! A thing is known by the `Name` node that defines it. The resolver says which one a plain
//! name, an import or `module.name` means. The rest hangs on types, so the checker's typed
//! bodies say it: the class of `body` in `body.mass`, and what `f` calls in `f(step=0.1)`.

use super::{Cursor, Target, outline};
use crate::Session;
use database::{Definition, File, ModuleName};
use source::Span;
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{Callee, Declaration, Item, Type, TypeDb, TypeKind};

/// One thing that names mean.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Thing {
    /// What the program or the library defines, by the file and the `Name` node that define it:
    /// the first of them for a function with overloads and for a property with a setter.
    Written(File, NodeId),
    /// A module, or a name the language or a built-in module provides, which no node defines.
    Given(Definition),
}

/// What one name means.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Meaning {
    /// This thing.
    Of(Thing),
    /// Each of these: the method called on a union, which every class in it has.
    OfEach(Vec<Thing>),
    /// An attribute or a keyword that the language provides, such as `shape` of an array.
    Language,
    /// Nothing says: the attribute of a value whose type the checker did not find, or the
    /// keyword of a call outside a function.
    Unclear,
}

/// The places in one file where a thing is named.
#[derive(Debug, Default)]
pub(super) struct Places {
    /// Where the name means the thing, those in `shared` included.
    pub(super) sure: Vec<Span>,
    /// Where it means others too, as a method called on a union does.
    pub(super) shared: Vec<Span>,
    /// Where the same word is an attribute and nothing says of what.
    pub(super) attributes: Vec<Span>,
    /// Where the same word is the keyword of a call or a pattern and nothing says of what.
    pub(super) keywords: Vec<Span>,
}

impl Session {
    /// Every place in the package where what the name at byte `offset` of `file` means is
    /// named, its definition included, in source order within each file. Empty when the cursor
    /// is on no name, or on an attribute the language provides, such as `shape` of an array.
    ///
    /// A parameter is also found where a call names it, a field where a constructor or a `case`
    /// pattern does, and a member where it is reached through an embedded struct. An import
    /// under another name is found at the import and at each use of that name. The method of a
    /// trait and the methods that implement it are separate things, each with its own places.
    ///
    /// Code that does not check yet may name the thing where the checker could not find a type;
    /// such places are left out, and [`Session::rename`] refuses them.
    ///
    /// Cost: a walk over the package's names, and lookups in cached results.
    ///
    /// ```
    /// use driver::Session;
    ///
    /// let mut session = Session::new();
    /// let text = "class Body(Struct):\n    mass: f64\n\n\n\
    ///             def main():\n    print(Body(mass=2.0).mass)\n";
    /// let file = session.add_file("main.byn", text)?;
    /// let field = u32::try_from(text.find("mass").unwrap()).unwrap();
    /// let places: Vec<u32> = session
    ///     .references(file, field)
    ///     .iter()
    ///     .map(|span| span.start())
    ///     .collect();
    /// let written: Vec<u32> = text
    ///     .match_indices("mass")
    ///     .map(|(start, _)| u32::try_from(start).unwrap())
    ///     .collect();
    /// assert_eq!(places, written);
    /// # Ok::<(), source::SourceError>(())
    /// ```
    #[must_use]
    pub fn references(&self, file: File, offset: u32) -> Vec<Span> {
        let cursor = self.cursor(file, offset);
        let things = match cursor.name().map(|name| cursor.meaning(name)) {
            Some(Meaning::Of(thing)) => vec![thing],
            Some(Meaning::OfEach(things)) => things,
            _ => return Vec::new(),
        };
        let places = self.files.iter().flat_map(|&other| {
            things
                .iter()
                .flat_map(move |thing| self.places(other, thing).sure)
        });
        super::rename::sorted(places.collect())
    }

    /// The names in `file` that mean `thing`, and those that may.
    pub(super) fn places(&self, file: File, thing: &Thing) -> Places {
        let database = &self.database;
        let here = Cursor::new(database, self.package, file, 0);
        let defined = match thing {
            Thing::Written(defined, name) => {
                let tree = here.db.parse(*defined).tree();
                Some(tree.text(*name, defined.source(here.db).text()))
            }
            Thing::Given(_) => None,
        };
        let mut places = Places::default();
        for name in names(here.tree, here.tree.root()) {
            let meaning = if defined == Some(here.tree.text(name, here.text)) {
                let start = here.tree.node(name).start();
                Cursor::new(database, self.package, file, start).meaning(name)
            } else if let Some(definition) = here.resolution.definition(name) {
                // Another name for it, from `import name as other`.
                here.resolved_thing(definition)
            } else if defined.is_none() {
                here.meaning(name)
            } else {
                continue;
            };
            match meaning {
                Meaning::Of(meant) if meant == *thing => places.sure.push(here.tree.span(name)),
                Meaning::Unclear if here.tree.node(name).role() == Role::Attribute => {
                    places.attributes.push(here.tree.span(name));
                }
                Meaning::Unclear => places.keywords.push(here.tree.span(name)),
                Meaning::OfEach(things) if things.contains(thing) => {
                    places.sure.push(here.tree.span(name));
                    places.shared.push(here.tree.span(name));
                }
                Meaning::Of(_) | Meaning::OfEach(_) | Meaning::Language => {}
            }
        }
        places
    }
}

impl<'db> Cursor<'db> {
    /// What the `Name` node `name`, at the cursor, means.
    pub(super) fn meaning(&self, name: NodeId) -> Meaning {
        match self.definition_name(name) {
            Some(Target::Item(item)) => return written(self.db, item),
            Some(Target::Member { class, name }) => return member(self.db, class, &name),
            _ => {}
        }
        if let Some(definition) = self.resolution.definition(name) {
            return self.resolved_thing(definition);
        }
        let Some(parent) = self.parent(name) else {
            return Meaning::Unclear;
        };
        let text = self.tree.text(name, self.text);
        match self.tree.kind(parent) {
            SyntaxKind::Attribute => self.attribute_meaning(parent, text),
            SyntaxKind::Keyword => self.keyword_meaning(parent, text),
            SyntaxKind::PatternKeyword => self
                .parent(parent)
                .and_then(|pattern| self.tree.child(pattern, Role::Class))
                .and_then(|class| self.class_of(class))
                .map_or(Meaning::Unclear, |class| member(self.db, class, text)),
            // `name` in `from module import name as other`, which the resolver has by `other`.
            SyntaxKind::Alias => self
                .tree
                .child(parent, Role::Alias)
                .and_then(|other| self.resolution.definition(other))
                .map_or(Meaning::Unclear, |definition| {
                    self.resolved_thing(definition)
                }),
            // `physics.units` in `from physics.units import C`.
            SyntaxKind::ImportFrom => ModuleName::from_dotted(text)
                .filter(|module| {
                    database::modules(self.db, self.package)
                        .get(module)
                        .is_some()
                })
                .map_or(Meaning::Language, |module| {
                    Meaning::Of(Thing::Given(Definition::Module(module)))
                }),
            // A name that refers to nothing else is where a variable is bound first.
            _ => Meaning::Of(Thing::Written(self.file, name)),
        }
    }

    /// Where what the name under the cursor means is defined, for a keyword in a call and for a
    /// member of an embedded struct, which only [`Self::meaning`] follows. `None` for what the
    /// library defines, which has no source to show.
    pub(super) fn defined_elsewhere(&self) -> Option<Span> {
        match self.meaning(self.name()?) {
            Meaning::Of(Thing::Written(file, name)) => Some(self.db.parse(file).tree().span(name)),
            _ => None,
        }
    }

    /// What a name that the resolver found `definition` for means.
    fn resolved_thing(&self, definition: &Definition) -> Meaning {
        match definition {
            Definition::Local(binding) => Meaning::Of(Thing::Written(self.file, *binding)),
            Definition::Item(file, name) => {
                written(self.db, Item::new(self.db, self.package, *file, *name))
            }
            given => Meaning::Of(Thing::Given(given.clone())),
        }
    }

    /// What `text` means in the `Attribute` node `attribute`, `value.text`.
    fn attribute_meaning(&self, attribute: NodeId, text: &str) -> Meaning {
        let body = self.function.map(|(_, function)| self.db.body(function));
        let value = self.tree.child(attribute, Role::Value);
        let ty = value.and_then(|value| self.expression(value));
        if let Some(TypeKind::Union(members)) = ty.map(|ty| ty.kind(self.db)) {
            return self.reached_in_each(members, text);
        }
        // The checker says which method a call calls, that of a type parameter's trait included.
        if let Some(body) = body
            && let Some(call) = self.parent(attribute)
            && self.tree.child(call, Role::Function) == Some(attribute)
            && let Some(called) = body.call(call)
            && let Callee::Function(item) | Callee::Method(item) = called.callee
        {
            return written(self.db, item);
        }
        if let Some(class) = value.and_then(|value| self.class_of(value)) {
            return self.reached(class, text);
        }
        match ty.map(|ty| ty.kind(self.db)) {
            None
            | Some(TypeKind::Union(_) | TypeKind::Optional(_) | TypeKind::Parameter { .. }) => {
                Meaning::Unclear
            }
            Some(_) => Meaning::Language,
        }
    }

    /// What the attribute `text` of a value of the class `class` means: a member of the class
    /// itself, or else of the nearest struct it embeds (decision 0031).
    fn reached(&self, class: Item<'db>, text: &str) -> Meaning {
        let mut classes = vec![class];
        let mut next = 0;
        while let Some(&class) = classes.get(next) {
            next += 1;
            let found = member(self.db, class, text);
            if found != Meaning::Unclear {
                return found;
            }
            if let Declaration::Struct { fields, .. } = &self.db.declaration(class).declaration {
                for field in fields.iter().filter(|field| field.embedded) {
                    if let TypeKind::Struct(inner) = field.ty.kind(self.db) {
                        classes.push(Item::new(self.db, self.package, inner.file, inner.name));
                    }
                }
            }
        }
        // `copy`, which every struct has, or the `value` of an enum's member.
        Meaning::Language
    }

    /// What `.text` means of a value that may be of any of the classes among `members`: the
    /// method of each.
    fn reached_in_each(&self, members: &[Type<'db>], text: &str) -> Meaning {
        let methods = members.iter().filter_map(|member| {
            let TypeKind::Struct(class) = member.kind(self.db) else {
                return None;
            };
            let class = Item::new(self.db, self.package, class.file, class.name);
            match self.reached(class, text) {
                Meaning::Of(thing) => Some(thing),
                _ => None,
            }
        });
        Meaning::OfEach(methods.collect())
    }

    /// What `text` means in the `Keyword` node `keyword`, `text=value`: a parameter of the
    /// function called, or a field of the class made.
    fn keyword_meaning(&self, keyword: NodeId, text: &str) -> Meaning {
        let call = self
            .parent(keyword)
            .and_then(|arguments| self.parent(arguments));
        let Some(call) = call.filter(|&call| self.tree.kind(call) == SyntaxKind::Call) else {
            return Meaning::Language;
        };
        let called = self
            .function
            .and_then(|(_, function)| self.db.body(function).call(call));
        match called.map(|called| &called.callee) {
            None => Meaning::Unclear,
            Some(Callee::Function(item) | Callee::Method(item)) => {
                let function = self.tree.child(call, Role::Function);
                let method = function.and_then(|one| self.tree.child(one, Role::Attribute));
                let Some(Meaning::OfEach(methods)) = method.map(|name| self.meaning(name)) else {
                    return parameter(self.db, *item, text);
                };
                let parameters = methods.iter().filter_map(|method| {
                    let Thing::Written(file, name) = method else {
                        return None;
                    };
                    let method = Item::new(self.db, self.package, *file, *name);
                    match parameter(self.db, method, text) {
                        Meaning::Of(thing) => Some(thing),
                        _ => None,
                    }
                });
                Meaning::OfEach(parameters.collect())
            }
            Some(Callee::Constructor(class)) => member(self.db, *class, text),
            Some(_) => Meaning::Language,
        }
    }
}

/// Every `Name` node under `node` in `tree`, in no particular order.
pub(super) fn names(tree: &SyntaxTree, node: NodeId) -> impl Iterator<Item = NodeId> {
    let mut pending = vec![node];
    std::iter::from_fn(move || {
        while let Some(current) = pending.pop() {
            pending.extend(tree.children(current));
            if tree.kind(current) == SyntaxKind::Name {
                return Some(current);
            }
        }
        None
    })
}

/// The definition `item`, by the first definition of that name in the same body.
fn written(db: &dyn TypeDb, item: Item<'_>) -> Meaning {
    let (file, name) = (item.file(db), item.name(db));
    let (tree, text) = (db.parse(file).tree(), file.source(db).text());
    let first = scope(tree, name).and_then(|body| {
        outline::definitions(tree, text, body)
            .into_iter()
            .find(|defined| defined.text == tree.text(name, text))
    });
    Meaning::Of(Thing::Written(
        file,
        first.map_or(name, |defined| defined.name),
    ))
}

/// The body that defines `name`: a class's definition statement, or the root for a module's.
pub(super) fn scope(tree: &SyntaxTree, name: NodeId) -> Option<NodeId> {
    let statement = outline::statement_of(tree, name)?;
    let root = tree.root();
    Some(
        tree.children_with(root, Role::Body)
            .take_while(|&outer| outer != statement)
            .find(|&outer| {
                tree.children_with(outer, Role::Body)
                    .any(|inner| inner == statement)
            })
            .unwrap_or(root),
    )
}

/// The member `text` that the class `class` itself defines; unclear when it defines none.
fn member(db: &dyn TypeDb, class: Item<'_>, text: &str) -> Meaning {
    let file = class.file(db);
    let tree = db.parse(file).tree();
    let members = outline::statement_of(tree, class.name(db))
        .map(|class| outline::definitions(tree, file.source(db).text(), class));
    members
        .into_iter()
        .flatten()
        .find(|defined| defined.text == text)
        .map_or(Meaning::Unclear, |defined| {
            Meaning::Of(Thing::Written(file, defined.name))
        })
}

/// The parameter `text` of the function or method `item`; unclear when it has none.
fn parameter(db: &dyn TypeDb, item: Item<'_>, text: &str) -> Meaning {
    let file = item.file(db);
    let tree = db.parse(file).tree();
    outline::statement_of(tree, item.name(db))
        .and_then(|function| tree.child(function, Role::Parameters))
        .and_then(|parameters| {
            tree.children(parameters)
                .filter_map(|one| tree.child(one, Role::Name))
                .find(|&name| tree.text(name, file.source(db).text()) == text)
        })
        .map_or(Meaning::Unclear, |name| {
            Meaning::Of(Thing::Written(file, name))
        })
}
