# AstroPy coverage: stats to wcs

The second part of the [AstroPy coverage](astropy-coverage.md) list: every public name of
AstroPy 8.0.3's `astropy.stats`, `astropy.time`, `astropy.timeseries`, `astropy.units`,
`astropy.utils.iers`, `astropy.visualization` and `astropy.wcs`, and what Baryon has for it. The
first part says what each status means and how the list is checked.

## `astropy.stats`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `Events` | Mapped | [`Events`](astrobaryon-blocks.md) |
| `FitnessFunc` | Not provided | A base class for user fitness functions: `bayesian_blocks` takes AstroPy's three by name ([Bayesian blocks](astrobaryon-blocks.md)) |
| `PointMeasures` | Mapped | [`PointMeasures`](astrobaryon-blocks.md) |
| `RegularEvents` | Mapped | [`RegularEvents`](astrobaryon-blocks.md) |
| `RipleysKEstimator` | Mapped | [`RipleysKEstimator`](astrobaryon-stats-models.md) |
| `SigmaClip` | Mapped | [`SigmaClip`](astrobaryon-stats.md) |
| `SigmaClippedStats` | Mapped | [`SigmaClippedStats`](astrobaryon-stats-models.md) |
| `akaike_info_criterion` | Mapped | [`akaike_info_criterion`](astrobaryon-stats-models.md) |
| `akaike_info_criterion_lsq` | Mapped | [`akaike_info_criterion_lsq`](astrobaryon-stats-models.md) |
| `bayesian_blocks` | Mapped | [`bayesian_blocks`](astrobaryon-blocks.md) |
| `bayesian_info_criterion` | Mapped | [`bayesian_info_criterion`](astrobaryon-stats-models.md) |
| `bayesian_info_criterion_lsq` | Mapped | [`bayesian_info_criterion_lsq`](astrobaryon-stats-models.md) |
| `binned_binom_proportion` | Mapped | [`binned_binom_proportion`](astrobaryon-stats-models.md) |
| `binom_conf_interval` | Mapped | [`binom_conf_interval`](astrobaryon-stats-tests.md) |
| `biweight_location` | Mapped | [`biweight_location`](astrobaryon-stats.md) |
| `biweight_midcorrelation` | Mapped | [`biweight_midcorrelation`](astrobaryon-stats-models.md) |
| `biweight_midcovariance` | Mapped | [`biweight_midcovariance`](astrobaryon-stats-models.md) |
| `biweight_midvariance` | Mapped | [`biweight_midvariance`](astrobaryon-stats.md) |
| `biweight_scale` | Mapped | [`biweight_scale`](astrobaryon-stats.md) |
| `bootstrap` | Mapped | [`bootstrap`](astrobaryon-stats-tests.md) |
| `calculate_bin_edges` | Mapped | [`calculate_bin_edges`](astrobaryon-blocks.md) |
| `cdf_from_intervals` | Mapped | [`cdf_from_intervals`](astrobaryon-stats-models.md) |
| `circcorrcoef` | Mapped | [`circcorrcoef`](astrobaryon-stats-tests.md) |
| `circmean` | Mapped | [`circmean`](astrobaryon-stats-tests.md) |
| `circmoment` | Mapped | [`circmoment`](astrobaryon-stats-tests.md) |
| `circstd` | Mapped | [`circstd`](astrobaryon-stats-tests.md) |
| `circvar` | Mapped | [`circvar`](astrobaryon-stats-tests.md) |
| `fold_intervals` | Mapped | [`fold_intervals`](astrobaryon-stats-models.md) |
| `freedman_bin_width` | Mapped | [`freedman_bin_width`](astrobaryon-blocks.md) |
| `gaussian_fwhm_to_sigma` | Mapped | [`gaussian_fwhm_to_sigma`](astrobaryon-stats.md) |
| `gaussian_sigma_to_fwhm` | Mapped | [`gaussian_sigma_to_fwhm`](astrobaryon-stats.md) |
| `histogram` | Mapped | [`histogram`](astrobaryon-blocks.md) |
| `histogram_intervals` | Mapped | [`histogram_intervals`](astrobaryon-stats-models.md) |
| `interval_overlap_length` | Mapped | [`interval_overlap_length`](astrobaryon-stats-models.md) |
| `jackknife_resampling` | Mapped | [`jackknife_resampling`](astrobaryon-stats-tests.md) |
| `jackknife_stats` | Mapped | [`jackknife_stats`](astrobaryon-stats-tests.md) |
| `knuth_bin_width` | Mapped | [`knuth_bin_width`](astrobaryon-blocks.md) |
| `kuiper` | Mapped | [`kuiper`](astrobaryon-stats-tests.md) |
| `kuiper_false_positive_probability` | Mapped | [`kuiper_false_positive_probability`](astrobaryon-stats-tests.md) |
| `kuiper_two` | Mapped | [`kuiper_two`](astrobaryon-stats-tests.md) |
| `mad_std` | Mapped | [`mad_std`](astrobaryon-stats.md) |
| `median_absolute_deviation` | Mapped | [`median_absolute_deviation`](astrobaryon-stats.md) |
| `poisson_conf_interval` | Mapped | [`poisson_conf_interval`](astrobaryon-stats-tests.md) |
| `rayleightest` | Mapped | [`rayleightest`](astrobaryon-stats-tests.md) |
| `scott_bin_width` | Mapped | [`scott_bin_width`](astrobaryon-blocks.md) |
| `sigma_clip` | Mapped | [`sigma_clip`](astrobaryon-stats.md) |
| `sigma_clipped_stats` | Mapped | [`sigma_clipped_stats`](astrobaryon-stats.md) |
| `signal_to_noise_oir_ccd` | Mapped | [`signal_to_noise_oir_ccd`](astrobaryon-stats-models.md) |
| `vonmisesmle` | Mapped | [`vonmisesmle`](astrobaryon-stats-tests.md) |
| `vtest` | Mapped | [`vtest`](astrobaryon-stats-tests.md) |

