//! What an assignment cannot do to a file read through the standard library (roadmap
//! 1.9.2226).
//!
//! `ds.variables["temp"]`, `f["run1/temp"]` and `Array.load("run.npz")["temp"]` look something
//! up in a file: they give a new value, not a place in memory. Storing a value there would
//! overwrite whatever that memory held, or be lost with it, and leave the file as it was. The
//! same goes for the array a subscript of a `NetCDF` variable reads, in `var[:] += 1.0`, and
//! for an entry of a FITS header or of `attrs`, which only a plain `=` with one target sets.
//! Each is reported with the call or the statement that does the write. Those statements,
//! `var[:] = values`, `header["A"] = 1` and `f["x"].attrs["units"] = "K"`, are checked in
//! `netcdf_writing`, `fits_header` and `h5by_writing`.

use super::Body;
use syntax::{NodeId, Role, SyntaxKind};

impl Body<'_> {
    /// Reports `target`, a place a statement stores into, when it is looked up in a file, or
    /// values read from one, and returns whether it was. Called before `target` is typed,
    /// because a lookup's own type comes from its use, and after the plain assignments that do
    /// write a file are done.
    pub(super) fn file_item_assigned(&mut self, target: NodeId) -> bool {
        if self.tree.kind(target) != SyntaxKind::Subscript {
            return false;
        }
        let Some(value) = self.tree.child(target, Role::Value) else {
            return false;
        };
        let Some((message, label, help)) = self.lookup_refusal(target, value) else {
            return false;
        };
        self.lowerer.error(target, message, label, Some(&help));
        true
    }

    /// The message, the label and the help for `target`, a subscript of `value`, when an
    /// assignment of its own does not write it either, or only a plain `=` does; `None` for a
    /// subscript of anything but a file's contents.
    fn lookup_refusal(
        &mut self,
        target: NodeId,
        value: NodeId,
    ) -> Option<(&'static str, &'static str, String)> {
        let text = self.tree.text(target, self.text);
        let object = self.tree.text(value, self.text);
        if self.names_netcdf(target, "Variable") {
            return Some((
                "a variable of a NetCDF file cannot be assigned",
                "looks a variable up in the file",
                format!(
                    "write its values with `{text}[:] = values`; make a new variable with \
                     `createVariable`, as `ds.createVariable(\"temp\", \"f8\", (\"time\",))`"
                ),
            ));
        }
        if self.names_netcdf_dimension(target) {
            return Some((
                "a dimension of a NetCDF file cannot be assigned",
                "looks a dimension up in the file",
                "make a new dimension with `createDimension`, as \
                 `ds.createDimension(\"time\", 10)`"
                    .to_owned(),
            ));
        }
        if self.names_h5by(target).is_some() {
            return Some((
                "an object of an HDF5 file cannot be assigned",
                "looks an object up in the file",
                "make a new dataset with `create_dataset`, as \
                 `f.create_dataset(\"run1/temp\", data=values)`"
                    .to_owned(),
            ));
        }
        if self.names_netcdf(value, "Variable") {
            return Some((
                "the values of a NetCDF variable are written by a plain `=` of their own",
                "reads the values into a new array",
                format!(
                    "read them, change the array and write it back: \
                     `values: Array[f64, 1] = {text}`, then `{text} = values`"
                ),
            ));
        }
        if matches!(self.names_h5by(value), Some("Dataset" | "lookup")) {
            return Some((
                "the values of an HDF5 dataset cannot be changed once it is made, so far",
                "reads the values into a new array",
                format!(
                    "change an array read from `{object}`, and write it as a new dataset with \
                     `create_dataset`, as `f.create_dataset(\"new\", data=values)`"
                ),
            ));
        }
        let entry = if self.comments_of(value).is_some() || self.names_header(value) {
            "an entry of a FITS header is set by a plain `=` of its own"
        } else if self.attrs_owner(value).is_some() {
            "an HDF5 attribute is set by a plain `=` of its own"
        } else {
            let index = self.tree.child(target, Role::Index)?;
            return (self.array_load_arguments(value).is_some() && self.is_text(index)).then(
                || {
                    (
                        "an array of an archive cannot be assigned",
                        "reads the array from the file",
                        "write an archive with `Array.savez`, as \
                     `Array.savez(\"run.npz\", temp=values)`"
                            .to_owned(),
                    )
                },
            );
        };
        Some((
            entry,
            "set some other way here",
            format!("write it in a statement of its own: `{text} = value`"),
        ))
    }

    /// Whether `node`, before it is checked, is `ds.dimensions[name]` of a variable that holds
    /// a `netCDF4` `Dataset`.
    fn names_netcdf_dimension(&self, node: NodeId) -> bool {
        self.tree
            .child(node, Role::Value)
            .filter(|&value| self.tree.kind(value) == SyntaxKind::Attribute)
            .and_then(|value| {
                let attribute = self.tree.child(value, Role::Attribute)?;
                let dataset = self.tree.child(value, Role::Value)?;
                Some(
                    self.tree.text(attribute, self.text) == "dimensions"
                        && self.names_netcdf(dataset, "Dataset"),
                )
            })
            .unwrap_or(false)
    }
}
