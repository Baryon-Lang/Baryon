//! Rename: every place a variable, a definition, a parameter or a member is named, so the
//! editor can change them all at once (roadmap 2.4.2 and 1.16.7).
//!
//! The places are those of [`Session::references`], so a rename never touches a different thing
//! that happens to have the same name. A rename that would miss a place, or change what another
//! name means, is refused with the reason rather than half done.

use super::references::{Meaning, Thing, names, scope};
use super::{Cursor, is_public, outline};
use crate::Session;
use database::{BUILTINS, Definition, File, ModuleName};
use source::{SourceFile, Span};
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{Declaration, Item, Type, TypeDb, TypeKind};

impl Session {
    /// Every span to replace with `new_name` to rename what the name at byte `offset` of `file`
    /// refers to: its definition and each use, across the package's files, in source order
    /// within each file.
    ///
    /// A local variable is renamed within its function; a parameter there and where a call names
    /// it; a function, class, constant or type alias at the top of a module everywhere it is
    /// named, imports included; and a field, a method or an enum member wherever a value of its
    /// class is used.
    ///
    /// ```
    /// use driver::Session;
    ///
    /// let mut session = Session::new();
    /// let text = "def main():\n    total = 1.0\n    total = total * 2.0\n    print(total)\n";
    /// let file = session.add_file("main.byn", text)?;
    /// let at = u32::try_from(text.rfind("total").unwrap()).unwrap();
    /// let spans = session.rename(file, at, "product")?;
    /// assert_eq!(spans.len(), 4);
    /// let named = |span: &source::Span| &text[span.start() as usize..span.end() as usize];
    /// assert!(spans.iter().all(|span| named(span) == "total"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A message for the editor to show:
    ///
    /// - when the new name is not a Python name, is a keyword, or is `_`, which holds nothing, or the cursor is not on a name;
    /// - when the name is a module's, or one the language or the standard library provides, or is
    ///   fixed by what reads it: `self`, a method such as `__len__`, and a method or its
    ///   parameter that a trait asks for or that is called on a union;
    /// - when a place may mean the same thing and the checker cannot tell, such as the attribute
    ///   of a value of unknown type; or when a string is the name of a member, as a key may be;
    /// - when the name is a field of a class that gives a data frame its columns, which the
    ///   program names by text too;
    /// - when `new_name` is taken where the rename reaches, which would join two things into one
    ///   or hide one behind the other: a builtin such as `print`, any name the function of a
    ///   variable or parameter uses, any name in a module that a top-level definition is
    ///   defined or named in, and any name that a field's or method's class uses from its
    ///   module, and any member of it or of a class it embeds or is embedded in;
    /// - when `new_name` starts with `_`, which would hide the definition from a module that
    ///   uses it.
    pub fn rename(&self, file: File, offset: u32, new_name: &str) -> Result<Vec<Span>, String> {
        if new_name == "_" || new_name.contains('.') || ModuleName::from_dotted(new_name).is_none()
        {
            return Err(format!(
                "`{new_name}` is not a name a variable or definition can have"
            ));
        }
        if BUILTINS.contains(&new_name) {
            return Err(format!(
                "`{new_name}` is already a name the language provides"
            ));
        }
        let cursor = self.cursor(file, offset);
        let (defined_in, name) = self.renamed(&cursor)?;
        let (tree, text) = (
            cursor.db.parse(defined_in).tree(),
            defined_in.source(cursor.db).text(),
        );
        let old_name = tree.text(name, text);
        let reach = Reach::of(tree, name);
        if let Reach::Member { class } = reach {
            self.member_is_free(defined_in, class, old_name, new_name)?;
            self.is_of_one_class(defined_in, name)?;
        }
        if let Reach::Parameter { function } = reach {
            if old_name == "self" {
                return Err("`self` is the name every method gives its own value".to_owned());
            }
            self.parameter_is_free(defined_in, function)?;
            let method = tree.child(function, Role::Name);
            self.is_of_one_class(defined_in, method.unwrap_or(function))?;
        }
        if let Reach::Parameter { function } | Reach::Variable { function } = reach
            && names(tree, function).any(|name| tree.text(name, text) == new_name)
        {
            return Err(format!("`{new_name}` is already a name in this function"));
        }

        let mut spans = Vec::new();
        for &other in &self.files {
            if other != defined_in && matches!(reach, Reach::Variable { .. }) {
                continue;
            }
            let places = self.places(other, &Thing::Written(defined_in, name));
            let (tree, source) = (cursor.db.parse(other).tree(), other.source(cursor.db));
            // Only a member is an attribute, and only a member or a parameter a keyword.
            let unclear = match reach {
                Reach::Member { .. } => places.attributes.first().or(places.keywords.first()),
                Reach::Parameter { .. } => places.keywords.first(),
                Reach::TopLevel | Reach::Variable { .. } => None,
            };
            if let Some(span) = unclear {
                return Err(format!(
                    "`{old_name}` on line {} of `{}` may mean this or something else, so \
                     renaming could miss it",
                    source.position(span.start()).line,
                    source.name()
                ));
            }
            if let Reach::Member { .. } = reach
                && let Some(line) = written_as_text(tree, source, old_name)
            {
                return Err(format!(
                    "the text \"{old_name}\" on line {line} of `{}` may name this, and \
                     renaming would leave it",
                    source.name()
                ));
            }
            let shared = matches!(reach, Reach::TopLevel | Reach::Member { .. });
            if shared
                && !places.sure.is_empty()
                && other != defined_in
                && is_public(old_name)
                && !is_public(new_name)
            {
                return Err(format!(
                    "`{new_name}` would be private to `{}`, and `{}` uses it",
                    defined_in.source(cursor.db).name(),
                    source.name()
                ));
            }
            if reach == Reach::TopLevel
                && (other == defined_in || !places.sure.is_empty())
                && names(tree, tree.root()).any(|name| tree.text(name, source.text()) == new_name)
            {
                return Err(format!(
                    "`{new_name}` is already a name in `{}`",
                    source.name()
                ));
            }
            // A name given by `import name as other` stays.
            spans.extend(places.sure.into_iter().filter(|span| {
                &source.text()[span.start() as usize..span.end() as usize] == old_name
            }));
        }
        Ok(sorted(spans))
    }

