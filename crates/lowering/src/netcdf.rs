//! The `netCDF4` module (decision 0047): `Dataset(path)`, `var[:]` and `var[:] = values`, each
//! a call of a [`Builtin::ArrayFile`] that can fail with `OSError`, and `path._apply(line)`,
//! which the library's own functions call to change a file. Everything else a program asks of
//! a `Dataset`, a `Variable` or a `Dimension` is a call of a library function the checker
//! recorded where the program wrote it, lowered as any call is.
//!
//! - `Dataset(path)` writes the header's description lines straight into the `Dataset`'s one
//!   field, a `list[str]`. `Dataset(path, "w", format=...)` does the same after making a new
//!   file: its change is `C` and the format's version, which the format's text gives.
//! - `var[:]` is three calls, as an `h5by` read is (the `h5by` module): the runtime lists the
//!   deflated chunks of a `NetCDF-4` variable, the `h5by` library's `_inflate` inflates them,
//!   and the runtime reads the values, taking the inflated chunks back. A classic file lists
//!   none. Each passes the path and the name the `Variable` holds, its fields 2 and 0; the
//!   element type and rank are the destination's. `var[:] = values` passes them with the
//!   array, borrowed. A subscript that picks part of the variable, `var[0, :, ::2]`, adds four
//!   `int`s for each item.
//! - `path._apply(line)` passes both `str`s; its result is the new description lines.
//!
//! Each call's error edge goes where any failing call's does (the `errors` module).

use crate::builder::Builder;
use mir::{
    Argument, ArrayFile, BinaryOperator, Builtin, Constant, ConstantValue, Operand, Place,
    Projection, Rvalue,
};
use syntax::{NodeId, Role, SyntaxKind};

/// The position of a `Variable`'s `name` field in `<std>/netCDF4.byn`.
const NAME: u32 = 0;

/// The position of a `Variable`'s `_path` field in `<std>/netCDF4.byn`.
const PATH: u32 = 2;

impl<'db> Builder<'db> {
    /// The call `node` of the `netCDF4` built-in `name` into `place`; `arguments` are as the
    /// checker recorded them.
    pub(crate) fn netcdf_call(
        &mut self,
        place: Place,
        name: &str,
        arguments: &[Option<NodeId>],
        node: NodeId,
    ) {
        let (method, given, place) = match (name, arguments) {
            ("netCDF4.Dataset", &[Some(path)]) => {
                let path = self.text_argument(path);
                // The `Dataset`'s one field, its description lines.
                let open = ArrayFile::NetcdfOpen;
                return self.wrapped_call(open, vec![path], Vec::new(), place, node);
            }
            ("netCDF4.create", &[Some(path), Some(format)]) => {
                let path = self.text_argument(path);
                // `NETCDF3_CLASSIC` is version 1; `NETCDF3_64BIT_OFFSET`, version 2.
                let version = if self.text_of(format).contains("CLASSIC") {
                    1
                } else {
                    2
                };
                let change = self.text_constant(&format!("C\t{version}"));
                let create = ArrayFile::NetcdfDefine;
                return self.wrapped_call(create, vec![path, change], Vec::new(), place, node);
            }
            ("netCDF4.apply", &[Some(path), Some(line)]) => {
                let path = self.text_argument(path);
                let line = self.text_argument(line);
                (ArrayFile::NetcdfDefine, vec![path, line], place)
            }
            ("netCDF4.read", [Some(variable), items @ ..]) => {
                let variable = self.borrow(*variable);
                let path = variable.clone().project(Projection::Field(PATH));
                let name = variable.project(Projection::Field(NAME));
                let methods = (ArrayFile::NetcdfChunks, ArrayFile::NetcdfRead);
                return self.inflated_read(place, methods, (path, name), items, node);
            }
            ("netCDF4.write", [Some(variable), Some(array), items @ ..]) => {
                let variable = self.borrow(*variable);
                let path = Argument::Borrow(variable.clone().project(Projection::Field(PATH)));
                let name = Argument::Borrow(variable.project(Projection::Field(NAME)));
                let array = Argument::Borrow(self.borrow(*array));
                let mut given = vec![path, name, array];
                given.extend(self.subscript_words(items));
                (ArrayFile::NetcdfWrite, given, place)
            }
            _ => return self.unsupported(node, "these arguments of a `netCDF4` call"),
        };
        self.raising_call(Builtin::ArrayFile(method), given, place, node);
    }

    /// The four `int` words of each subscript item in `items`, as the runtime reads them: `0`
    /// and the index for an integer, `1` and the start, stop and step for a slice, with
    /// `i64::MIN` for a part the program left out ([`slice_word`](Self::slice_word)), and `2` for
    /// `...`, which only an HDF5 dataset's subscript takes.
    pub(crate) fn subscript_words(&mut self, items: &[Option<NodeId>]) -> Vec<Argument<'db>> {
        let int = self.int_type();
        let left_out = || Operand::Constant(Constant::integer(int, i128::from(i64::MIN)));
        let mut words = Vec::with_capacity(items.len() * 4);
        for &item in items.iter().flatten() {
            if self.tree.kind(item) == SyntaxKind::Ellipsis {
                words.push(Operand::Constant(Constant::integer(int, 2)));
                words.extend([left_out(), left_out(), left_out()]);
            } else if self.tree.kind(item) == SyntaxKind::Slice {
                words.push(Operand::Constant(Constant::integer(int, 1)));
                for role in [Role::Lower, Role::Upper, Role::Step] {
                    let part = self.tree.child(item, role);
                    words.push(match part {
                        Some(part) => {
                            let given = self.operand_as(part, int);
                            self.slice_word(given, part)
                        }
                        None => left_out(),
                    });
                }
            } else {
                words.push(Operand::Constant(Constant::integer(int, 0)));
                words.push(self.operand_as(item, int));
                words.extend([left_out(), left_out()]);
            }
        }
        words.into_iter().map(Argument::Owned).collect()
    }

    /// The word for a slice's part `given`, written at `node`: its value, except that `i64::MIN`,
    /// which says that a part was left out, is one more. Both lie before every position and step
    /// past every one, so they pick the same values, where `count[0:n] = values` with that `n`
    /// was taken for `count[0:]` and wrote over the file (roadmap 1.9.1355, issue #1966). Only the
    /// message for a negative step of an HDF5 dataset can tell them apart.
    ///
    /// Cost: a comparison and an addition, `given + (given == i64::MIN)`; none for a literal.
    fn slice_word(&mut self, given: Operand<'db>, node: NodeId) -> Operand<'db> {
        let int = self.int_type();
        let least = i128::from(i64::MIN);
        if let Operand::Constant(Constant {
            value: ConstantValue::Integer(value),
            ..
        }) = given
        {
            return Operand::Constant(Constant::integer(int, value.max(least + 1)));
        }
        let given = Place::from(self.held(int, given, node));
        let boolean = self.boolean_type();
        let equal = Place::from(self.temporary(boolean, node));
        let marker = Operand::Constant(Constant::integer(int, least));
        let compared = Rvalue::Binary(BinaryOperator::Equal, Operand::Copy(given.clone()), marker);
        self.assign(equal.clone(), compared, node);
        let one = Place::from(self.temporary(int, node));
        self.assign(
            one.clone(),
            Rvalue::Convert(Operand::Copy(equal), int),
            node,
        );
        let word = Place::from(self.temporary(int, node));
        let sum = Rvalue::Binary(
            BinaryOperator::Add,
            Operand::Copy(given),
            Operand::Copy(one),
        );
        self.assign(word.clone(), sum, node);
        Operand::Copy(word)
    }
}