## `astropy.time`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `AstropyDatetimeLeapSecondWarning` | Mapped | [`AstropyDatetimeLeapSecondWarning`](astrobaryon-time.md) |
| `OperandTypeError` | Not provided | An error class: adding what cannot be added, such as two times, is a compile error ([For AstroPy users](astrobaryon-time.md#for-astropy-users)) |
| `STANDARD_TIME_SCALES` | Not provided | A list of names, which a module's constant cannot hold: [Time](astrobaryon-time.md) lists the scales and formats, and a wrong name raises `ValueError` |
| `ScaleValueError` | Not provided | An error class: a function that raises `ValueError` today cannot raise another without breaking programs that catch it, which 1.0.0 promises not to do; catch `ValueError` |
| `TIME_DELTA_FORMATS` | Not provided | A list of names, which a module's constant cannot hold: [Time](astrobaryon-time.md) lists the scales and formats, and a wrong name raises `ValueError` |
| `TIME_DELTA_SCALES` | Not provided | A list of names, which a module's constant cannot hold: [Time](astrobaryon-time.md) lists the scales and formats, and a wrong name raises `ValueError` |
| `TIME_FORMATS` | Not provided | A list of names, which a module's constant cannot hold: [Time](astrobaryon-time.md) lists the scales and formats, and a wrong name raises `ValueError` |
| `TIME_SCALES` | Not provided | A list of names, which a module's constant cannot hold: [Time](astrobaryon-time.md) lists the scales and formats, and a wrong name raises `ValueError` |
| `Time` | Mapped | [`Time`](astrobaryon-time.md) |
| `TimeBase` | Not provided | A base class: Baryon has no class inheritance, so each format is its own struct: `Time` takes a format by name |
| `TimeBesselianEpoch` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeBesselianEpochString` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeCxcSec` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeDatetime` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeDatetime64` | Not provided | A format class, of a type Baryon does not have, NumPy's `datetime64`: use `format="isot"` ([Time](astrobaryon-time.md)) |
| `TimeDecimalYear` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeDelta` | Mapped | [`TimeDelta`](astrobaryon-time.md) |
| `TimeDeltaDatetime` | Not provided | A format class: `TimeDelta` takes a `timedelta`, and `d.datetime` gives one, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeDeltaFormat` | Not provided | A base class: Baryon has no class inheritance, so each format is its own struct: `Time` takes a format by name |
| `TimeDeltaJD` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeDeltaMissingUnitWarning` | Not provided | A warning class: nothing here gives it |
| `TimeDeltaNumeric` | Not provided | A base class: Baryon has no class inheritance, so each format is its own struct: `Time` takes a format by name |
| `TimeDeltaQuantityString` | Not provided | A format class: `TimeDelta` takes the text, `TimeDelta("1d 3hr")`, and `d.quantity_str` gives it, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeDeltaSec` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeEpochDate` | Not provided | A base class: Baryon has no class inheritance, so each format is its own struct: `Time` takes a format by name |
| `TimeEpochDateString` | Not provided | A base class: Baryon has no class inheritance, so each format is its own struct: `Time` takes a format by name |
| `TimeFITS` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeFormat` | Not provided | A base class: Baryon has no class inheritance, so each format is its own struct: `Time` takes a format by name |
| `TimeFromEpoch` | Not provided | A base class: Baryon has no class inheritance, so each format is its own struct: `Time` takes a format by name |
| `TimeGPS` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeGalexSec` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeISO` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeISOT` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeInfo` | Not provided | The `info` attribute of AstroPy's mixin columns: tables of times are roadmap 4.2.6 |
| `TimeInfoBase` | Not provided | The `info` attribute of AstroPy's mixin columns: tables of times are roadmap 4.2.6 |
| `TimeJD` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeJulianEpoch` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeJulianEpochString` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeMJD` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeNumeric` | Not provided | A base class: Baryon has no class inheritance, so each format is its own struct: `Time` takes a format by name |
| `TimePlotDate` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeString` | Not provided | A base class: Baryon has no class inheritance, so each format is its own struct: `Time` takes a format by name |
| `TimeUnique` | Not provided | A base class: Baryon has no class inheritance, so each format is its own struct: `Time` takes a format by name |
| `TimeUnix` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeUnixTai` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeYMDHMS` | Not provided | A format class: `t.ymdhms` gives the numbers, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeYearDayTime` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimezoneInfo` | Not provided | A fixed distance from UTC is `timezone(timedelta(hours=-7))` of the [`datetime`](datetime.md) module, which `t.to_datetime` takes |
| `update_leap_seconds` | Not provided | A download: AstroBaryon reads its tables offline, from the bundled files or files the settings name ([Settings](astrobaryon-settings.md)) |

## `astropy.timeseries`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `BasePeriodogram` | Not provided | A base class: Baryon has no class inheritance, so each periodogram is its own struct |
| `BaseTimeSeries` | Not provided | A base class: Baryon has no class inheritance, so a time series is a `DataFrame` with a `Time` column |
| `BinnedTimeSeries` | Mapped | A `DataFrame` with [columns of bins](astrobaryon-timeseries.md#making-and-saving-a-series), as `aggregate_downsample` gives them |
| `BoxLeastSquares` | Mapped | [`BoxLeastSquares`](astrobaryon-bls.md) |
| `BoxLeastSquaresResults` | Mapped | [`BoxLeastSquaresResults`](astrobaryon-bls.md) |
| `LombScargleMultiband` | Mapped | [`LombScargleMultiband`](astrobaryon-lombscargle.md#several-filters) |
| `TimeSeries` | Mapped | A `DataFrame` with a column of times, and [`TimeSeries.read`](astrobaryon-timeseries.md#timeseriesread) |
| `aggregate_downsample` | Mapped | [`aggregate_downsample`](astrobaryon-timeseries.md) |
| `autocheck_required_columns` | Not provided | The inner check of `BaseTimeSeries`: a frame's columns are checked when the program is compiled |
| `available_methods` | Not provided | An internal function of the periodograms: `LombScargle(method=...)` and `BoxLeastSquares` choose them ([Lomb-Scargle](astrobaryon-lombscargle.md), [BLS](astrobaryon-bls.md)) |
| `bls_fast` | Not provided | An internal function of the periodograms: `LombScargle(method=...)` and `BoxLeastSquares` choose them ([Lomb-Scargle](astrobaryon-lombscargle.md), [BLS](astrobaryon-bls.md)) |
| `bls_slow` | Not provided | An internal function of the periodograms: `LombScargle(method=...)` and `BoxLeastSquares` choose them ([Lomb-Scargle](astrobaryon-lombscargle.md), [BLS](astrobaryon-bls.md)) |
| `construct_regularization` | Not provided | An internal function of the periodograms: `LombScargleMultiband` calls it ([Several filters](astrobaryon-lombscargle.md#several-filters)) |
| `design_matrix` | Not provided | An internal function of the periodograms: `LombScargle(method=...)` and `BoxLeastSquares` choose them ([Lomb-Scargle](astrobaryon-lombscargle.md), [BLS](astrobaryon-bls.md)) |
| `kepler_fits_reader` | Mapped | [`TimeSeries.read`](astrobaryon-timeseries.md#timeseriesread), which AstroPy says to call instead |
| `lombscargle` | Not provided | An internal function of the periodograms: `LombScargle(method=...)` and `BoxLeastSquares` choose them ([Lomb-Scargle](astrobaryon-lombscargle.md), [BLS](astrobaryon-bls.md)) |
| `lombscargle_mbfast` | Not provided | An internal function of the periodograms: `LombScargleMultiband` calls it ([Several filters](astrobaryon-lombscargle.md#several-filters)) |
| `lombscargle_mbflex` | Not provided | An internal function of the periodograms: `LombScargleMultiband` calls it ([Several filters](astrobaryon-lombscargle.md#several-filters)) |
| `lombscargle_multiband` | Not provided | An internal function of the periodograms: `LombScargleMultiband` calls it ([Several filters](astrobaryon-lombscargle.md#several-filters)) |
| `periodic_fit` | Not provided | An internal function of the periodograms: `LombScargle(method=...)` and `BoxLeastSquares` choose them ([Lomb-Scargle](astrobaryon-lombscargle.md), [BLS](astrobaryon-bls.md)) |

## `astropy.units`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `Base` | Not provided | A class of AstroPy's run-time units: Baryon's units are part of a number's type, checked when the program is compiled ([Units](units.md)) |
| `CDS` | Not provided | A unit's text format, taken by name, as `unit.to_string("latex")`: the class adds nothing. Built are `"generic"`, `"console"`, `"unicode"`, `"latex"`, `"latex_inline"`, `"fits"` and `"vounit"` ([Functions of quantities](quantity-functions.md)) |
| `CompositeUnit` | Not provided | A class of AstroPy's run-time units: Baryon's units are part of a number's type, checked when the program is compiled ([Units](units.md)) |
| `Console` | Not provided | A unit's text format, taken by name, as `unit.to_string("latex")`: the class adds nothing. Built are `"generic"`, `"console"`, `"unicode"`, `"latex"`, `"latex_inline"`, `"fits"` and `"vounit"` ([Functions of quantities](quantity-functions.md)) |
| `Decibel` | Coming | Roadmap 4.2.3: logarithmic quantities; `u.mag`, `u.dex` and `u.dB` are plain units meanwhile ([Magnitudes](astrobaryon-units.md#magnitudes)) |
| `DecibelUnit` | Coming | Roadmap 4.2.3: logarithmic quantities; `u.mag`, `u.dex` and `u.dB` are plain units meanwhile ([Magnitudes](astrobaryon-units.md#magnitudes)) |
| `Dex` | Coming | Roadmap 4.2.3: logarithmic quantities; `u.mag`, `u.dex` and `u.dB` are plain units meanwhile ([Magnitudes](astrobaryon-units.md#magnitudes)) |
| `DexUnit` | Coming | Roadmap 4.2.3: logarithmic quantities; `u.mag`, `u.dex` and `u.dB` are plain units meanwhile ([Magnitudes](astrobaryon-units.md#magnitudes)) |
| `Equivalency` | Not provided | The class of what `u.spectral()` and its kin give: here `u.Equivalencies`, which `+` joins as AstroPy's lists join ([Equivalencies](astrobaryon-units.md#equivalencies)) |
| `FITS` | Not provided | A unit's text format, taken by name, as `unit.to_string("latex")`: the class adds nothing. Built are `"generic"`, `"console"`, `"unicode"`, `"latex"`, `"latex_inline"`, `"fits"` and `"vounit"` ([Functions of quantities](quantity-functions.md)) |
| `FunctionQuantity` | Not provided | A class of AstroPy's run-time units: Baryon's units are part of a number's type, checked when the program is compiled ([Units](units.md)) |
| `FunctionUnitBase` | Not provided | A class of AstroPy's run-time units: Baryon's units are part of a number's type, checked when the program is compiled ([Units](units.md)) |
| `Generic` | Not provided | A unit's text format, taken by name, as `unit.to_string("latex")`: the class adds nothing. Built are `"generic"`, `"console"`, `"unicode"`, `"latex"`, `"latex_inline"`, `"fits"` and `"vounit"` ([Functions of quantities](quantity-functions.md)) |
| `IrreducibleUnit` | Not provided | A class of AstroPy's run-time units: Baryon's units are part of a number's type, checked when the program is compiled ([Units](units.md)) |
| `Latex` | Not provided | A unit's text format, taken by name, as `unit.to_string("latex")`: the class adds nothing. Built are `"generic"`, `"console"`, `"unicode"`, `"latex"`, `"latex_inline"`, `"fits"` and `"vounit"` ([Functions of quantities](quantity-functions.md)) |
| `LatexInline` | Not provided | A unit's text format, taken by name, as `unit.to_string("latex")`: the class adds nothing. Built are `"generic"`, `"console"`, `"unicode"`, `"latex"`, `"latex_inline"`, `"fits"` and `"vounit"` ([Functions of quantities](quantity-functions.md)) |
| `LogQuantity` | Coming | Roadmap 4.2.3: logarithmic quantities; `u.mag`, `u.dex` and `u.dB` are plain units meanwhile ([Magnitudes](astrobaryon-units.md#magnitudes)) |
| `LogUnit` | Coming | Roadmap 4.2.3: logarithmic quantities; `u.mag`, `u.dex` and `u.dB` are plain units meanwhile ([Magnitudes](astrobaryon-units.md#magnitudes)) |
| `MagUnit` | Coming | Roadmap 4.2.3: logarithmic quantities; `u.mag`, `u.dex` and `u.dB` are plain units meanwhile ([Magnitudes](astrobaryon-units.md#magnitudes)) |
| `Magnitude` | Coming | Roadmap 4.2.3: logarithmic quantities; `u.mag`, `u.dex` and `u.dB` are plain units meanwhile ([Magnitudes](astrobaryon-units.md#magnitudes)) |
| `NamedUnit` | Not provided | A class of AstroPy's run-time units: Baryon's units are part of a number's type, checked when the program is compiled ([Units](units.md)) |
| `OGIP` | Not provided | A unit's text format, taken by name, as `unit.to_string("latex")`: the class adds nothing. Built are `"generic"`, `"console"`, `"unicode"`, `"latex"`, `"latex_inline"`, `"fits"` and `"vounit"` ([Functions of quantities](quantity-functions.md)) |
| `PrefixUnit` | Not provided | A class of AstroPy's run-time units: Baryon's units are part of a number's type, checked when the program is compiled ([Units](units.md)) |
| `Quantity` | Mapped | [`Quantity`](units.md) |
| `QuantityInfo` | Not provided | The `info` attribute of AstroPy's mixin columns: tables of quantities are roadmap 4.2.6 |
| `QuantityInfoBase` | Not provided | The `info` attribute of AstroPy's mixin columns: tables of quantities are roadmap 4.2.6 |
| `QuantityLike` | Not provided | A type alias for annotations: a Baryon annotation names `Quantity[u.km]` |
| `SpecificTypeQuantity` | Not provided | A class of AstroPy's run-time units: Baryon's units are part of a number's type, checked when the program is compiled ([Units](units.md)) |
| `StructuredUnit` | Not provided | It makes units while the program runs, and every unit is known when the program is compiled |
| `UFUNC_HELPERS` | Not provided | NumPy ufunc machinery: Baryon's maths functions take quantities directly |
| `UNSUPPORTED_UFUNCS` | Not provided | NumPy ufunc machinery: Baryon's maths functions take quantities directly |
| `Unicode` | Not provided | A unit's text format, taken by name, as `unit.to_string("latex")`: the class adds nothing. Built are `"generic"`, `"console"`, `"unicode"`, `"latex"`, `"latex_inline"`, `"fits"` and `"vounit"` ([Functions of quantities](quantity-functions.md)) |
| `Unit` | Mapped | [`u.Unit("km / s")`](units.md#units-written-as-text), for text written in the program; text the running program finds is roadmap 4.2.3 |
| `UnitBase` | Not provided | A class of AstroPy's run-time units: Baryon's units are part of a number's type, checked when the program is compiled ([Units](units.md)) |
| `UnitConversionError` | Mapped | [`UnitConversionError`](astrobaryon-units.md#equivalencies), raised by a conversion with `equivalencies=`; elsewhere a mismatched unit is a compile error |
| `UnitLike` | Not provided | A type alias for annotations: a Baryon annotation names `Quantity[u.km]` |
| `UnitParserWarning` | Not provided | A warning class: nothing here gives it |
| `UnitPower` | Not provided | A type alias for annotations: a Baryon annotation names `Quantity[u.km]` |
| `UnitPowerLike` | Not provided | A type alias for annotations: a Baryon annotation names `Quantity[u.km]` |
| `UnitPrefix` | Not provided | It makes units while the program runs, and every unit is known when the program is compiled |
| `UnitScale` | Not provided | A type alias for annotations: a Baryon annotation names `Quantity[u.km]` |
| `UnitScaleError` | Not provided | A mismatched unit is a compile error ([Units](units.md)) |
| `UnitScaleLike` | Not provided | A type alias for annotations: a Baryon annotation names `Quantity[u.km]` |
| `UnitTypeError` | Not provided | A mismatched unit is a compile error ([Units](units.md)) |
| `UnitsError` | Not provided | A mismatched unit is a compile error ([Units](units.md)) |
| `UnitsWarning` | Not provided | A warning class: nothing here gives it |
| `UnrecognizedUnit` | Not provided | A class of AstroPy's run-time units: Baryon's units are part of a number's type, checked when the program is compiled ([Units](units.md)) |
| `VOUnit` | Not provided | A unit's text format, taken by name, as `unit.to_string("latex")`: the class adds nothing. Built are `"generic"`, `"console"`, `"unicode"`, `"latex"`, `"latex_inline"`, `"fits"` and `"vounit"` ([Functions of quantities](quantity-functions.md)) |
| `add_enabled_aliases` | Not provided | The run-time unit registry: every unit is known when the program is compiled |
| `add_enabled_equivalencies` | Not provided | It changes every conversion of a running program, and units are checked when the program is compiled: give the call its own [`equivalencies=`](astrobaryon-units.md#equivalencies) |
| `add_enabled_units` | Not provided | The run-time unit registry: every unit is known when the program is compiled |
| `allclose` | Mapped | [`allclose`](astrobaryon-units.md#comparing-within-a-tolerance) |
| `beam_angular_area` | Mapped | [`u.beam_angular_area`](astrobaryon-units.md#scales-of-a-telescope-and-constants) |
| `brightness_temperature` | Mapped | [`brightness_temperature`](astrobaryon-units.md#equivalencies) |
| `can_have_arbitrary_unit` | Not provided | NumPy ufunc machinery: Baryon's maths functions take quantities directly |
| `check_output` | Not provided | NumPy ufunc machinery: Baryon's maths functions take quantities directly |
| `converters_and_unit` | Not provided | NumPy ufunc machinery: Baryon's maths functions take quantities directly |
| `def_unit` | Mapped | [`def_unit`](units.md) |
| `dimensionless_angles` | Mapped | [`dimensionless_angles`](astrobaryon-units.md#equivalencies) |
| `dimensionless_unscaled` | Mapped | [`dimensionless_unscaled`](astrobaryon-units.md) |
| `doppler_optical` | Mapped | [`doppler_optical`](astrobaryon-units.md#equivalencies) |
| `doppler_radio` | Mapped | [`doppler_radio`](astrobaryon-units.md#equivalencies) |
| `doppler_redshift` | Mapped | [`u.doppler_redshift`](astrobaryon-units.md#scales-of-a-telescope-and-constants) |
| `doppler_relativistic` | Mapped | [`doppler_relativistic`](astrobaryon-units.md#equivalencies) |
| `enable` | Not provided | The run-time unit registry: every unit is known when the program is compiled |
| `get_current_unit_registry` | Not provided | The run-time unit registry: every unit is known when the program is compiled |
| `get_format` | Not provided | A unit's text format, taken by name, as `unit.to_string("latex")`: the class adds nothing. Built are `"generic"`, `"console"`, `"unicode"`, `"latex"`, `"latex_inline"`, `"fits"` and `"vounit"` ([Functions of quantities](quantity-functions.md)) |
| `isclose` | Mapped | [`isclose`](astrobaryon-units.md#comparing-within-a-tolerance) |
| `logarithmic` | Mapped | [`u.logarithmic`](astrobaryon-units.md#scales-of-a-telescope-and-constants) |
| `magnetic_flux_field` | Mapped | [`u.magnetic_flux_field`](astrobaryon-units.md#scales-of-a-telescope-and-constants) |
| `mass_energy` | Mapped | [`mass_energy`](astrobaryon-units.md#equivalencies) |
| `molar_mass_amu` | Mapped | [`u.molar_mass_amu`](astrobaryon-units.md#scales-of-a-telescope-and-constants) |
| `one` | Mapped | [`one`](astrobaryon-units.md) |
| `parallax` | Mapped | [`parallax`](astrobaryon-units.md#equivalencies) |
| `pixel_scale` | Mapped | [`u.pixel_scale`](astrobaryon-units.md#scales-of-a-telescope-and-constants) |
| `plate_scale` | Mapped | [`u.plate_scale`](astrobaryon-units.md#scales-of-a-telescope-and-constants) |
| `quantity_input` | Not provided | A decorator that checks units at run time: a parameter's type, `Quantity[u.m]`, checks them when the program is compiled |
| `set_enabled_aliases` | Not provided | The run-time unit registry: every unit is known when the program is compiled |
| `set_enabled_equivalencies` | Not provided | It changes every conversion of a running program, and units are checked when the program is compiled: give the call its own [`equivalencies=`](astrobaryon-units.md#equivalencies) |
| `set_enabled_units` | Not provided | The run-time unit registry: every unit is known when the program is compiled |
| `spectral` | Mapped | [`spectral`](astrobaryon-units.md#equivalencies) |
| `spectral_density` | Mapped | [`spectral_density`](astrobaryon-units.md#equivalencies) |
| `temperature` | Mapped | [`temperature`](astrobaryon-units.md#equivalencies) |
| `temperature_energy` | Mapped | [`temperature_energy`](astrobaryon-units.md#equivalencies) |
| `thermodynamic_temperature` | Mapped | [`u.thermodynamic_temperature`](astrobaryon-units.md#scales-of-a-telescope-and-constants) |
| `zero_point_flux` | Mapped | [`u.zero_point_flux`](astrobaryon-units.md#scales-of-a-telescope-and-constants) |

## `astropy.utils.iers`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `Conf` | Not provided | Downloads and their settings: AstroBaryon reads its tables offline, from the bundled file or the file the settings name ([Settings](astrobaryon-settings.md)) |
| `FROM_IERS_A` | Mapped | [`FROM_IERS_A`](earth-orientation.md#how-a-value-is-found) |
| `FROM_IERS_A_PREDICTION` | Mapped | [`FROM_IERS_A_PREDICTION`](earth-orientation.md#how-a-value-is-found) |
| `FROM_IERS_B` | Mapped | [`FROM_IERS_B`](earth-orientation.md#how-a-value-is-found) |
| `IERS` | Not provided | A base class: Baryon has no class inheritance, so each table is its own struct; `IERS_A` reads the table |
| `IERSDegradedAccuracyWarning` | Mapped | [`IERSDegradedAccuracyWarning`](earth-orientation.md) |
| `IERSRangeError` | Mapped | [`IERSRangeError`](time.md) |
| `IERSStaleWarning` | Not provided | A warning class: nothing here gives it |
| `IERSWarning` | Not provided | A warning class: nothing here gives it |
| `IERS_A` | Mapped | [`IERS_A`](time.md) |
| `IERS_A_FILE` | Not provided | The bundled file's name: `bundled_date` and the settings file's `iers_file` say which table is read |
| `IERS_A_README` | Not provided | The bundled file's name: `bundled_date` and the settings file's `iers_file` say which table is read |
| `IERS_A_URL` | Not provided | Downloads and their settings: AstroBaryon reads its tables offline, from the bundled file or the file the settings name ([Settings](astrobaryon-settings.md)) |
| `IERS_A_URL_MIRROR` | Not provided | Downloads and their settings: AstroBaryon reads its tables offline, from the bundled file or the file the settings name ([Settings](astrobaryon-settings.md)) |
| `IERS_Auto` | Not provided | Downloads and their settings: AstroBaryon reads its tables offline, from the bundled file or the file the settings name ([Settings](astrobaryon-settings.md)) |
| `IERS_B` | Mapped | [`IERS_B`](earth-orientation.md#dates-before-1973-and-final-values) |
| `IERS_B_FILE` | Not provided | The bundled file's name: the release carries no such file, and `IERS_B.read(path)` takes a downloaded one |
| `IERS_B_README` | Not provided | The bundled file's name: the release carries no such file, and `IERS_B.read(path)` takes a downloaded one |
| `IERS_B_URL` | Not provided | Downloads and their settings: AstroBaryon reads its tables offline, from the bundled file or the file the settings name ([Settings](astrobaryon-settings.md)) |
| `IERS_LEAP_SECOND_FILE` | Not provided | The table of leap seconds is built in, so there is no file to choose ([Earth orientation data](earth-orientation.md)) |
| `IERS_LEAP_SECOND_URL` | Not provided | Downloads and their settings: AstroBaryon reads its tables offline, from the bundled file or the file the settings name ([Settings](astrobaryon-settings.md)) |
| `IETF_LEAP_SECOND_URL` | Not provided | Downloads and their settings: AstroBaryon reads its tables offline, from the bundled file or the file the settings name ([Settings](astrobaryon-settings.md)) |
| `LeapSeconds` | Not provided | The table of leap seconds is built in, so there is no file to choose ([Earth orientation data](earth-orientation.md)) |
| `TIME_BEFORE_IERS_RANGE` | Mapped | [`TIME_BEFORE_IERS_RANGE`](earth-orientation.md#how-a-value-is-found) |
| `TIME_BEYOND_IERS_RANGE` | Mapped | [`TIME_BEYOND_IERS_RANGE`](earth-orientation.md#how-a-value-is-found) |
| `conf` | Not provided | Downloads and their settings: AstroBaryon reads its tables offline, from the bundled file or the file the settings name ([Settings](astrobaryon-settings.md)) |
| `earth_orientation_table` | Mapped | [`earth_orientation_table`](time.md) |

## `astropy.visualization`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `AsinhMapping` | Mapped | [`AsinhMapping`](astrobaryon-visualization.md#colour-images) |
| `AsinhStretch` | Mapped | [`AsinhStretch`](astrobaryon-visualization.md) |
| `AsinhZScaleMapping` | Mapped | [`AsinhZScaleMapping`](astrobaryon-visualization.md#colour-images) |
| `AsymmetricPercentileInterval` | Mapped | [`AsymmetricPercentileInterval`](astrobaryon-visualization.md) |
| `BaseFrame` | Not provided | A base class: Baryon has no class inheritance, so each stretch, interval or frame is its own struct |
| `BaseInterval` | Not provided | A base class: Baryon has no class inheritance, so each stretch, interval or frame is its own struct |
| `BaseStretch` | Not provided | A base class: Baryon has no class inheritance, so each stretch, interval or frame is its own struct |
| `BaseTransform` | Not provided | A base class: Baryon has no class inheritance, so each stretch, interval or frame is its own struct |
| `CompositeStretch` | Mapped | [`CompositeStretch`](astrobaryon-visualization.md) |
| `CompositeTransform` | Mapped | [`CompositeTransform`](astrobaryon-visualization.md) |
| `ContrastBiasStretch` | Mapped | [`ContrastBiasStretch`](astrobaryon-visualization.md) |
| `CoordinateHelper` | Mapped | [`CoordinateHelper`](astrobaryon-sky-axes.md#the-two-coordinates), an element of `ax.coords` |
| `CoordinateTransform` | Not provided | An inner part of its Matplotlib plots: the [sky axes](astrobaryon-sky-axes.md) draw without it |
| `CurvedTransform` | Not provided | An inner part of its Matplotlib plots: the [sky axes](astrobaryon-sky-axes.md) draw without it |
| `EllipticalFrame` | Mapped | [`EllipticalFrame`](astrobaryon-sky-axes.md#maps-of-the-whole-sky) |
| `HistEqStretch` | Mapped | [`HistEqStretch`](astrobaryon-visualization.md) |
| `ImageNormalize` | Mapped | [`ImageNormalize`](astrobaryon-visualization.md) |
| `LinearMapping` | Mapped | [`LinearMapping`](astrobaryon-visualization.md#colour-images) |
| `LinearStretch` | Mapped | [`LinearStretch`](astrobaryon-visualization.md) |
| `LogStretch` | Mapped | [`LogStretch`](astrobaryon-visualization.md) |
| `LuptonAsinhStretch` | Mapped | [`LuptonAsinhStretch`](astrobaryon-visualization.md#colour-images) |
| `LuptonAsinhZscaleStretch` | Mapped | [`LuptonAsinhZscaleStretch`](astrobaryon-visualization.md#colour-images) |
| `ManualInterval` | Mapped | [`ManualInterval`](astrobaryon-visualization.md) |
| `Mapping` | Not provided | A base class: Baryon has no class inheritance, so `LinearMapping` and `AsinhMapping` are each their own struct |
| `MinMaxInterval` | Mapped | [`MinMaxInterval`](astrobaryon-visualization.md) |
| `MplQuantityConverter` | Not provided | Matplotlib settings: Baryon's plots are its own, not Matplotlib |
| `PercentileInterval` | Mapped | [`PercentileInterval`](astrobaryon-visualization.md) |
| `Pixel2WorldTransform` | Not provided | An inner part of its Matplotlib plots: the [sky axes](astrobaryon-sky-axes.md) draw without it |
| `PowerDistStretch` | Mapped | [`PowerDistStretch`](astrobaryon-visualization.md) |
| `PowerStretch` | Mapped | [`PowerStretch`](astrobaryon-visualization.md) |
| `Quadrangle` | Mapped | [`Quadrangle`](astrobaryon-sky-axes.md#circles-fields-the-beam-and-a-scale-bar) |
| `RectangularFrame` | Mapped | [`RectangularFrame`](astrobaryon-sky-axes.md#maps-of-the-whole-sky) |
| `RectangularFrame1D` | Mapped | [`RectangularFrame1D`](astrobaryon-sky-axes.md#a-spectrum) |
| `SimpleNorm` | Mapped | [`SimpleNorm`](astrobaryon-visualization.md) |
| `SinhStretch` | Mapped | [`SinhStretch`](astrobaryon-visualization.md) |
| `SphericalCircle` | Mapped | [`SphericalCircle`](astrobaryon-sky-axes.md#circles-fields-the-beam-and-a-scale-bar) |
| `Spine` | Not provided | An inner part of its Matplotlib plots: the [sky axes](astrobaryon-sky-axes.md) draw without it |
| `SqrtStretch` | Mapped | [`SqrtStretch`](astrobaryon-visualization.md) |
| `SquaredStretch` | Mapped | [`SquaredStretch`](astrobaryon-visualization.md) |
| `SymmetricInterval` | Mapped | [`SymmetricInterval`](astrobaryon-visualization.md) |
| `WCSAxes` | Mapped | [`WCSAxes`](astrobaryon-sky-axes.md), of `astrobaryon.visualization.wcsaxes` |
| `WCSAxesSubplot` | Not provided | AstroPy's older name for `WCSAxes`; [`WCSAxes`](astrobaryon-sky-axes.md) is the one here |
| `WCSPixel2WorldTransform` | Mapped | [`WCSPixel2WorldTransform`](astrobaryon-sky-axes.md#circles-fields-the-beam-and-a-scale-bar) |
| `WCSWorld2PixelTransform` | Mapped | [`WCSWorld2PixelTransform`](astrobaryon-sky-axes.md#circles-fields-the-beam-and-a-scale-bar) |
| `World2PixelTransform` | Not provided | An inner part of its Matplotlib plots: the [sky axes](astrobaryon-sky-axes.md) draw without it |
| `ZScaleInterval` | Mapped | [`ZScaleInterval`](astrobaryon-visualization.md) |
| `add_beam` | Mapped | [`add_beam`](astrobaryon-sky-axes.md#circles-fields-the-beam-and-a-scale-bar) |
| `add_scalebar` | Mapped | [`add_scalebar`](astrobaryon-sky-axes.md#circles-fields-the-beam-and-a-scale-bar) |
| `astropy_mpl_style` | Not provided | Matplotlib settings: Baryon's plots are its own, not Matplotlib |
| `astropy_mpl_style_1` | Not provided | Matplotlib settings: Baryon's plots are its own, not Matplotlib |
| `auto_assign_coord_positions` | Not provided | An inner part of its Matplotlib plots: the [sky axes](astrobaryon-sky-axes.md) draw without it |
| `custom_ucd_coord_meta_mapping` | Not provided | An inner part of its Matplotlib plots: the [sky axes](astrobaryon-sky-axes.md) draw without it |
| `fits2bitmap` | Not provided | A command-line script |
| `hist` | Mapped | [`hist`](astrobaryon-visualization.md#histograms) |
| `imshow_norm` | Mapped | [`imshow_norm`](astrobaryon-visualization.md) |
| `imshow_simple_norm` | Mapped | [`imshow_simple_norm`](astrobaryon-visualization.md) |
| `main` | Not provided | A command-line script |
| `make_lupton_rgb` | Mapped | [`make_lupton_rgb`](astrobaryon-visualization.md#colour-images) |
| `make_rgb` | Mapped | [`make_rgb`](astrobaryon-visualization.md#colour-images) |
| `quantity_support` | Not provided | Matplotlib settings: Baryon's plots are its own, not Matplotlib |
| `select_step_degree` | Mapped | [`select_step_degree`](astrobaryon-sky-axes.md#for-astropy-users), of `astrobaryon.visualization.wcsaxes.utils` |
| `select_step_hour` | Mapped | [`select_step_hour`](astrobaryon-sky-axes.md#for-astropy-users), of `astrobaryon.visualization.wcsaxes.utils` |
| `select_step_scalar` | Mapped | [`select_step_scalar`](astrobaryon-sky-axes.md#for-astropy-users), of `astrobaryon.visualization.wcsaxes.utils` |
| `simple_norm` | Mapped | [`simple_norm`](astrobaryon-visualization.md) |
| `time_support` | Not provided | Matplotlib settings: Baryon's plots are its own, not Matplotlib |
| `transform_contour_set_inplace` | Not provided | An inner part of its Matplotlib plots: the [sky axes](astrobaryon-sky-axes.md) draw without it |
| `transform_coord_meta_from_wcs` | Not provided | An inner part of its Matplotlib plots: the [sky axes](astrobaryon-sky-axes.md) draw without it |

## `astropy.wcs`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `Auxprm` | Mapped | [`Auxprm`](astrobaryon-wcs.md#the-observer-and-the-projection): `w.wcs.aux`, the size of the Sun or a planet and the observer's place |
| `BaseHighLevelWCS` | Not provided | A base class: Baryon has no class inheritance, so each WCS is its own struct: `WCS` has the shared API's methods itself |
| `BaseLowLevelWCS` | Not provided | A base class: Baryon has no class inheritance, so each WCS is its own struct: `WCS` has the shared API's methods itself |
| `Celprm` | Mapped | [`Celprm`](astrobaryon-wcs.md#the-observer-and-the-projection): `w.wcs.cel`, how the map lies on the sky; without `offset` |
| `DistortionLookupTable` | Mapped | [Lookup tables](astrobaryon-wcs.md#lookup-tables) |
| `FITSFixedWarning` | Not provided | A warning class: nothing here gives it |
| `FITSWCSAPIMixin` | Not provided | A base class: Baryon has no class inheritance, so each WCS is its own struct: `WCS` has the shared API's methods itself |
| `HighLevelWCSMixin` | Not provided | A base class: Baryon has no class inheritance, so each WCS is its own struct: `WCS` has the shared API's methods itself |
| `HighLevelWCSWrapper` | Coming | Roadmap 3.32: the shared WCS API's wrappers and slicing |
| `InconsistentAxisTypesError` | Not provided | An error class: a function that raises `ValueError` today cannot raise another without breaking programs that catch it, which 1.0.0 promises not to do; catch `ValueError`, whose message says what is wrong |
| `InvalidCoordinateError` | Not provided | An error class: a function that raises `ValueError` today cannot raise another without breaking programs that catch it, which 1.0.0 promises not to do; catch `ValueError`, whose message says what is wrong |
| `InvalidPrjParametersError` | Not provided | An error class: a function that raises `ValueError` today cannot raise another without breaking programs that catch it, which 1.0.0 promises not to do; catch `ValueError`, whose message says what is wrong |
| `InvalidSubimageSpecificationError` | Not provided | An error class: a function that raises `ValueError` today cannot raise another without breaking programs that catch it, which 1.0.0 promises not to do; catch `ValueError`, whose message says what is wrong |
| `InvalidTabularParametersError` | Not provided | An error class: a function that raises `ValueError` today cannot raise another without breaking programs that catch it, which 1.0.0 promises not to do; catch `ValueError`, whose message says what is wrong |
| `InvalidTransformError` | Not provided | An error class: a function that raises `ValueError` today cannot raise another without breaking programs that catch it, which 1.0.0 promises not to do; catch `ValueError`, whose message says what is wrong |
| `NoConvergence` | Mapped | [`NoConvergence`](astrobaryon-wcs.md) |
| `NoSolutionError` | Not provided | An error class: a function that raises `ValueError` today cannot raise another without breaking programs that catch it, which 1.0.0 promises not to do; catch `ValueError`, whose message says what is wrong |
| `NoWcsKeywordsFoundError` | Not provided | An error class: a function that raises `ValueError` today cannot raise another without breaking programs that catch it, which 1.0.0 promises not to do; catch `ValueError`, whose message says what is wrong |
| `NonseparableSubimageCoordinateSystemError` | Not provided | An error class: a function that raises `ValueError` today cannot raise another without breaking programs that catch it, which 1.0.0 promises not to do; catch `ValueError`, whose message says what is wrong |
| `ORIGIN` | Not provided | Docstring templates AstroPy uses to write its own documentation |
| `PRJ_CODES` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `PRJ_CONIC` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `PRJ_CONVENTIONAL` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `PRJ_CYLINDRICAL` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `PRJ_HEALPIX` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `PRJ_POLYCONIC` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `PRJ_PSEUDOCYLINDRICAL` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `PRJ_PVN` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `PRJ_QUADCUBE` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `PRJ_ZENITHAL` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `Prjprm` | Mapped | [`Prjprm`](astrobaryon-wcs.md#the-observer-and-the-projection): `w.wcs.cel.prj`, or one projection by itself; without `bounds`, `m`, `n` and `w` |
| `RA_DEC_ORDER` | Not provided | Docstring templates AstroPy uses to write its own documentation |
| `RETURNS` | Not provided | Docstring templates AstroPy uses to write its own documentation |
| `SingularMatrixError` | Not provided | An error class: a function that raises `ValueError` today cannot raise another without breaking programs that catch it, which 1.0.0 promises not to do; catch `ValueError`, whose message says what is wrong |
| `Sip` | Mapped | [`Sip`](astrobaryon-wcs.md) |
| `SlicedFITSWCS` | Mapped | [`cube[0]` and `cube[:, y, x]`](astrobaryon-wcs.md#one-plane-or-one-spectrum) give a `WCS` |
| `SlicedLowLevelWCS` | Mapped | [`cube[0, 10:50, 20:80]`](astrobaryon-wcs.md#one-plane-or-one-spectrum) gives a `WCS` |
| `TWO_OR_MORE_ARGS` | Not provided | Docstring templates AstroPy uses to write its own documentation |
| `Tabprm` | Coming | Roadmap 3.32: the parts of wcslib's structure beyond the celestial slice |
| `WCS` | Mapped | [`WCS`](astrobaryon-wcs.md) |
| `WCSBase` | Not provided | A base class: Baryon has no class inheritance, so each WCS is its own struct: `WCS` has the shared API's methods itself |
| `WCSCOMPARE_ANCILLARY` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSCOMPARE_CRPIX` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSCOMPARE_TILING` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDO_CNAMna` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDO_CRPXna` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDO_DOBSn` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDO_EFMT` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDO_P12` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDO_P13` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDO_P14` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDO_P15` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDO_P16` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDO_P17` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDO_PVn_ma` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDO_TPCn_ka` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDO_WCSNna` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDO_all` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDO_none` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDO_safe` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_ALLIMG` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_AUXIMG` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_BIMGARR` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_CD00i00j` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_CD0i_0ja` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_CNAMn` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_CROTAia` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_DOBSn` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_EPOCHa` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_IMGHEAD` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_LONGKEY` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_PC00i00j` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_PC0i_0ja` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_PIXLIST` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_PROJPn` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_PS0i_0ma` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_PV0i_0ma` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_RADECSYS` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_VELREFa` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_VSOURCE` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_all` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_none` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_reject` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSHDR_strict` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSSUB_CELESTIAL` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSSUB_CUBEFACE` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSSUB_LATITUDE` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSSUB_LONGITUDE` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSSUB_SPECTRAL` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSSUB_STOKES` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WCSSUB_TIME` | Not provided | A wcslib flag: Baryon's `WCS` is written from the WCS papers, not on wcslib, and takes no flags |
| `WcsError` | Not provided | An error class: a function that raises `ValueError` today cannot raise another without breaking programs that catch it, which 1.0.0 promises not to do; catch `ValueError`, whose message says what is wrong |
| `Wcsprm` | Mapped | [`Wcsprm`](astrobaryon-wcs.md) |
| `Wtbarr` | Coming | Roadmap 3.32: the parts of wcslib's structure beyond the celestial slice |
| `add_stokes_axis_to_wcs` | Mapped | [`add_stokes_axis_to_wcs`](astrobaryon-wcs.md#the-other-systems-of-a-header) |
| `celestial_frame_to_wcs` | Mapped | [`celestial_frame_to_wcs`](astrobaryon-wcs.md#one-image-over-another) |
| `custom_ctype_to_ucd_mapping` | Not provided | It changes a table for the whole program; a `WCS` knows AstroPy's own axes and frames |
| `custom_frame_to_wcs_mappings` | Not provided | It changes a table for the whole program; a `WCS` knows AstroPy's own axes and frames |
| `custom_wcs_to_frame_mappings` | Not provided | It changes a table for the whole program; a `WCS` knows AstroPy's own axes and frames |
| `deserialize_class` | Not provided | It makes an object of a class named by a text; in Baryon a class is named in the program |
| `find_all_wcs` | Mapped | [`find_all_wcs`](astrobaryon-wcs.md#the-other-systems-of-a-header) |
| `fit_wcs_from_points` | Mapped | [`fit_wcs_from_points`](astrobaryon-wcs.md#fitting-a-system-to-stars) |
| `high_level_objects_to_values` | Coming | Roadmap 3.32: the shared WCS API's wrappers and slicing |
| `is_proj_plane_distorted` | Mapped | [`is_proj_plane_distorted`](astrobaryon-wcs.md#positions-on-the-sky) |
| `local_partial_pixel_derivatives` | Mapped | [`local_partial_pixel_derivatives`](astrobaryon-wcs.md#positions-on-the-sky) |
| `non_celestial_pixel_scales` | Mapped | [`non_celestial_pixel_scales`](astrobaryon-wcs.md#positions-on-the-sky) |
| `obsgeo_to_frame` | Coming | Roadmap 3.32 |
| `pixel_to_pixel` | Mapped | [`pixel_to_pixel`](astrobaryon-wcs.md#one-image-over-another) |
| `pixel_to_skycoord` | Mapped | [`pixel_to_skycoord`](astrobaryon-wcs.md) |
| `proj_plane_pixel_area` | Mapped | [`proj_plane_pixel_area`](astrobaryon-wcs.md) |
| `proj_plane_pixel_scales` | Mapped | [`proj_plane_pixel_scales`](astrobaryon-wcs.md) |
| `sanitize_slices` | Coming | Roadmap 3.32: the shared WCS API's wrappers and slicing |
| `skycoord_to_pixel` | Mapped | [`skycoord_to_pixel`](astrobaryon-wcs.md) |
| `validate` | Coming | Roadmap 3.32 |
| `validate_physical_types` | Coming | Roadmap 3.32: the shared WCS API's wrappers and slicing |
| `values_to_high_level_objects` | Coming | Roadmap 3.32: the shared WCS API's wrappers and slicing |
| `wcs_info_str` | Mapped | [`wcs_info_str`](astrobaryon-wcs.md#the-other-systems-of-a-header) |
| `wcs_to_celestial_frame` | Coming | Roadmap 3.32: the class of the frame would depend on the header; `w.pixel_to_world` gives positions in it |