    /// The file and the `Name` node that define what the name at `cursor` refers to.
    ///
    /// # Errors
    ///
    /// The message for the editor, when it is not one thing that the package defines.
    fn renamed(&self, cursor: &Cursor<'_>) -> Result<(File, NodeId), String> {
        let name = cursor
            .name()
            .ok_or_else(|| "there is no name here to rename".to_owned())?;
        let written = cursor.tree.text(name, cursor.text);
        match cursor.meaning(name) {
            Meaning::Unclear => Err(format!(
                "nothing says what `{written}` is here; rename it where it is defined"
            )),
            Meaning::OfEach(_) => Err(called_on_a_union(written)),
            Meaning::Of(Thing::Given(Definition::Module(_))) => {
                Err("renaming a module is not supported yet".to_owned())
            }
            Meaning::Of(Thing::Written(file, defined)) if !self.library.contains(&file) => {
                let text = file.source(cursor.db).text();
                let defined_as = cursor.db.parse(file).tree().text(defined, text);
                if defined_as != written {
                    return Err(format!(
                        "`{written}` is this file's own name for `{defined_as}`: change it at \
                         the import"
                    ));
                }
                Ok((file, defined))
            }
            _ => Err("this name is part of the language or its standard library".to_owned()),
        }
    }

    /// Checks that the member `old_name` of the class `class`, a definition statement of `file`,
    /// can be called `new_name`.
    ///
    /// # Errors
    ///
    /// The message for the editor, when it cannot.
    fn member_is_free(
        &self,
        file: File,
        class: NodeId,
        old_name: &str,
        new_name: &str,
    ) -> Result<(), String> {
        for name in [old_name, new_name] {
            if name.starts_with("__") && name.ends_with("__") {
                return Err(format!("`{name}` is a name the language calls by itself"));
            }
        }
        let db: &dyn TypeDb = &self.database;
        if self.names_columns(file, class) {
            return Err(format!(
                "`{old_name}` is a column of a data frame, and renaming a column is not supported \
                 yet"
            ));
        }
        let (tree, text) = (db.parse(file).tree(), file.source(db).text());
        let resolution = db.resolve(self.package, file);
        // In the class's body the member would hide a name of the module, such as a type's.
        if names(tree, class).any(|name| {
            tree.text(name, text) == new_name
                && resolution
                    .definition(name)
                    .is_some_and(|meant| !matches!(meant, Definition::Local(_)))
        }) {
            return Err(format!(
                "`{new_name}` already means something else in this class"
            ));
        }
        for (file, class) in self.joined_classes(file, class) {
            self.is_asked_for(file, class, old_name)?;
            let (tree, text) = (db.parse(file).tree(), file.source(db).text());
            if outline::definitions(tree, text, class)
                .iter()
                .any(|member| member.text == new_name)
            {
                let class = tree
                    .child(class, Role::Name)
                    .map_or("", |name| tree.text(name, text));
                return Err(format!("`{new_name}` is already a member of `{class}`"));
            }
        }
        Ok(())
    }

