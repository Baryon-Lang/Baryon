//! Units a generic definition leaves open (decision 0124): the `U` of
//! `class Position[V, U: Unit]`, which stands for one unit wherever the class is used.
//!
//! Inside the definition nothing is known of `U`, not even its kind, so it is a part of a
//! [`Unit`] beside the named units: `Quantity[f64, U] * (2.0 * u.s)` has the unit `U s`. The
//! arithmetic of units applies to it as to a name, `U / U` cancels, and only the same parameter
//! converts to itself. Where the definition is used, [`Unit::with_open`] puts the unit it is
//! given in its place, and [`Unit::solve`] finds that unit from a value's.

use super::{Exponent, Unit};
use database::File;
use syntax::NodeId;

/// A unit parameter of a generic class or function, `U: Unit`, by its `Name` node.
///
/// Two are the same when they are declared at the same place, so the `U` of one class is never
/// taken for the `U` of another.
///
/// ```
/// use database::File;
/// use source::{FileId, SourceFile};
/// use syntax::{Role, SyntaxKind, TreeBuilder};
/// use types::{OpenUnit, Unit};
///
/// # #[salsa::db]
/// # #[derive(Clone, Default)]
/// # struct Database { storage: salsa::Storage<Self> }
/// # #[salsa::db]
/// # impl salsa::Database for Database {}
/// # let database = Database::default();
/// // A file that holds one name, `U`, as the parser would read it.
/// let id = FileId::from_index(0);
/// let file = File::new(&database, id, SourceFile::new("a.byn", "U")?);
/// let mut builder = TreeBuilder::new(id);
/// builder.open(SyntaxKind::Module, Role::Root, 0, 1);
/// builder.leaf(SyntaxKind::Name, Role::Value, 0, 1);
/// builder.close();
/// let tree = builder.finish();
/// let name = tree.children(tree.root()).next().unwrap();
///
/// let parameter = OpenUnit::new(file, name, "U");
/// let open = Unit::open(parameter.clone());
/// let square = open.multiply(&open).unwrap();
/// assert_eq!(square.to_string(), "U2");
/// assert!(square.is_open());
/// assert_eq!(open.as_open(), Some(&parameter));
/// assert_eq!(square.open_factors().len(), 1);
///
/// // Nothing is known of `U`, so it converts only to itself.
/// let radian = Unit::base(types::BaseUnit::Radian);
/// assert!(open.conversion_factor(&radian).is_err());
///
/// // Where the definition is used, `U` is a unit that is known.
/// let given = square.with_open(|_| Some(radian.clone())).unwrap();
/// assert_eq!(given.to_string(), "rad2");
/// assert_eq!(square.solve(&given), Some((&parameter, radian)));
/// # Ok::<(), source::SourceError>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OpenUnit {
    /// The file that declares it.
    file: File,
    /// Its `Name` node there.
    name: NodeId,
    /// Its name as written, for messages.
    text: String,
}

impl OpenUnit {
    /// The unit parameter written `text` at the `Name` node `name` in `file`.
    #[must_use]
    pub fn new(file: File, name: NodeId, text: &str) -> Self {
        Self {
            file,
            name,
            text: text.to_owned(),
        }
    }

    /// The file that declares it.
    #[must_use]
    pub fn file(&self) -> File {
        self.file
    }

    /// Its `Name` node in that file.
    #[must_use]
    pub fn name(&self) -> NodeId {
        self.name
    }

    /// Its name as written, `U`.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl Unit {
    /// The parameter the unit is, when it is one unit parameter and nothing else.
    #[must_use]
    pub fn as_open(&self) -> Option<&OpenUnit> {
        match self.open_factors() {
            [(parameter, power)]
                if *power == Exponent::ONE
                    && self.factors().is_empty()
                    && self.scale().to_bits() == 1.0_f64.to_bits() =>
            {
                Some(parameter)
            }
            _ => None,
        }
    }

    /// The unit with each unit parameter replaced by the unit `unit_of` gives for it; one it gives
    /// none for stays. `None` when a power or the scale of the result leaves the range units are
    /// kept in, as for [`multiply`](Self::multiply), and for a magnitude with a reference, which
    /// no parameter stands for.
    #[must_use]
    pub fn with_open(&self, unit_of: impl Fn(&OpenUnit) -> Option<Self>) -> Option<Self> {
        if !self.is_open() {
            return Some(self.clone());
        }
        let mut result = self.without_open();
        for (parameter, power) in self.open_factors() {
            let unit = unit_of(parameter).unwrap_or_else(|| Self::open(parameter.clone()));
            if unit.reference().is_some() {
                return None;
            }
            result = result.multiply(&unit.power(*power)?)?;
        }
        Some(result)
    }

    /// The one unit parameter of the unit and the unit it must stand for to make the whole
    /// `found`: for `U2` and `km2`, `U` and `km`. `None` when the unit has no parameter or
    /// several, which `found` alone cannot tell apart, when no such unit exists, or for a magnitude
    /// with a reference, which no unit parameter stands for.
    #[must_use]
    pub fn solve(&self, found: &Self) -> Option<(&OpenUnit, Self)> {
        let [(parameter, power)] = self.open_factors() else {
            return None;
        };
        // `U` in a definition adds and scales as every unit does, which a reference does not.
        if found.reference().is_some() {
            return None;
        }
        let rest = found.divide(&self.without_open())?;
        let root = Exponent::new(power.denominator(), power.numerator())?;
        Some((parameter, rest.power(root)?))
    }
}

/// The powers of `left` with those of `right`, each through `change`, added: the parameters of a
/// product, or of a quotient when `change` negates. `None` when a power overflows.
pub(super) fn merged(
    left: &[(OpenUnit, Exponent)],
    right: &[(OpenUnit, Exponent)],
    change: fn(Exponent) -> Exponent,
) -> Option<Vec<(OpenUnit, Exponent)>> {
    let mut result = left.to_vec();
    for (parameter, power) in right {
        add_open_power(&mut result, parameter, change(*power))?;
    }
    Some(result)
}

/// Adds `power` to the power of `parameter` in `open`, keeping it sorted by name and then by the
/// place of the declaration, and dropping a parameter whose power comes to zero. `None` when the
/// power overflows.
pub(super) fn add_open_power(
    open: &mut Vec<(OpenUnit, Exponent)>,
    parameter: &OpenUnit,
    power: Exponent,
) -> Option<()> {
    if let Some(position) = open.iter().position(|(own, _)| own == parameter) {
        let sum = open[position].1.checked_add(power)?;
        if sum == Exponent::ZERO {
            open.remove(position);
        } else {
            open[position].1 = sum;
        }
    } else if power != Exponent::ZERO {
        let key = |own: &OpenUnit| (own.text.clone(), own.name.index());
        let place = open.partition_point(|(own, _)| key(own) < key(parameter));
        open.insert(place, (parameter.clone(), power));
    }
    Some(())
}
