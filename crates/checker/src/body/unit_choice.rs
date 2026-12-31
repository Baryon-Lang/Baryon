//! The note for a quantity that several overloads would convert, each to a unit of its own.
//!
//! `Angle` has a definition for degrees, one for hours, one for radians and two for the parts of a
//! degree. A quantity in one of those units runs its own. One in another unit of angle, such as
//! `30.0 * u.mrad`, converts to each of them equally well, so the program says which it means
//! (roadmap 4.2.19.47):
//!
//! ```text
//! error: this call of `Angle` fits more than one overload
//!   = note: `angle` takes `deg`, `hourangle`, `rad`, `arcmin` or `arcsec`: convert it to one of
//!           them, `(30.0 * u.mrad).to(u.deg)`
//! ```

use super::Body;
use super::calls::Arguments;
use super::overloads::Given;
use syntax::{NodeId, SyntaxKind};
use types::Parameter;

impl<'db> Body<'db> {
    /// The note for a call that the overloads with the parameters `tied`, each without its
    /// receiver, fit equally well, when an argument is a quantity that they take in different
    /// units. `given` are the types of the call's `arguments`. `None` when no argument is.
    pub(super) fn unit_choice_note(
        &self,
        tied: &[&[Parameter<'db>]],
        given: &[(Option<String>, Given<'db>)],
        arguments: &Arguments,
    ) -> Option<String> {
        let nodes = arguments
            .positional
            .iter()
            .copied()
            .chain(arguments.keywords.iter().map(|&(_, value)| value));
        given
            .iter()
            .zip(nodes)
            .enumerate()
            .find_map(|(position, ((keyword, argument), node))| {
                self.quantity_parts(argument.ty)?;
                let mut units: Vec<String> = Vec::new();
                let mut name = "";
                for parameters in tied {
                    let parameter = match keyword {
                        Some(keyword) => parameters.iter().find(|one| one.name == *keyword)?,
                        None => parameters.get(position)?,
                    };
                    let unit = self.quantity_parts(parameter.ty)?.1.to_string();
                    name = &parameter.name;
                    if !units.contains(&unit) {
                        units.push(unit);
                    }
                }
                self.unit_choice(name, &units, node)
            })
    }

    /// The note for the argument `node`, given for the parameter `name`, which overloads take in
    /// `units`; `None` when there is only one, or one that is no single name.
    fn unit_choice(&self, name: &str, units: &[String], node: NodeId) -> Option<String> {
        let [first, .., last] = units else {
            return None;
        };
        let is_name = |unit: &String| unit.chars().all(char::is_alphabetic);
        if !units.iter().all(is_name) {
            return None;
        }
        let shown: Vec<String> = units.iter().map(|unit| format!("`{unit}`")).collect();
        let others = shown[..shown.len() - 1].join(", ");
        let value = match self.tree.kind(node) {
            SyntaxKind::BinaryOperation => format!("({})", self.quoted(node)),
            _ => self.quoted(node),
        };
        Some(format!(
            "`{name}` takes {others} or `{last}`: convert it to one of them, \
             `{value}.to(u.{first})`"
        ))
    }
}