    /// Checks that a parameter of the function whose definition statement is `function` can be
    /// renamed: not that of a method that a trait asks for.
    ///
    /// # Errors
    ///
    /// The message for the editor, when it cannot.
    fn parameter_is_free(&self, file: File, function: NodeId) -> Result<(), String> {
        let db: &dyn TypeDb = &self.database;
        let (tree, text) = (db.parse(file).tree(), file.source(db).text());
        let Some(method) = tree.child(function, Role::Name) else {
            return Ok(());
        };
        match scope(tree, method) {
            Some(class) if class != tree.root() => {
                self.is_asked_for(file, class, tree.text(method, text))
            }
            _ => Ok(()),
        }
    }

    /// Checks that the function or member that the `Name` node `name` of `file` defines is not
    /// called on a union, whose classes must all give the method the same name and parameters.
    ///
    /// # Errors
    ///
    /// The message for the editor, when it is.
    fn is_of_one_class(&self, file: File, name: NodeId) -> Result<(), String> {
        let db: &dyn TypeDb = &self.database;
        let thing = Thing::Written(file, name);
        if self
            .files
            .iter()
            .all(|&other| self.places(other, &thing).shared.is_empty())
        {
            return Ok(());
        }
        let text = file.source(db).text();
        Err(called_on_a_union(db.parse(file).tree().text(name, text)))
    }

