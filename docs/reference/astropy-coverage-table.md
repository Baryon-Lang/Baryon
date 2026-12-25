# AstroPy coverage: table

The third part of the [AstroPy coverage](astropy-coverage.md) list: every public name of
AstroPy 8.0.3's `astropy.table`, and what Baryon has for it. The first part says what each status
means and how the list is checked.

A table in Baryon is a [`DataFrame`](dataframes.md) whose columns may hold units, times and sky
positions ([decision 0100](../decisions/0100-frames-with-units-times-and-positions.md)). So most of
what `astropy.table` does is there under pandas's names, and few of its own names are needed. This
list counts names, not abilities. [Tables with units](astrobaryon-table.md#for-astropy-users) shows
the calls side by side.

## `astropy.table`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `BST` | Not provided | A piece of AstroPy's own machinery: an index engine. A frame has no index; [sort](dataframe-operations.md#sorting) and [join](dataframe-operations.md#joining) work on any column |
| `Column` | Not provided | A column is a field of the table's struct, `flux: Quantity[u.Jy]`, and `stars.flux` gives its values ([Columns with units](astrobaryon-table.md#columns-with-units)) |
| `ColumnGroups` | Not provided | [`groupby`](dataframe-operations.md#grouping) on the frame, then the column |
| `ColumnInfo` | Not provided | A piece of AstroPy's own machinery: the notes a column carries. A file's are in [`Table.info`](astrobaryon-table.md#tableinfo) |
| `Conf` | Not provided | Settings for how a table prints: a frame [prints](dataframes.md#printing) one way |
| `JSViewer` | Not provided | Shows a table in a browser or a notebook, which Baryon does not run in |
| `MaskedColumn` | Not provided | A field that may be missing is `T \| None`, and a missing quantity is NaN ([For AstroPy users](astrobaryon-table.md#for-astropy-users)) |
| `MixinRegistryError` | Not provided | A piece of AstroPy's own machinery: lets any Python object be a column. A frame's columns are the types [the reference](dataframes.md#the-type) lists, with quantities, times and positions |
| `NdarrayMixin` | Not provided | A piece of AstroPy's own machinery: puts a NumPy array in a table |
| `PprintIncludeExclude` | Not provided | As `Conf` |
| `QTable` | Not provided | [`Table`](astrobaryon-table.md), whose columns with units are quantities, as `QTable`'s are |
| `Row` | Not provided | A row is the table's struct: [`stars[i]`](dataframes.md#rows) and [`stars.itertuples()`](dataframes.md#looping-over-rows) give it |
| `SCEngine` | Not provided | As `BST` |
| `SerializedColumn` | Not provided | As `MixinRegistryError` |
| `SortedArray` | Not provided | As `BST` |
| `StringTruncateWarning` | Not provided | A column of `str` holds text of any length, so nothing is cut |
| `Table` | Mapped | [`Table`](astrobaryon-table.md) |
| `TableAttribute` | Not provided | For subclasses of `Table`: Baryon has no class inheritance |
| `TableColumns` | Not provided | A piece of AstroPy's own machinery: the ordered columns inside a table. `stars.columns` gives [their names](dataframes.md#len-shape-and-columns) |
| `TableFormatter` | Not provided | As `Conf` |
| `TableGroups` | Not provided | [`groupby`](dataframe-operations.md#grouping) on the frame, or a [loop over its groups](dataframes.md#looping-over-groups) |
| `TableInfo` | Mapped | [`TableInfo`](astrobaryon-table.md#tableinfo), of a file rather than of a table |
| `TableMergeError` | Not provided | Frames that cannot be joined or stacked are a compile error |
| `TableRead` | Not provided | A piece of AstroPy's own machinery: [`Table.read`](astrobaryon-table.md#tableread) is a function |
| `TableReplaceWarning` | Not provided | A column keeps its type, so putting another type in it is a compile error |
| `TableWrite` | Not provided | A piece of AstroPy's own machinery: [`Table.write`](astrobaryon-table.md#tablewrite) is a function |
| `as_dask_column` | Not provided | Dask: Baryon's frames are in memory |
| `classic` | Not provided | As `JSViewer` |
| `conf` | Not provided | As `Conf` |
| `connect` | Not provided | A piece of AstroPy's own machinery: the module that ties file formats to `Table` |
| `dstack` | Coming | Roadmap 4.2.6: columns with several values in a row |
| `from_df` | Not provided | As `from_pandas` |
| `from_pandas` | Not provided | Python's data frame libraries: exchange a file, such as [Parquet](parquet-files.md) |
| `get_header_from_yaml` | Not provided | A piece of AstroPy's own machinery: the ECSV header, which [`Table.read`](astrobaryon-table.md#tableread) and `Table.write` handle |
| `get_mixin_handler` | Not provided | As `MixinRegistryError` |
| `get_yaml_from_header` | Not provided | As `get_header_from_yaml` |
| `get_yaml_from_table` | Not provided | As `get_header_from_yaml` |
| `hstack` | Not provided | [`concat([first, second], axis=1)`](dataframe-operations.md#stacking-frames-with-other-columns), pandas's name |
| `ipydatagrid` | Not provided | As `JSViewer` |
| `join` | Not provided | [`stars.merge(other, on="name")`](dataframe-operations.md#joining), pandas's name, since a table is a frame |
| `join_distance` | Mapped | [`join_distance(0.2)(a.x, b.x)`](astrobaryon-table.md#joining-on-near-positions) gives the numbers `merge` joins on |
| `join_skycoord` | Mapped | [`join_skycoord(2.0 * u.arcsec)(a.place, b.place)`](astrobaryon-table.md#joining-on-near-positions) gives the numbers `merge` joins on |
| `register_mixin_handler` | Not provided | As `MixinRegistryError` |
| `registry` | Not provided | A piece of AstroPy's own machinery: the list of file formats, which a program cannot add to |
| `represent_mixins_as_columns` | Not provided | As `MixinRegistryError` |
| `serialize_method_as` | Not provided | As `MixinRegistryError` |
| `setdiff` | Not provided | [`first.merge(second[["name"]], on="name", how="left_anti")`](dataframe-operations.md#rows-without-a-partner), pandas's name |
| `table_info` | Not provided | [`Table.info(path)`](astrobaryon-table.md#tableinfo), of a file before it is read |
| `to_df` | Not provided | As `from_pandas` |
| `to_pandas` | Not provided | As `from_pandas` |
| `unique` | Not provided | [`stars.drop_duplicates(subset="name")`](dataframe-operations.md#rows-that-repeat), pandas's name |
| `vstack` | Not provided | [`concat([first, second])`](dataframe-operations.md#stacking-frames), pandas's name |
