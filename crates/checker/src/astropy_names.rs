//! What to write instead of a name of `AstroPy`'s that `AstroBaryon` does another way (roadmap
//! 4.2.19.32).
//!
//! A table is a `DataFrame` (decision 0100), so `AstroPy`'s methods of a `Table` are pandas's here,
//! as the guide [`AstroPy` tables in Baryon](../../../docs/guide/astropy-tables.md) lists. A name
//! is listed only while it is missing.

/// How to drop, keep and rename columns.
const FEWER: &str = "each gives a table with other columns: `t.drop(columns=\"a\")`, \
                     `t[[\"a\", \"b\"]]` and `t.rename(columns={\"a\": \"b\"})`";

/// How to add columns.
const MORE: &str = "write a table with more columns: `bright = t.assign(flux=values)`";

/// The note for the frame method `wanted`, when `AstroPy`'s `Table` has it.
pub(crate) fn table_method_note(wanted: &str) -> Option<&'static str> {
    Some(match wanted {
        "write" => {
            "it belongs to the class `Table`: `from astrobaryon.table import Table`, then \
             `Table.write(t, \"stars.ecsv\", overwrite=True)`"
        }
        "pprint" | "pprint_all" | "pformat" | "pformat_all" | "more" => {
            "`print(t)` shows the first and last rows, `print(t.head(20))` the first 20, and \
             `print(t.to_string())` all of them"
        }
        "sort" => "write `t.sort_values(\"a\")`, which gives a new table",
        "reverse" => "write `t[::-1]`, a new table",
        "group_by" => {
            "write `t.groupby(\"name\").mean()`, or `for name, group in t.groupby(\"name\"):`"
        }
        "add_column" | "add_columns" | "replace_column" => MORE,
        "remove_column" | "remove_columns" | "keep_columns" | "rename_column"
        | "rename_columns" => FEWER,
        "add_row" | "insert_row" => {
            "put the rows in a list and make the table once, `DataFrame(rows)`, or join two \
             tables, `concat([t, more])`"
        }
        "remove_row" | "remove_rows" => "keep the others: `t[1:]`, or `t[t.a > 0.0]` with a mask",
        "filled" => "write `t.fillna({\"a\": 99})`",
        "to_pandas" => "it is one already: a table is a `DataFrame`",
        "add_index" => "a table has no index: `t[t.a == 2]` finds rows, and `merge` many keys",
        _ => return None,
    })
}

/// The note for `t.wanted`, read off a frame without a call, when `AstroPy`'s `Table` has it.
pub(crate) fn table_attribute_note(wanted: &str) -> Option<&'static str> {
    Some(match wanted {
        "colnames" => "`t.columns` lists the names",
        "meta" => {
            "a table keeps no notes beside its columns; `Table.info(path)` shows those of a file"
        }
        "info" => "`Table.info(path)` says what is in a file, and `t.info()` what is in a table",
        _ => return None,
    })
}

/// The note for `model.wanted`, `model` of the class `class` of the modeling module, when
/// `AstroPy`'s has it: what a fit leaves on its model, and the numbered parameters of a compound
/// one, whose class is the same whatever its parts are.
pub(crate) fn model_note(class: &str, wanted: &str) -> Option<&'static str> {
    if matches!(wanted, "cov_matrix" | "stds") {
        return Some(
            "the fitter keeps it: `LevMarLSQFitter(calc_uncertainties=True)`, then \
             `fitter.fit_info.param_cov` after the fit, whose diagonal holds the squares of the \
             errors",
        );
    }
    let (_, number) = wanted.rsplit_once('_')?;
    let numbered = !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit());
    (class.starts_with("CompoundModel") && numbered).then_some(
        "its parameters go by name: `both.value(\"amplitude_0\")` is the number, and \
         `both.parameter(\"amplitude_0\")`, changed and given back with \
         `both.set_parameter(\"amplitude_0\", it)`, holds or limits it in a fit",
    )
}

/// What to write for a `CCDData` and a quantity, which `AstroPy` multiplies, divides, adds and
/// subtracts.
pub(crate) const IMAGE_AND_QUANTITY: &str = "make an image of one pixel of the quantity, which \
     keeps its unit: `ccd.multiply(CCDData(Array([[1.5]]), unit=\"electron / adu\"))`; for a \
     detector's gain there is `ccdproc.gain_correct`";

/// The note for `<module>.<member>`, or the `member` imported from it, that Baryon does not have.
pub(crate) fn module_note(module: &str, member: &str) -> Option<&'static str> {
    Some(match (module, member) {
        ("astrobaryon.table", "QTable") => {
            "`Table` is both: a column whose field is a quantity, `flux: Quantity[u.mJy]`, keeps \
             its unit"
        }
        ("astrobaryon.table", "Column" | "MaskedColumn") => {
            "a column is an array: name it in the struct, `mag: f64`, or `mag: f64 | None` for one \
             with gaps"
        }
        ("astrobaryon.table", "vstack") => "write `concat([a, b])`, which is built in",
        ("astrobaryon.table", "hstack") => "write `concat([a, b], axis=1)`, which is built in",
        ("astrobaryon.table", "join") => "write `a.merge(b, on=\"name\")`",
        ("astrobaryon.table", "setdiff") => {
            "write `a.merge(b[[\"name\"]], on=\"name\", how=\"left_anti\")`, the rows of `a` that \
             `b` lacks"
        }
        ("astrobaryon.table", "unique") => "write `t.drop_duplicates(subset=\"name\")`",
        ("astrobaryon.units", "ly") => "the unit is `u.lyr`",
        ("astrobaryon.timeseries", "BinnedTimeSeries") => {
            "`aggregate_downsample` gives the bins of a light curve"
        }
        _ => return None,
    })
}

/// The note for `callee`, a class or method of `AstroBaryon`, that has no parameter `wanted`, when
/// `AstroPy`'s has one.
pub(crate) fn parameter_note(callee: &str, wanted: &str) -> Option<&'static str> {
    Some(match (callee, wanted) {
        ("Time", "location") => {
            "a `Time` holds no place: give it to the call that needs one, as in \
             `t.light_travel_time(star, location=site)`"
        }
        _ => return None,
    })
}
