# pandas's getting started tutorials, line by line

pandas's documentation starts with ten short tutorials about two tables: the passengers of the
Titanic and measurements of air quality. This page goes through them in order. On the left is what
a tutorial has you type, in the middle what you type here, and on the right what differs. Every line
in the middle column is built and run in CI, and gives the numbers pandas 3.1.2 gives.

["10 minutes to pandas" line by line](beginner-guides.md#10-minutes-to-pandas) is the shorter tour,
and [A worked analysis with DataFrame](dataframes.md) a whole program.

Three things change everywhere, so the tables do not repeat them:

- **A struct names the columns.** pandas looks at a file and guesses each column's type. Here you
  write the columns you want and their types, and the compiler checks every use of them. A column
  with empty cells is an `f64 | None`.
- **A frame has no index.** Rows are numbered from 0, and what pandas keeps in the index is a
  column.
- **A frame's columns do not change.** `assign` and `rename` make a new frame, and `assign` takes the
  old one with it. Write `air.copy().assign(...)` to keep both.

A whole program in the tutorials' style:

File `titanic/main.byn`:

```python
class Passenger(Struct):
    Name: str
    Sex: str
    Age: f64 | None
    Fare: f64


def main() -> Raises[None, OSError | ValueError]:
    with open("titanic.csv", "w") as file:
        file.write("PassengerId,Name,Sex,Age,Fare\n")
        file.write('1,"Braund, Mr. Owen",male,22,7.25\n')
        file.write('2,"Cumings, Mrs. John",female,38,71.2833\n')
        file.write('6,"Moran, Mr. James",male,,8.4583\n')
    titanic: DataFrame[Passenger] = DataFrame.read_csv("titanic.csv")
    titanic.info()
    print(titanic["Age"].mean())
    print(titanic.groupby("Sex")["Fare"].mean())
```

```text
$ baryon run titanic
DataFrame: 3 rows
Data columns (total 4 columns):
 #   Column  Non-Null Count  Dtype
---  ------  --------------  -----
 0   Name    3 non-null      str
 1   Sex     3 non-null      str
 2   Age     2 non-null      f64 | None
 3   Fare    3 non-null      f64
dtypes: f64(1), f64 | None(1), str(2)
30.0
      Sex      Fare
0  female  71.28330
1    male   7.85415
```

The file has a column the struct leaves out, `PassengerId`. It is not read.

## What kind of data does pandas handle?

| pandas | Baryon | What differs |
| --- | --- | --- |
| `pd.DataFrame({"Name": [...], "Age": [22, 35]})` | `DataFrame({"Name": ["Braund, Mr. Owen Harris", "Allen, Mr. William Henry"], "Age": [22, 35]})` | |
| `df["Age"]`, `df["Age"].max()` | `df["Age"]`, `df["Age"].max()` | |
| `ages = pd.Series([22, 35, 58], name="Age")` | `ages = Array([22, 35, 58])` | A column is an array, with no name of its own |
| `df.describe()` | `df.describe()` | The names of the rows are a column, `statistic` |

## How do I read and write tabular data?

| pandas | Baryon | What differs |
| --- | --- | --- |
| `titanic = pd.read_csv("data/titanic.csv")` | `titanic: DataFrame[Passenger] = DataFrame.read_csv("titanic.csv")` | |
| `titanic.head(8)` | `titanic.head(8)` | |
| `titanic.dtypes`, `titanic.info()` | `titanic.info()` | No index and no memory line |
| `titanic.to_excel("titanic.xlsx", index=False)` | `titanic.to_csv("passengers.csv")` | Coming: Excel files; save as CSV, which Excel opens |
| `pd.read_excel("titanic.xlsx")` | | In Excel, save the sheet as CSV |

## How do I select a subset of a DataFrame?

| pandas | Baryon | What differs |
| --- | --- | --- |
| `titanic["Age"].shape` | `titanic["Age"].shape` | |
| `titanic[["Age", "Sex"]].shape` | `titanic[["Age", "Sex"]].shape` | |
| `above_35 = titanic[titanic["Age"] > 35]` | `above_35 = titanic[titanic["Age"] > 35]` | |
| `titanic[titanic["Pclass"].isin([2, 3])]` | `titanic[titanic["Pclass"].isin([2, 3])]` | |
| `titanic[titanic["Age"].notna()]` | `titanic[titanic["Age"].notna()]` | |
| `titanic.loc[titanic["Age"] > 35, "Name"]` | `titanic["Name"][titanic["Age"] > 35]` | Column, then rows |
| `titanic.iloc[9:25, 2:5]` | `titanic[["Pclass", "Name"]][2:5]` | Columns go by name |
| `titanic.iloc[0:3, 3] = "anonymous"` | `titanic.copy().assign(Name=["anonymous" if row < 3 else name.copy() for row, name in enumerate(titanic["Name"])])` | A column of numbers takes `titanic["Fare"][0:3] = 0.0`; one of text is built again |

## How do I create plots in pandas?

Plots are drawn with [`byplot`](../reference/plotting.md), which has matplotlib's names: after
`import byplot as plt` and `ax = plt.axes()`, draw on `ax`.

| pandas | Baryon | What differs |
| --- | --- | --- |
| `air_quality["station_paris"].plot()` | `ax.plot(hours, air["station_paris"].fillna(nan), label="station_paris")` | A plot takes plain numbers. `fillna(nan)` leaves a gap where a value is missing, as pandas does. `nan` comes from `math` |
| `air_quality.plot.scatter(x="station_london", y="station_paris")` | `points.scatter(air["station_london"].fillna(nan), air["station_paris"].fillna(nan))` | |
| `axs.set_ylabel("NO$_2$ concentration")` | `ax.set_ylabel("NO2 concentration")` | |
| `fig.savefig("no2_concentrations.png")` | `ax.savefig("no2_concentrations.png")` | |
| `air_quality.plot.box()` | | Coming |

## How to create new columns derived from existing columns

| pandas | Baryon | What differs |
| --- | --- | --- |
| `air_quality["london_mg_per_cubic"] = air_quality["station_london"] * 1.882` | `more = air.copy().assign(london_mg_per_cubic=air["station_london"] * 1.882)` | |
| `air_quality["station_paris"] / air_quality["station_antwerp"]` | `more["station_paris"] / more["station_antwerp"]` | A missing value on either side gives a missing value |
| `air_quality.rename(columns={"station_antwerp": "BETR801", ...})` | `ratio.rename(columns={"station_antwerp": "BETR801", "station_paris": "FR04014"})` | |
| `air_quality_renamed.rename(columns=str.lower)` | | Write out each new name |

## How to calculate summary statistics

One call to watch, though the tutorial does not make it: the standard deviation of a column says
how it divides. `titanic["Age"].std(ddof=1)` is the number pandas prints for
`titanic["Age"].std()`, and leaving `ddof` out is an error that says so.

| pandas | Baryon | What differs |
| --- | --- | --- |
| `titanic["Age"].mean()` | `titanic["Age"].mean()` | |
| `titanic[["Age", "Fare"]].median()` | `titanic[["Age", "Fare"]].median()` | A frame of one row |
| `titanic[["Age", "Fare"]].describe()` | `titanic[["Age", "Fare"]].describe()` | |
| `titanic.agg({"Age": ["min", "max"], "Fare": ["mean"]})` | `titanic.groupby("Sex").agg(low=("Age", "min"), high=("Age", "max"), fare=("Fare", "mean"))` | `agg` is for groups; for the whole frame use `describe()` |
| `titanic[["Sex", "Age"]].groupby("Sex").mean()` | `titanic[["Sex", "Age"]].groupby("Sex").mean()` | The key stays a column |
| `titanic.groupby("Sex").mean(numeric_only=True)` | `titanic.groupby("Sex").mean(numeric_only=True)` | |
| `titanic.groupby(["Sex", "Pclass"])["Fare"].mean()` | `titanic.groupby(["Sex", "Pclass"])["Fare"].mean()` | |
| `titanic["Pclass"].value_counts()` | `titanic["Pclass"].value_counts()` | The result is a frame |
| `titanic.groupby("Pclass")["Pclass"].count()` | `titanic.groupby("Pclass").size()` | |

## How to reshape the layout of tables

| pandas | Baryon | What differs |
| --- | --- | --- |
| `titanic.sort_values(by="Age")` | `titanic.sort_values(by="Age")` | |
| `titanic.sort_values(by=["Pclass", "Age"], ascending=False)` | `titanic.sort_values(by=["Pclass", "Age"], ascending=False)` | |
| `pd.read_csv("air_quality_long.csv", index_col="date.utc")` | `DataFrame.read_csv("air_quality_long.csv", columns={"date": "date.utc"})` | The field `date` holds the file's column `date.utc` |
| `no2.sort_index().groupby(["location"]).head(2)` | `no2.sort_values("date").groupby("location").head(2)` | |
| `no2_subset.pivot(columns="location", values="value")` | | The columns would come from the values, which the compiler cannot know. Keep one row for each value |
| `air_quality.pivot_table(values="value", index="location", columns="parameter", aggfunc="mean")` | `measured.groupby(["location", "parameter"])["value"].mean()` | The same numbers, a row for each pair |
| `no2_pivoted.melt(id_vars="date.utc", value_vars=[...], value_name="NO_2", var_name="id_location")` | `air.melt(id_vars="when", value_vars=["station_paris", "station_london"], value_name="NO_2", var_name="id_location")` | |

## How to combine data from multiple tables

| pandas | Baryon | What differs |
| --- | --- | --- |
| `pd.concat([air_quality_pm25, air_quality_no2], axis=0)` | `concat([pm25, no2])` | |
| `air_quality.sort_values("date.utc")` | `air_quality.sort_values("date")` | |
| `pd.concat([pm25, no2], keys=["PM25", "NO2"])` | | Give each frame a column that says which it is, with `assign` |
| `pd.merge(air_quality, stations_coord, how="left", on="location")` | `air_quality.merge(stations, how="left", on="location")` | |
| `pd.merge(air_quality, air_quality_parameters, how="left", left_on="parameter", right_on="id")` | `air_quality.merge(parameters, how="left", left_on="parameter", right_on="id")` | |

## How to handle time series data with ease

A field `when: datetime` in the frame's struct makes `read_csv` read the column as dates
([Columns of dates](../reference/dataframes.md#columns-of-dates)). A field cannot have the name of
its type, so `when` holds the file's column `datetime`.

| pandas | Baryon | What differs |
| --- | --- | --- |
| `air_quality.city.unique()` | `measured["city"].unique()` | |
| `pd.read_csv("air_quality_no2_long.csv", parse_dates=["datetime"])` | `DataFrame.read_csv("air_quality_no2.csv", columns={"when": "datetime"})` | The type of the field `when` says that it holds dates |
| `pd.to_datetime(air_quality["datetime"])` | `to_datetime(texts)` | For dates that came as text. No form is guessed: `format="%d/%m/%Y"` names another than ISO 8601 |
| `air_quality["datetime"].min(), air_quality["datetime"].max()` | `measured["date"].min(), measured["date"].max()` | |
| `air_quality["datetime"].max() - air_quality["datetime"].min()` | `measured["date"].max() - measured["date"].min()` | |
| `air_quality["month"] = air_quality["datetime"].dt.month` | `monthly = air.copy().assign(month=air["when"].dt.month)` | |
| `air_quality.groupby([air_quality["datetime"].dt.weekday, "location"])["value"].mean()` | `monthly.groupby("month")["station_london"].mean()` | Make the part a column first, then group by its name |
| `no_2.index.weekday` | `air["when"].dt.weekday` | A frame has no index: read the column |
| `no_2.resample("D").max()` | `dated.groupby("day")["station_london"].max()` | `day` is `air["when"].dt.normalize()`. A day with no rows has no group, where `resample` gives `NaN` |
| `no_2["2019-05-20":"2019-05-21"]` | `air[(air["when"] >= datetime(2019, 5, 7, 3)) & (air["when"] < datetime(2019, 6, 1))]` | A mask |

## How to manipulate textual data

| pandas | Baryon | What differs |
| --- | --- | --- |
| `titanic["Name"].str.lower()` | `titanic["Name"].str.lower()` | |
| `titanic["Name"].str.split(",").str.get(0)` | `titanic["Name"].str.split(",").str.get(0)` | The two go together: no column holds lists |
| `titanic[titanic["Name"].str.contains("Countess")]` | `titanic[titanic["Name"].str.contains("Countess")]` | |
| `titanic.loc[titanic["Name"].str.len().idxmax(), "Name"]` | `titanic["Name"][titanic["Name"].str.len().argmax()]` | |
| `pd.to_numeric(prices, errors="coerce")`, `prices.astype(float)` | `to_numeric(prices, errors="coerce")`, `prices.astype(float)` | [What cannot be read](../reference/text-arrays.md#numbers-and-dates-from-text) is `None`, not NaN |
| `titanic["Sex"].replace({"male": "M", "female": "F"})` | `titanic["Sex"].replace({"male": "M", "female": "F"})` | |

If you type the name on the left by habit, the error usually says what to write instead.

## Where to go next

[DataFrames](../reference/dataframes.md) is the reference for all of this, with what each operation
costs, and [What works and what is coming](../reference/status.md) lists what is still missing.