    /// Checks that no trait asks for the member `name` of the class whose definition statement
    /// in `file` is `class`: the class is no trait and names none that declares it.
    ///
    /// # Errors
    ///
    /// The message for the editor, when one does.
    fn is_asked_for(&self, file: File, class: NodeId, name: &str) -> Result<(), String> {
        let db: &dyn TypeDb = &self.database;
        let Some(class) = db.parse(file).tree().child(class, Role::Name) else {
            return Ok(());
        };
        let mut pending = vec![Item::new(db, self.package, file, class)];
        while let Some(item) = pending.pop() {
            match &db.declaration(item).declaration {
                Declaration::Struct { traits, .. } => pending.extend(traits),
                Declaration::Trait { requires, methods } => {
                    pending.extend(requires);
                    let declares = methods.iter().any(|method| {
                        let file = method.file(db);
                        let text = file.source(db).text();
                        db.parse(file).tree().text(method.name(db), text) == name
                    });
                    if declares {
                        return Err(format!(
                            "a trait asks for `{name}`, and renaming it there and in every \
                             class that has it is not supported yet"
                        ));
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Whether the fields of the class whose definition statement in `file` is `class` are the
    /// columns of a data frame anywhere in the package (decision 0045).
    fn names_columns(&self, file: File, class: NodeId) -> bool {
        let db: &dyn TypeDb = &self.database;
        let name = db.parse(file).tree().child(class, Role::Name);
        let is_row = |ty: &Type<'_>| {
            matches!(ty.kind(db), TypeKind::DataFrame { row: Some(row), .. }
                if matches!(row.kind(db), TypeKind::Struct(row)
                    if row.file == file && Some(row.name) == name))
        };
        self.files.iter().any(|&file| {
            let (tree, text) = (db.parse(file).tree(), file.source(db).text());
            let classes = outline::definitions(tree, text, tree.root())
                .into_iter()
                .filter(|defined| defined.kind == outline::Kind::Class)
                .filter_map(|defined| outline::statement_of(tree, defined.name));
            std::iter::once(tree.root())
                .chain(classes)
                .flat_map(|scope| outline::definitions(tree, text, scope))
                .filter(|defined| defined.kind == outline::Kind::Function)
                .any(|defined| {
                    let body = db.body(Item::new(db, self.package, file, defined.name));
                    body.expressions
                        .values()
                        .chain(body.locals.values())
                        .any(is_row)
                })
        })
    }

    /// The classes whose members share names with those of `class`, by file and definition
    /// statement, `class` included: those it embeds and those that embed it, near or far.
    fn joined_classes(&self, file: File, class: NodeId) -> Vec<(File, NodeId)> {
        let db: &dyn TypeDb = &self.database;
        let statement = |file: File, name| {
            outline::statement_of(db.parse(file).tree(), name).map(|statement| (file, statement))
        };
        let mut pairs = Vec::new();
        for &file in &self.files {
            let (tree, text) = (db.parse(file).tree(), file.source(db).text());
            for defined in outline::definitions(tree, text, tree.root()) {
                let item = Item::new(db, self.package, file, defined.name);
                if defined.kind != outline::Kind::Class {
                    continue;
                }
                let Declaration::Struct { fields, .. } = &db.declaration(item).declaration else {
                    continue;
                };
                for field in fields.iter().filter(|field| field.embedded) {
                    if let TypeKind::Struct(inner) = field.ty.kind(db) {
                        pairs.extend(
                            statement(file, defined.name).zip(statement(inner.file, inner.name)),
                        );
                    }
                }
            }
        }
        let mut joined = vec![(file, class)];
        let mut next = 0;
        while let Some(&one) = joined.get(next) {
            next += 1;
            for &(outer, inner) in &pairs {
                for (from, to) in [(outer, inner), (inner, outer)] {
                    if from == one && !joined.contains(&to) {
                        joined.push(to);
                    }
                }
            }
        }
        joined
    }
}

/// The refusal for a method, `name`, that a union's classes share.
fn called_on_a_union(name: &str) -> String {
    format!(
        "`{name}` is called on a union, whose classes must all have it with the same parameters; \
         renaming it in every one is not supported yet"
    )
}

/// The line of the first string literal in `tree` that holds `name` and nothing else, if any.
fn written_as_text(tree: &SyntaxTree, source: &SourceFile, name: &str) -> Option<u32> {
    let literal = tree.nodes().iter().find(|node| {
        node.kind() == SyntaxKind::StringLiteral
            && source.text()[node.start() as usize..node.end() as usize]
                .trim_start_matches(|letter: char| letter.is_alphabetic())
                .trim_matches(['"', '\''])
                == name
    })?;
    Some(source.position(literal.start()).line)
}

/// What kind of thing is renamed, and with it where its name can clash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reach {
    /// A definition at the top of a module.
    TopLevel,
    /// A field, a method or an enum member of the class whose definition statement is `class`.
    Member {
        /// The class's statement.
        class: NodeId,
    },
    /// A parameter of `function`, or of a lambda in it.
    Parameter {
        /// The function's statement.
        function: NodeId,
    },
    /// A variable of `function`, or of the module's own statements with its root.
    Variable {
        /// The function's statement.
        function: NodeId,
    },
}

impl Reach {
    /// The reach of what the `Name` node `name` of `tree` defines.
    fn of(tree: &SyntaxTree, name: NodeId) -> Self {
        if let Some(body) = scope(tree, name) {
            return if body == tree.root() {
                Self::TopLevel
            } else {
                Self::Member { class: body }
            };
        }
        // The nodes around the name, the outermost first.
        let mut around = vec![tree.root()];
        while let Some(inner) = around.last().and_then(|&node| {
            tree.children(node)
                .take_while(|child| child.index() <= name.index())
                .last()
        }) {
            if inner == name {
                break;
            }
            around.push(inner);
        }
        let parameter = around.last().is_some_and(|&parent| {
            matches!(
                tree.kind(parent),
                SyntaxKind::Parameter | SyntaxKind::StarParameter | SyntaxKind::DoubleStarParameter
            )
        });
        let function = around
            .into_iter()
            .rfind(|&node| tree.kind(node) == SyntaxKind::FunctionDefinition)
            .unwrap_or(tree.root());
        if parameter {
            Self::Parameter { function }
        } else {
            Self::Variable { function }
        }
    }
}

/// `spans` in file and source order, each once.
pub(super) fn sorted(mut spans: Vec<Span>) -> Vec<Span> {
    spans.sort_by_key(|span| (span.file().index(), span.start()));
    spans.dedup();
    spans
}
