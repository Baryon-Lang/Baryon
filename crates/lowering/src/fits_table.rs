//! FITS binary tables read into a frame (decision 0079, roadmap 4.2.5.1):
//! `fits.getdata(filename, ext)` where the context needs a `DataFrame`.
//!
//! The reader is Baryon code in the library, which knows nothing of the schema, so this
//! module calls it once for the file and once for each column the checker found in the
//! frame's type, as [`Builder::frame_read_parquet`] does for a Parquet file:
//!
//! 1. `fits_table_plan(path, ext, names)` of `<std>/frame_fits.byn` walks the file's headers
//!    to the table and plans the reading of the columns `names`. An `ext` left out is -1,
//!    which asks for `AstroPy`'s choice: the primary HDU, or HDU 1 when the primary has no
//!    data.
//! 2. `fits_table_read(plan, path)` of `<std>/frame_fits_columns.byn` reads the planned
//!    columns in one pass over the table's rows.
//! 3. For each column, in order, the function of `<std>/frame_fits_columns.byn` or
//!    `<std>/frame_fits_whole.byn` named after the type of its field, `fits_table_f64` or
//!    `fits_table_optional_str`, takes its column from what step 2 gave, borrowed `InOut`, and
//!    makes it what the frame stores.
//! 4. The columns move into the frame's tuple.
//!
//! Every call can fail, so each has the error edge of the `getdata` call; the error each
//! raises goes to that edge as it is, so every one of these functions declares the call's own
//! error type, `OSError | ValueError`. A column that is built stays an owning temporary until
//! the last call has returned, so an error in a later column frees the earlier ones.

use crate::builder::Builder;
use crate::frame_parquet::suffix;
use crate::frames::erase;
use mir::{Argument, Constant, ConstantValue, Operand, Place, Rvalue};
use syntax::NodeId;
use types::{Float, Integer, Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// `fits.getdata(path, ext)` into `place`, the frame's type being the call's own, which the
    /// checker took from the context; `ext` is `None` when it is left out.
    ///
    /// Cost at run time: the library reads the headers up to the table, then the table's rows
    /// once, in chunks of about 256 KiB, copying out the columns the frame names. A column of
    /// the table that the frame's type does not name is never decoded.
    pub(crate) fn frame_read_fits(
        &mut self,
        place: Place,
        path: NodeId,
        ext: Option<NodeId>,
        node: NodeId,
    ) {
        let ty = self.ty(node);
        let Some(columns) = self.frame_columns(node) else {
            return self.unsupported(node, "`fits.getdata` of a table without the frame's type");
        };
        let text = Type::new(self.db, TypeKind::Str);
        let int = self.int_type();
        let list = |item| Type::new(self.db, TypeKind::List(item));
        let name = |name: &str| Constant {
            ty: text,
            value: ConstantValue::Str(name.to_owned()),
        };
        let names = self.temporary(list(text), node);
        self.drop_later(names);
        let written = columns
            .iter()
            .map(|column| Operand::Constant(name(&column.name)))
            .collect();
        self.assign(
            Place::from(names),
            Rvalue::Aggregate(list(text), written),
            node,
        );
        let ext = ext.map_or_else(
            || Operand::Constant(Constant::integer(int, -1)),
            |ext| self.operand_as(ext, int),
        );
        let ext = Place::from(self.held(int, ext, node));
        let plan = self.temporary(list(int), node);
        let path = self.borrow(path);
        let given = [path.clone(), ext, Place::from(names)];
        let given = given.into_iter().map(Argument::Borrow).collect();
        if !self.csv_call("fits_table_plan", given, Place::from(plan), node) {
            return;
        }
        self.drop_later(plan);
        let plan = Place::from(plan);
        let read = self.temporary(self.fits_read_type(), node);
        let given = [plan.clone(), path.clone()];
        let given = given.into_iter().map(Argument::Borrow).collect();
        if !self.csv_call("fits_table_read", given, Place::from(read), node) {
            return;
        }
        self.drop_later(read);
        let read = Place::from(read);
        // The columns are owning temporaries of this scope while a later one may fail, and
        // the frame's once none can.
        self.enter();
        let mut built = Vec::with_capacity(columns.len());
        for (position, column) in (0_i128..).zip(columns) {
            let (element, optional) = match column.element.kind(self.db) {
                TypeKind::Optional(value) => (*value, true),
                _ => (column.element, false),
            };
            let Some(suffix) = suffix(self.db, element) else {
                self.unsupported(node, "`fits.getdata` of a table column of this type");
                self.forget();
                return;
            };
            let function = if optional {
                format!("fits_table_optional_{suffix}")
            } else {
                format!("fits_table_{suffix}")
            };
            let position = Operand::Constant(Constant::integer(int, position));
            let position = Place::from(self.held(int, position, node));
            let label = Operand::Constant(name(&column.name));
            let label = Place::from(self.held(text, label, node));
            let given = vec![
                Argument::Borrow(plan.clone()),
                Argument::Borrow(position),
                Argument::Borrow(path.clone()),
                Argument::InOut(read.clone()),
                Argument::Borrow(label),
            ];
            let stored = erase(self.db, column.array(self.db));
            let values = self.temporary(stored, node);
            if !self.csv_call(&function, given, Place::from(values), node) {
                self.forget();
                return;
            }
            self.drop_later(values);
            built.push(Operand::Move(Place::from(values)));
        }
        self.forget();
        self.assign(place, Rvalue::Aggregate(ty, built), node);
    }

    /// The type of what `fits_table_read` gives, `FitsRead` in `<std>/frame_fits_columns.byn`:
    /// `tuple[list[Array[f64, 1]], list[Array[f32, 1]], list[Array[u8, 1]]]`.
    fn fits_read_type(&self) -> Type<'db> {
        let list = |element| {
            let array = Type::new(self.db, TypeKind::Array { element, rank: 1 });
            Type::new(self.db, TypeKind::List(array))
        };
        let primitive = |primitive| Type::new(self.db, TypeKind::Primitive(primitive));
        let lists = vec![
            list(primitive(Primitive::Float(Float::F64))),
            list(primitive(Primitive::Float(Float::F32))),
            list(primitive(Primitive::Integer(Integer::U8))),
        ];
        Type::new(self.db, TypeKind::Tuple(lists))
    }
}
