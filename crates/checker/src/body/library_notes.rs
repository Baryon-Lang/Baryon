//! What a standard library module has in place of a name of the Python library it follows:
//! Pillow's for `images` ([`crate::pillow_names`]), matplotlib's for `byplot`
//! ([`crate::matplotlib_names`]) and `AstroPy`'s for `astrobaryon`
//! ([`crate::astropy_names`]).

use super::Body;
use super::calls::Arguments;
use crate::{astropy_names, matplotlib_names, pillow_names};
use database::{File, library_module};
use types::{Callee, Nominal, Parameter, Type, TypeKind};

/// Whether the library file `module` is part of `byplot`.
fn is_byplot(module: &str) -> bool {
    matches!(
        module,
        "byplot" | "figure" | "annotation" | "astrobaryon_axes_wcsaxes"
    ) || module.starts_with("axes_")
}

impl<'db> Body<'db> {
    /// The library module or internal file `file` is; `None` for a file of the program.
    fn module_of(&self, file: File) -> Option<&'db str> {
        library_module(file.source(self.db).name())
    }

    /// Whether `file` is part of `byplot`.
    pub(super) fn is_plotting(&self, file: File) -> bool {
        self.module_of(file).is_some_and(is_byplot)
    }

    /// What to write for `wanted`, a parameter that `callee` of `file` has in Python and not in
    /// Baryon. `has` says whether it has a parameter of a name.
    pub(super) fn library_parameter_note(
        &self,
        file: File,
        callee: &str,
        wanted: &str,
        has: impl Fn(&str) -> bool,
    ) -> Option<String> {
        let module = self.module_of(file)?;
        let callee = callee.rsplit('.').next().unwrap_or(callee);
        if module == "images" {
            return pillow_names::parameter_note(callee, wanted).map(str::to_owned);
        }
        if is_byplot(module) {
            return matplotlib_names::parameter_note(callee, wanted, has);
        }
        module
            .starts_with("astrobaryon")
            .then(|| astropy_names::parameter_note(callee, wanted))
            .flatten()
            .map(str::to_owned)
    }

    /// [`library_parameter_note`](Self::library_parameter_note) for a call of `target`, whose
    /// parameters are `parameters`.
    pub(super) fn unknown_parameter_note(
        &self,
        target: &Callee<'db>,
        callee: &str,
        wanted: &str,
        parameters: &[Parameter<'db>],
    ) -> Option<String> {
        let file = match target {
            Callee::Constructor(item) => item.file(self.db),
            _ => self.callee_file(target)?,
        };
        self.library_parameter_note(file, callee, wanted, |name| {
            parameters.iter().any(|parameter| parameter.name == name)
        })
    }

    /// What the library has in place of `wanted`, a member that the class `class` of `file` has
    /// in Python.
    pub(super) fn library_member_note(
        &self,
        file: File,
        class: &str,
        wanted: &str,
    ) -> Option<&'static str> {
        match self.module_of(file)? {
            "images" => pillow_names::member_note(class, wanted),
            module if is_byplot(module) => matplotlib_names::member_note(class, wanted),
            _ => None,
        }
    }

    /// [`library_member_note`](Self::library_member_note) for a value of the type `nominal`.
    pub(super) fn library_value_note(
        &self,
        nominal: &Nominal<'db>,
        wanted: &str,
    ) -> Option<&'static str> {
        let text = nominal.file.source(self.db).text();
        let class = self.db.parse(nominal.file).tree().text(nominal.name, text);
        self.library_member_note(nominal.file, class, wanted)
    }

    /// Reports each keyword of `arguments` that Python's `callee` has and none of the overloads
    /// in `file`, whose parameters are `overloads`, takes, with what to write instead. The list
    /// of overloads would not say. `None` when there is no such keyword.
    pub(super) fn refused_library_parameters(
        &mut self,
        file: File,
        callee: &str,
        overloads: &[&[Parameter<'db>]],
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let has = |name: &str| {
            let mut parameters = overloads.iter().copied().flatten();
            parameters.any(|parameter| parameter.name == name)
        };
        let mut refused = None;
        for &(name, _) in &arguments.keywords {
            let written = self.tree.text(name, self.text);
            if has(written) {
                continue;
            }
            if let Some(note) = self.library_parameter_note(file, callee, written, has) {
                let message = format!("`{callee}` has no parameter `{written}`");
                refused =
                    Some(
                        self.lowerer
                            .error(name, &message, "unknown parameter", Some(&note)),
                    );
            }
        }
        refused
    }

    /// The note for `None` given to `byplot`'s `colorbar`, the method of `file` with the
    /// parameter `parameter`: matplotlib's `imshow` gives the picture its colour bar needs, and
    /// `byplot`'s gives nothing.
    pub(super) fn colorbar_note(
        &self,
        file: Option<File>,
        parameter: &Parameter<'db>,
        found: Type<'db>,
    ) -> Option<&'static str> {
        let drawing = file.is_some_and(|file| self.is_plotting(file));
        (drawing && parameter.name == "label" && matches!(found.kind(self.db), TypeKind::None))
            .then_some(
                "`ax.colorbar(label=\"counts\")` shows the last image drawn on the axes, so it \
                 needs no picture",
            )
    }

    /// The note for a set of axes taken out of its figure, `ax = fig.axes[0]`, written `value`: a
    /// copy would be drawn on and never saved. `None` for a value of any other type.
    pub(super) fn axes_note(&self, ty: Type<'db>, value: &str) -> Option<String> {
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            return None;
        };
        (self.module_of(nominal.file) == Some("byplot"))
            .then(|| format!("the figure keeps its axes: draw on them there, `{value}.plot(x, y)`"))
    }
}
