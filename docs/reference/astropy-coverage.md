# AstroPy coverage

Every public name of the AstroPy 8.0.3 subpackages AstroBaryon has started, and what Baryon has
for it. This is the coverage list of the [transition guide from AstroPy](astropy-transition.md):
the test `every_astropy_name_is_in_the_coverage_list` in
`crates/driver/tests/build/astropy_coverage.rs` fails when a name of
`tests/fixtures/astropy_names/public_names.txt`, which the recorder writes from AstroPy's
source, is missing here, so an AstroPy release that adds a name shows up as an entry to write.
The names are those in a literal `__all__` of AstroPy's source outside its tests, 919 of them,
in fifteen subpackages: `astropy.constants` to `astropy.nddata` below, `astropy.stats` to
`astropy.wcs` on [AstroPy coverage: stats to wcs](astropy-coverage-stats-to-wcs.md), and
`astropy.table` on [AstroPy coverage: table](astropy-coverage-table.md). Another subpackage joins
the list when the recorder's list of subpackages grows.

Each name is one of:

- **Mapped**: built, with AstroPy's name; the link goes to its reference page.
- **Coming**: planned, in the roadmap row named.
- **Not provided**: left out, with the reason and what to use instead.

**How much is there.** 417 names are mapped, 50 are coming and 452 are not provided: 89% of the
names meant to be built, the mapped and the coming ones. Release 1.0.0 gave 69%, and most of the
rise is not new work. On 2026-12-25 the chief designer agreed to leave out 95 of the 172 names that
were coming then, so fewer names count: that alone took the 389 names of 1.0.0 from 69% to 83%.
Counted as 1.0.0 counted, 74% are there now, with 28 names built since. Of all 919 names it is 45%.
[The roadmap](../../ROADMAP.md#the-172-astropy-names-left-after-100) sorts the 172, and each name
left out says below why. One of the 95, `mrt_identify`, came with other work and is mapped.

AstroBaryon keeps AstroPy's module, class, function and argument names
([decision 0039](../decisions/0039-astrobaryon-keeps-astropy-names.md)). A name marked Mapped
can still behave differently in places; each reference page's "For AstroPy users" section says
where.


## `astropy.constants`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `Constant` | Not provided | A constant is a `Quantity` with no fields of its own; its name, uncertainty and reference are in [the table](astrobaryon-constants.md) |
| `EMConstant` | Not provided | A constant is a `Quantity` with no fields of its own; its name, uncertainty and reference are in [the table](astrobaryon-constants.md) |

## `astropy.convolution`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `AiryDisk2DKernel` | Mapped | [`AiryDisk2DKernel`](astrobaryon-convolution.md) |
| `Box1DKernel` | Mapped | [`Box1DKernel`](astrobaryon-convolution.md) |
| `Box2DKernel` | Mapped | [`Box2DKernel`](astrobaryon-convolution.md) |
| `CustomKernel` | Mapped | [`CustomKernel`](astrobaryon-convolution.md) |
| `Gaussian1DKernel` | Mapped | [`Gaussian1DKernel`](astrobaryon-convolution.md) |
| `Gaussian2DKernel` | Mapped | [`Gaussian2DKernel`](astrobaryon-convolution.md) |
| `Kernel` | Not provided | A base class: Baryon has no class inheritance, so each kernel is its own struct, with `Kernel1D` and `Kernel2D` for any array |
| `Kernel1D` | Mapped | [`Kernel1D`](astrobaryon-convolution.md) |
| `Kernel2D` | Mapped | [`Kernel2D`](astrobaryon-convolution.md) |
| `KernelArithmeticError` | Mapped | [`KernelArithmeticError`](astrobaryon-convolution.md) |
| `KernelError` | Not provided | A base class: Baryon has no class inheritance, so `KernelSizeError` and `KernelArithmeticError` are each caught by name |
| `KernelSizeError` | Mapped | [`KernelSizeError`](astrobaryon-convolution.md) |
| `Model1DKernel` | Mapped | [`Model1DKernel`](astrobaryon-convolution.md) |
| `Model2DKernel` | Mapped | [`Model2DKernel`](astrobaryon-convolution.md) |
| `Moffat2DKernel` | Mapped | [`Moffat2DKernel`](astrobaryon-convolution.md) |
| `RickerWavelet1DKernel` | Mapped | [`RickerWavelet1DKernel`](astrobaryon-convolution.md) |
| `RickerWavelet2DKernel` | Mapped | [`RickerWavelet2DKernel`](astrobaryon-convolution.md) |
| `Ring2DKernel` | Mapped | [`Ring2DKernel`](astrobaryon-convolution.md) |
| `Tophat2DKernel` | Mapped | [`Tophat2DKernel`](astrobaryon-convolution.md) |
| `Trapezoid1DKernel` | Mapped | [`Trapezoid1DKernel`](astrobaryon-convolution.md) |
| `TrapezoidDisk2DKernel` | Mapped | [`TrapezoidDisk2DKernel`](astrobaryon-convolution.md) |
| `discretize_model` | Mapped | [`discretize_model`](astrobaryon-convolution.md) |
| `kernel_arithmetics` | Mapped | [`kernel_arithmetics`](astrobaryon-convolution.md) |

## `astropy.coordinates`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `AffineTransform` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `AltAz` | Mapped | [`AltAz`](sky-coordinates.md) |
| `Angle` | Mapped | [`Angle`](angles-and-locations.md) |
| `Attribute` | Not provided | A descriptor for a frame's attributes: each frame takes its attributes as `__init__` keywords |
| `BarycentricMeanEcliptic` | Mapped | [`BarycentricMeanEcliptic`](sky-coordinates.md) |
| `BarycentricTrueEcliptic` | Mapped | [`BarycentricTrueEcliptic`](sky-frames.md) |
| `BaseAffineTransform` | Not provided | A base class: Baryon has no class inheritance, so each frame or representation is its own struct |
| `BaseBodycentricRepresentation` | Not provided | A base class: Baryon has no class inheritance, so each frame or representation is its own struct |
| `BaseCoordinateFrame` | Not provided | A base class: Baryon has no class inheritance, so each frame or representation is its own struct |
| `BaseDifferential` | Not provided | A base class: Baryon has no class inheritance, so each frame or representation is its own struct |
| `BaseEclipticFrame` | Not provided | A base class: Baryon has no class inheritance, so each frame or representation is its own struct |
| `BaseGeodeticRepresentation` | Not provided | A base class: Baryon has no class inheritance, so each frame or representation is its own struct |
| `BaseRADecFrame` | Not provided | A base class: Baryon has no class inheritance, so each frame or representation is its own struct |
| `BaseRepresentation` | Not provided | A base class: Baryon has no class inheritance, so each frame or representation is its own struct |
| `BaseRepresentationOrDifferential` | Not provided | A base class: Baryon has no class inheritance, so each frame or representation is its own struct |
| `BaseSphericalCosLatDifferential` | Not provided | A base class: Baryon has no class inheritance, so each frame or representation is its own struct |
| `BaseSphericalDifferential` | Not provided | A base class: Baryon has no class inheritance, so each frame or representation is its own struct |
| `BoundsError` | Not provided | An error class: a function that raises `ValueError` today cannot raise another without breaking programs that catch it, which 1.0.0 promises not to do; catch `ValueError` |
| `CIRS` | Mapped | [`CIRS`](sky-coordinates.md) |
| `CartesianDifferential` | Coming | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `CartesianRepresentation` | Coming | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `CartesianRepresentationAttribute` | Not provided | A descriptor for a frame's attributes: each frame takes its attributes as `__init__` keywords |
| `CompositeTransform` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `ConvertError` | Not provided | An error class: a function that raises `ValueError` today cannot raise another without breaking programs that catch it, which 1.0.0 promises not to do; catch `ValueError` |
| `CoordinateAttribute` | Not provided | A descriptor for a frame's attributes: each frame takes its attributes as `__init__` keywords |
| `CoordinateFrameInfo` | Not provided | The `info` attribute of AstroPy's mixin columns: tables of coordinates are roadmap 4.2.6 |
| `CoordinateMatchResult` | Not provided | The name of a result's type: [matching](sky-matching.md) gives a tuple, in the same order, which programs unpack |
| `CoordinateSearchResult` | Not provided | The name of a result's type: [matching](sky-matching.md) gives a tuple, in the same order, which programs unpack |
| `CoordinateTransform` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `CustomBarycentricEcliptic` | Coming | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `CylindricalDifferential` | Coming | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `CylindricalRepresentation` | Coming | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `DifferentialAttribute` | Not provided | A descriptor for a frame's attributes: each frame takes its attributes as `__init__` keywords |
| `Distance` | Mapped | [`Distance`](angles-and-locations.md#distances) |
| `DynamicMatrixTransform` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `EarthLocation` | Mapped | [`EarthLocation`](angles-and-locations.md) |
| `EarthLocationAttribute` | Not provided | A descriptor for a frame's attributes: each frame takes its attributes as `__init__` keywords |
| `FK4` | Mapped | [`FK4`](sky-frames.md) |
| `FK4NoETerms` | Mapped | [`FK4NoETerms`](sky-frames.md) |
| `FK5` | Mapped | [`FK5`](sky-coordinates.md) |
| `FunctionTransform` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `FunctionTransformWithFiniteDifference` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `GCRS` | Mapped | [`GCRS`](sky-coordinates.md) |
| `GRS80GeodeticRepresentation` | Coming | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `Galactic` | Mapped | [`Galactic`](sky-coordinates.md) |
| `GalacticLSR` | Mapped | [`GalacticLSR`](sky-frames.md#at-rest-among-the-stars) |
| `Galactocentric` | Mapped | [`Galactocentric`](sky-frames.md) |
| `GenericFrame` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `GeocentricMeanEcliptic` | Mapped | [`GeocentricMeanEcliptic`](sky-frames.md) |
| `GeocentricTrueEcliptic` | Mapped | [`GeocentricTrueEcliptic`](sky-frames.md) |
| `HADec` | Mapped | [`HADec`](sky-pointing.md) |
| `HCRS` | Mapped | [`HCRS`](sky-frames.md) |
| `HeliocentricEclipticIAU76` | Mapped | [`HeliocentricEclipticIAU76`](sky-frames.md) |
| `HeliocentricMeanEcliptic` | Mapped | [`HeliocentricMeanEcliptic`](sky-frames.md) |
| `HeliocentricTrueEcliptic` | Mapped | [`HeliocentricTrueEcliptic`](sky-frames.md) |
| `ICRS` | Mapped | [`ICRS`](sky-coordinates.md) |
| `ITRS` | Mapped | [`ITRS`](sky-coordinates.md) |
| `IllegalHourError` | Not provided | An error class: a function that raises `ValueError` today cannot raise another without breaking programs that catch it, which 1.0.0 promises not to do; catch `ValueError` |
| `IllegalHourWarning` | Mapped | [`IllegalHourWarning`](angles-and-locations.md) |
| `IllegalMinuteError` | Not provided | An error class: a function that raises `ValueError` today cannot raise another without breaking programs that catch it, which 1.0.0 promises not to do; catch `ValueError` |
| `IllegalMinuteWarning` | Mapped | [`IllegalMinuteWarning`](angles-and-locations.md) |
| `IllegalSecondError` | Not provided | An error class: a function that raises `ValueError` today cannot raise another without breaking programs that catch it, which 1.0.0 promises not to do; catch `ValueError` |
| `IllegalSecondWarning` | Mapped | [`IllegalSecondWarning`](angles-and-locations.md) |
| `LSR` | Mapped | [`LSR`](sky-frames.md#at-rest-among-the-stars) |
| `LSRD` | Mapped | [`LSRD`](sky-frames.md#at-rest-among-the-stars) |
| `LSRK` | Mapped | [`LSRK`](sky-frames.md#at-rest-among-the-stars) |
| `Latitude` | Mapped | [`Latitude`](angles-and-locations.md) |
| `Longitude` | Mapped | [`Longitude`](angles-and-locations.md) |
| `NonRotationTransformationError` | Not provided | An error class of the transform graph, which Baryon does not have, as `AffineTransform` says |
| `NonRotationTransformationWarning` | Not provided | A warning class: nothing here gives it |
| `PhysicsSphericalDifferential` | Coming | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `PhysicsSphericalRepresentation` | Coming | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `PrecessedGeocentric` | Mapped | [`PrecessedGeocentric`](sky-frames.md) |
| `QuantityAttribute` | Not provided | A descriptor for a frame's attributes: each frame takes its attributes as `__init__` keywords |
| `RadialDifferential` | Coming | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `RadialRepresentation` | Coming | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `RangeError` | Not provided | An error class: a function that raises `ValueError` today cannot raise another without breaking programs that catch it, which 1.0.0 promises not to do; catch `ValueError` |
| `RepresentationMapping` | Not provided | For frames of one's own: the frames are a closed set, as `AffineTransform` says |
| `SkyCoord` | Mapped | [`SkyCoord`](sky-coordinates.md) |
| `SkyCoordInfo` | Not provided | The `info` attribute of AstroPy's mixin columns: tables of coordinates are roadmap 4.2.6 |
| `SkyOffsetFrame` | Mapped | [`SkyOffsetFrame`](sky-offsets.md) |
| `SpectralCoord` | Coming | Roadmap 4.2.4: spectral and Stokes coordinates |
| `SpectralQuantity` | Coming | Roadmap 4.2.4: spectral and Stokes coordinates |
| `SphericalCosLatDifferential` | Coming | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `SphericalDifferential` | Coming | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `SphericalRepresentation` | Coming | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `StaticMatrixTransform` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `StokesCoord` | Mapped | [`StokesCoord`](sky-functions.md#stokes-parameters) |
| `StokesSymbol` | Mapped | [`StokesSymbol`](sky-functions.md#stokes-parameters) |
| `Supergalactic` | Mapped | [`Supergalactic`](sky-frames.md) |
| `TEME` | Mapped | [`TEME`](sky-of-date.md) |
| `TETE` | Mapped | [`TETE`](sky-of-date.md) |
| `TimeAttribute` | Not provided | A descriptor for a frame's attributes: each frame takes its attributes as `__init__` keywords |
| `TransformGraph` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `UnitSphericalCosLatDifferential` | Coming | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `UnitSphericalDifferential` | Coming | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `UnitSphericalRepresentation` | Mapped | [Angles and points on the sky](sky-functions.md#points-in-space) |
| `UnknownSiteException` | Not provided | An error class: a function that raises `KeyError` today cannot raise another without breaking programs that catch it, which 1.0.0 promises not to do; catch `KeyError` |
| `WGS72GeodeticRepresentation` | Coming | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `WGS84GeodeticRepresentation` | Coming | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `angular_separation` | Mapped | [Angles and points on the sky](sky-functions.md#between-two-points) |
| `cartesian_to_spherical` | Mapped | [Angles and points on the sky](sky-functions.md#points-in-space) |
| `concatenate` | Mapped | [`concatenate`](sky-coordinate-arrays.md#joining-positions) |
| `concatenate_representations` | Coming | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `custom_stokes_symbol_mapping` | Not provided | It changes a table for the whole program while a `with` runs: [`StokesCoord`](sky-functions.md#stokes-parameters) has the FITS standard's twelve |
| `frame_transform_graph` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `galactocentric_frame_defaults` | Not provided | It changes a default for the whole program: give [`Galactocentric`](sky-frames.md#the-galactocentric-frame) its own arguments |
| `get_body` | Mapped | [`get_body`](sky-coordinates.md) |
| `get_body_barycentric` | Mapped | [`get_body_barycentric`](sky-bodies.md#where-a-body-is-from-the-barycentre); always in au |
| `get_body_barycentric_posvel` | Mapped | [`get_body_barycentric_posvel`](sky-bodies.md#where-a-body-is-from-the-barycentre); always in au and au a day |
| `get_constellation` | Mapped | [Angles and points on the sky](sky-functions.md#constellations) |
| `get_icrs_coordinates` | Mapped | [`SkyCoord.from_name`](sky-coordinates.md) as a function, answered offline |
| `get_sun` | Mapped | [`get_sun`](sky-coordinates.md) |
| `golden_spiral_grid` | Mapped | [Angles and points on the sky](sky-functions.md#points-in-space) |
| `is_rotation_or_reflection` | Mapped | [Angles and points on the sky](sky-functions.md#points-in-space) |
| `make_transform_graph_docs` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `match_coordinates_3d` | Mapped | [Angles and points on the sky](sky-functions.md#matching-in-space) |
| `match_coordinates_sky` | Mapped | [Matching catalogs](sky-matching.md) |
| `offset_by` | Mapped | [Angles and points on the sky](sky-functions.md#between-two-points) |
| `position_angle` | Mapped | [Angles and points on the sky](sky-functions.md#between-two-points) |
| `rotation_matrix` | Mapped | [Angles and points on the sky](sky-functions.md#points-in-space) |
| `search_around_3d` | Mapped | [Angles and points on the sky](sky-functions.md#matching-in-space) |
| `search_around_sky` | Mapped | [Matching catalogs](sky-matching.md) |
| `solar_system_ephemeris` | Not provided | Program-wide state; the settings file's `solar_system_ephemeris` line and `get_body`'s `ephemeris=` name the file ([JPL ephemeris files](jpl-ephemeris.md)) |
| `spherical_to_cartesian` | Mapped | [Angles and points on the sky](sky-functions.md#points-in-space) |
| `uniform_spherical_random_surface` | Mapped | [Angles and points on the sky](sky-functions.md#points-in-space) |
| `uniform_spherical_random_volume` | Coming | Roadmap 4.2.4; `SkyCoord.separation`, `position_angle` and `from_name` do the coordinate's own forms |

## `astropy.cosmology`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `BaryonComponent` | Not provided | A trait or mixin class: Baryon has no class inheritance, so every model is one `FLRW` struct with all their methods |
| `CosmoMeta` | Not provided | Machinery for defining a cosmology class: the models are a closed set, each parameter a field of `FLRW` |
| `Cosmology` | Mapped | [`Cosmology.read`](astrobaryon-cosmology.md#cosmologies-in-files); every model is one `FLRW` struct, so no model is a `Cosmology` |
| `CosmologyError` | Mapped | [`CosmologyError`](astrobaryon-cosmology.md) |
| `CosmologyFromFormat` | Not provided | The registry where Python programs add formats of their own; `cosmo.write` and `Cosmology.read` know [AstroPy's formats](astrobaryon-cosmology.md#cosmologies-in-files) |
| `CosmologyRead` | Not provided | The machinery behind `Cosmology.read` and `cosmo.write`, which [are built](astrobaryon-cosmology.md#cosmologies-in-files) |
| `CosmologyToFormat` | Not provided | The registry where Python programs add formats of their own; `cosmo.write` and `Cosmology.read` know [AstroPy's formats](astrobaryon-cosmology.md#cosmologies-in-files) |
| `CosmologyWrite` | Not provided | The machinery behind `Cosmology.read` and `cosmo.write`, which [are built](astrobaryon-cosmology.md#cosmologies-in-files) |
| `CriticalDensity` | Not provided | A trait or mixin class: Baryon has no class inheritance, so every model is one `FLRW` struct with all their methods |
| `CurvatureComponent` | Not provided | A trait or mixin class: Baryon has no class inheritance, so every model is one `FLRW` struct with all their methods |
| `DarkEnergyComponent` | Not provided | A trait or mixin class: Baryon has no class inheritance, so every model is one `FLRW` struct with all their methods |
| `DarkMatterComponent` | Not provided | A trait or mixin class: Baryon has no class inheritance, so every model is one `FLRW` struct with all their methods |
| `FArray` | Not provided | A type alias for annotations: a Baryon annotation names `FLRW` or `Array[f64, 1]` |
| `FLRW` | Mapped | [`FLRW`](astrobaryon-cosmology.md) |
| `FlatCosmologyMixin` | Not provided | A trait or mixin class: Baryon has no class inheritance, so every model is one `FLRW` struct with all their methods |
| `FlatFLRWMixin` | Not provided | A trait or mixin class: Baryon has no class inheritance, so every model is one `FLRW` struct with all their methods |
| `FlatLambdaCDM` | Mapped | [`FlatLambdaCDM`](astrobaryon-cosmology.md) |
| `Flatw0waCDM` | Mapped | [`Flatw0waCDM`](astrobaryon-cosmology.md) |
| `Flatw0wzCDM` | Mapped | [`Flatw0wzCDM`](astrobaryon-cosmology.md) |
| `FlatwCDM` | Mapped | [`FlatwCDM`](astrobaryon-cosmology.md) |
| `FlatwpwaCDM` | Mapped | [`FlatwpwaCDM`](astrobaryon-cosmology.md) |
| `HubbleParameter` | Not provided | A trait or mixin class: Baryon has no class inheritance, so every model is one `FLRW` struct with all their methods |
| `LambdaCDM` | Mapped | [`LambdaCDM`](astrobaryon-cosmology.md) |
| `MISSING` | Not provided | Machinery for defining a cosmology class: the models are a closed set, each parameter a field of `FLRW` |
| `MatterComponent` | Not provided | A trait or mixin class: Baryon has no class inheritance, so every model is one `FLRW` struct with all their methods |
| `NeutrinoComponent` | Not provided | A trait or mixin class: Baryon has no class inheritance, so every model is one `FLRW` struct with all their methods |
| `Parameter` | Not provided | Machinery for defining a cosmology class: the models are a closed set, each parameter a field of `FLRW` |
| `ParametersAttribute` | Not provided | Machinery for defining a cosmology class: the models are a closed set, each parameter a field of `FLRW` |
| `PhotonComponent` | Not provided | A trait or mixin class: Baryon has no class inheritance, so every model is one `FLRW` struct with all their methods |
| `Planck13` | Mapped | [`Planck13`](astrobaryon-cosmology.md) |
| `Planck15` | Mapped | [`Planck15`](astrobaryon-cosmology.md) |
| `Planck18` | Mapped | [`Planck18`](astrobaryon-cosmology.md) |
| `ScaleFactor` | Not provided | A trait or mixin class: Baryon has no class inheritance, so every model is one `FLRW` struct with all their methods |
| `TemperatureCMB` | Not provided | A trait or mixin class: Baryon has no class inheritance, so every model is one `FLRW` struct with all their methods |
| `TotalComponent` | Not provided | A trait or mixin class: Baryon has no class inheritance, so every model is one `FLRW` struct with all their methods |
| `WMAP1` | Mapped | [`WMAP1`](astrobaryon-cosmology.md) |
| `WMAP3` | Mapped | [`WMAP3`](astrobaryon-cosmology.md) |
| `WMAP5` | Mapped | [`WMAP5`](astrobaryon-cosmology.md) |
| `WMAP7` | Mapped | [`WMAP7`](astrobaryon-cosmology.md) |
| `WMAP9` | Mapped | [`WMAP9`](astrobaryon-cosmology.md) |
| `_CosmoT` | Not provided | A type alias for annotations: a Baryon annotation names `FLRW` or `Array[f64, 1]` |
| `all_parameters` | Not provided | Machinery for defining a cosmology class: the models are a closed set, each parameter a field of `FLRW` |
| `available` | Not provided | The list and module of built-in sets: each set is a function of `astrobaryon.cosmology`, `Planck18()` |
| `convert_registry` | Not provided | The registry where Python programs add formats of their own; `cosmo.write` and `Cosmology.read` know [AstroPy's formats](astrobaryon-cosmology.md#cosmologies-in-files) |
| `cosmology_equal` | Mapped | [`cosmology_equal`](astrobaryon-cosmology.md#comparing-two-cosmologies) |
| `default_cosmology` | Mapped | [`default_cosmology`](astrobaryon-cosmology.md#making-a-cosmology) |
| `dimensionless_redshift` | Mapped | [`dimensionless_redshift`](astrobaryon-cosmology.md#little-h-and-redshift-as-a-unit) |
| `ellipkinc` | Not provided | SciPy functions AstroPy re-exports for its own use: Baryon's `special` and `integrate` modules have them |
| `hyp2f1` | Not provided | SciPy functions AstroPy re-exports for its own use: Baryon's `special` and `integrate` modules have them |
| `io` | Not provided | The registry where Python programs add formats of their own; `cosmo.write` and `Cosmology.read` know [AstroPy's formats](astrobaryon-cosmology.md#cosmologies-in-files) |
| `littleh` | Mapped | [`littleh`](astrobaryon-cosmology.md#little-h-and-redshift-as-a-unit) |
| `mrt_identify` | Mapped | A path that ends in `.mrt` needs no `format=` ([Cosmologies in files](astrobaryon-cosmology.md#cosmologies-in-files)) |
| `quad` | Not provided | SciPy functions AstroPy re-exports for its own use: Baryon's `special` and `integrate` modules have them |
| `read_mrt` | Mapped | [`Cosmology.read("lcdm.mrt")`](astrobaryon-cosmology.md#cosmologies-in-files) |
| `readwrite_registry` | Not provided | The registry where Python programs add formats of their own; `cosmo.write` and `Cosmology.read` know [AstroPy's formats](astrobaryon-cosmology.md#cosmologies-in-files) |
| `realizations` | Not provided | The list and module of built-in sets: each set is a function of `astrobaryon.cosmology`, `Planck18()` |
| `redshift` | Mapped | [`redshift`](astrobaryon-cosmology.md#little-h-and-redshift-as-a-unit) |
| `redshift_distance` | Not provided | It would build the whole cosmology into every program that converts a unit: [`cosmo.H(z)` and `cosmo.z_at_value(...)`](astrobaryon-cosmology.md) convert |
| `redshift_hubble` | Not provided | It would build the whole cosmology into every program that converts a unit: [`cosmo.H(z)` and `cosmo.z_at_value(...)`](astrobaryon-cosmology.md) convert |
| `redshift_temperature` | Mapped | [`redshift_temperature`](astrobaryon-cosmology.md#little-h-and-redshift-as-a-unit) |
| `traits` | Not provided | A submodule: its names are listed under their own entries |
| `units` | Not provided | A submodule: its names are listed under their own entries |
| `validate_non_negative` | Not provided | Machinery for defining a cosmology class: the models are a closed set, each parameter a field of `FLRW` |
| `validate_to_float` | Not provided | Machinery for defining a cosmology class: the models are a closed set, each parameter a field of `FLRW` |
| `validate_to_scalar` | Not provided | Machinery for defining a cosmology class: the models are a closed set, each parameter a field of `FLRW` |
| `validate_with_unit` | Not provided | Machinery for defining a cosmology class: the models are a closed set, each parameter a field of `FLRW` |
| `w0waCDM` | Mapped | [`w0waCDM`](astrobaryon-cosmology.md) |
| `w0wzCDM` | Mapped | [`w0wzCDM`](astrobaryon-cosmology.md) |
| `wCDM` | Mapped | [`wCDM`](astrobaryon-cosmology.md) |
| `with_H0` | Mapped | [`with_H0`](astrobaryon-cosmology.md#little-h-and-redshift-as-a-unit) |
| `with_redshift` | Not provided | It would build the whole cosmology into every program that converts a unit: [`cosmo.H(z)` and `cosmo.z_at_value(...)`](astrobaryon-cosmology.md) convert |
| `wpwaCDM` | Mapped | [`wpwaCDM`](astrobaryon-cosmology.md) |
| `write_mrt` | Mapped | [`cosmo.write("lcdm.mrt")`](astrobaryon-cosmology.md#cosmologies-in-files) |
| `z_at_value` | Not provided | A function taking a bound method: Baryon cannot pass one yet, so it is a method, `cosmo.z_at_value("age", 2.0 * u.Gyr)` ([For AstroPy users](astrobaryon-cosmology.md#for-astropy-users)) |

## `astropy.io.fits`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `BITPIX2DTYPE` | Not provided | NumPy dtype tables: an array's element type gives its `BITPIX` ([FITS files](data-files.md#fits-files)) |
| `BinTableHDU` | Mapped | [`BinTableHDU`](data-files.md#writing-a-file-of-several-hdus), of a frame or [`from_columns`](fits-tables.md#tables-made-of-columns) |
| `Card` | Mapped | [FITS headers](fits-headers.md#index-access-comments-and-cards): `fits.Card`, `value` typed by the context (card 206) |
| `ColDefs` | Mapped | [`ColDefs`](fits-tables.md#tables-made-of-columns) |
| `Column` | Mapped | [`Column`](fits-tables.md#tables-made-of-columns) |
| `CompImageHDU` | Mapped | [`CompImageHDU`](fits-compressed.md#compressed-images) |
| `CompImageHeader` | Not provided | An inner part of AstroPy's reader; [`Header`](fits-headers.md) and the HDUs do without it |
| `CompImageSection` | Mapped | [`fits.Section`](data-files.md#reading-a-part-of-an-image), one type for every image |
| `DELAYED` | Not provided | An inner part of AstroPy's reader; [`Header`](fits-headers.md) and the HDUs do without it |
| `DTYPE2BITPIX` | Not provided | NumPy dtype tables: an array's element type gives its `BITPIX` ([FITS files](data-files.md#fits-files)) |
| `Delayed` | Not provided | An inner part of AstroPy's reader; [`Header`](fits-headers.md) and the HDUs do without it |
| `ExtensionHDU` | Not provided | A base class or a rare kind of HDU: Baryon has no class inheritance; [`fits.open`](fits-tables.md) reads images and tables |
| `FITSDiff` | Mapped | [`FITSDiff`](fits-compare.md) |
| `FitsHDU` | Not provided | A base class or a rare kind of HDU: Baryon has no class inheritance; [`fits.open`](fits-tables.md) reads images and tables |
| `Group` | Coming | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `GroupData` | Coming | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `GroupsHDU` | Coming | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `Gzip1` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](fits-compressed.md#compressed-images)) |
| `Gzip2` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](fits-compressed.md#compressed-images)) |
| `HCompress1` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](fits-compressed.md#compressed-images)) |
| `HDUDiff` | Mapped | [`HDUDiff`](fits-compare.md) |
| `HDUList` | Mapped | [`HDUList`](data-files.md#opening-a-file), read, [written](data-files.md#writing-a-file-of-several-hdus) and [changed in place](fits-updates.md) |
| `HeaderDiff` | Mapped | [`HeaderDiff`](fits-compare.md) |
| `ImageDataDiff` | Not provided | Holds pairs of values of types known only when the program runs; `fits.HDUDiff`'s [report](fits-compare.md#differences-from-astropy) shows them |
| `ImageHDU` | Mapped | [`ImageHDU`](data-files.md#writing-a-file-of-several-hdus) |
| `InvalidHDUException` | Not provided | An error class: a function that raises `ValueError` today cannot raise another without breaking programs that catch it, which 1.0.0 promises not to do; catch `ValueError` |
| `NoCompress` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](fits-compressed.md#compressed-images)) |
| `NonstandardExtHDU` | Not provided | A base class or a rare kind of HDU: Baryon has no class inheritance; [`fits.open`](fits-tables.md) reads images and tables |
| `PLIO1` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](fits-compressed.md#compressed-images)) |
| `PrimaryHDU` | Mapped | [`PrimaryHDU`](data-files.md#writing-a-file-of-several-hdus) |
| `Quantize` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](fits-compressed.md#compressed-images)) |
| `RawDataDiff` | Not provided | Holds pairs of values of types known only when the program runs; `fits.HDUDiff`'s [report](fits-compare.md#differences-from-astropy) shows them |
| `Rice1` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](fits-compressed.md#compressed-images)) |
| `Section` | Mapped | [`hdu.section`](data-files.md#reading-a-part-of-an-image) |
| `StreamingHDU` | Coming | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `TableDataDiff` | Not provided | Holds pairs of values of types known only when the program runs; `fits.HDUDiff`'s [report](fits-compare.md#differences-from-astropy) shows them |
| `TableHDU` | Mapped | [`TableHDU.from_columns`](fits-tables.md#making-an-ascii-table); [a file's are read](fits-tables.md#ascii-tables) |
| `Undefined` | Not provided | An inner part of AstroPy's reader; [`Header`](fits-headers.md) and the HDUs do without it |
| `_CompBinTableHDU` | Not provided | Private: the name starts with `_` |
| `_bintable_header_to_image_header` | Not provided | Private: the name starts with `_` |
| `_image_header_to_empty_bintable` | Not provided | Private: the name starts with `_` |
| `_validate_tile_shape` | Not provided | Private: the name starts with `_` |
| `append` | Mapped | [`fits.append`](data-files.md#changing-the-hdus-of-a-file) |
| `compress_image_data` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](fits-compressed.md#compressed-images)) |
| `decompress_image_data_section` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](fits-compressed.md#compressed-images)) |
| `delval` | Mapped | [`delval`](data-files.md#changing-and-listing-a-file) |
| `fitsopen` | Mapped | [`fitsopen`](data-files.md#opening-a-file) |
| `getdata` | Mapped | [`getdata`](data-files.md#fits-files) |
| `getheader` | Mapped | [`getheader`](data-files.md#fits-files) |
| `getval` | Mapped | [`getval`](data-files.md#changing-and-listing-a-file) |
| `info` | Mapped | [`info`](data-files.md#changing-and-listing-a-file) |
| `printdiff` | Mapped | [`printdiff`](fits-compare.md) |
| `register_hdu` | Not provided | The registry where Python programs add kinds of HDU of their own |
| `setval` | Mapped | [`setval`](data-files.md#changing-and-listing-a-file) |
| `table_to_hdu` | Mapped | [`fits.table_to_hdu`](data-files.md#writing-a-file-of-several-hdus) |
| `tabledump` | Mapped | [`tabledump`](fits-tables.md#a-table-as-text-files-to-edit) |
| `tableload` | Mapped | [`tableload`](fits-tables.md#a-table-as-text-files-to-edit) |
| `unregister_hdu` | Not provided | The registry where Python programs add kinds of HDU of their own |
| `update` | Mapped | [`fits.update`](data-files.md#changing-the-hdus-of-a-file) |
| `writeto` | Mapped | [`writeto`](data-files.md#fits-files) |

## `astropy.modeling`

The names of `astropy.modeling` and its modules `models`, `fitting`, `physical_models` and the rest.

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `AffineTransformation2D` | Mapped | [Models that give several values](astrobaryon-transforms.md#the-models) |
| `AiryDisk2D` | Mapped | [`AiryDisk2D`](astrobaryon-modeling.md) |
| `ArcCosine1D` | Mapped | [`ArcCosine1D`](astrobaryon-modeling.md) |
| `ArcSine1D` | Mapped | [`ArcSine1D`](astrobaryon-modeling.md) |
| `ArcTangent1D` | Mapped | [`ArcTangent1D`](astrobaryon-modeling.md) |
| `BlackBody` | Mapped | [`BlackBody`](astrobaryon-modeling.md) |
| `Box1D` | Mapped | [`Box1D`](astrobaryon-modeling.md) |
| `Box2D` | Mapped | [`Box2D`](astrobaryon-modeling.md) |
| `BrokenPowerLaw1D` | Mapped | [`BrokenPowerLaw1D`](astrobaryon-modeling.md) |
| `Chebyshev1D` | Mapped | [`Chebyshev1D`](astrobaryon-modeling.md) |
| `Chebyshev2D` | Mapped | [`Chebyshev2D`](astrobaryon-modeling.md) |
| `CompoundBoundingBox` | Not provided | As `ModelBoundingBox` |
| `CompoundModel` | Not provided | [`CompoundModel1D` and `CompoundModel2D`](astrobaryon-modeling.md#compound-models), one for each number of inputs, which the operators build |
| `Conic` | Not provided | A base class of the projections: Baryon has no class inheritance. [`WCS`](astrobaryon-wcs.md) projects |
| `Const1D` | Mapped | [`Const1D`](astrobaryon-modeling.md) |
| `Const2D` | Mapped | [`Const2D`](astrobaryon-modeling.md) |
| `Cosine1D` | Mapped | [`Cosine1D`](astrobaryon-modeling.md) |
| `Cylindrical` | Not provided | A base class of the projections: Baryon has no class inheritance. [`WCS`](astrobaryon-wcs.md) projects |
| `Disk2D` | Mapped | [`Disk2D`](astrobaryon-modeling.md) |
| `DogBoxLSQFitter` | Mapped | [`DogBoxLSQFitter`](astrobaryon-fitting.md#the-fitters) |
| `Drude1D` | Mapped | [`Drude1D`](astrobaryon-modeling.md) |
| `Ellipse2D` | Mapped | [`Ellipse2D`](astrobaryon-modeling.md) |
| `EulerAngleRotation` | Mapped | [Models that give several values](astrobaryon-transforms.md#on-the-sky) |
| `Exponential1D` | Mapped | [`Exponential1D`](astrobaryon-modeling.md) |
| `ExponentialCutoffPowerLaw1D` | Mapped | [`ExponentialCutoffPowerLaw1D`](astrobaryon-modeling.md) |
| `FitInfoArrayContainer` | Not provided | Holds the results of `parallel_fit_dask` |
| `Fittable1DModel` | Mapped | [`Fittable1DModel`](astrobaryon-modeling.md) |
| `Fittable2DModel` | Mapped | [`Fittable2DModel`](astrobaryon-modeling.md) |
| `FittableModel` | Mapped | [`FittableModel`](astrobaryon-modeling.md) |
| `Fitter` | Not provided | A base class: Baryon has no class inheritance, so each fitter is its own struct |
| `FittingWithOutlierRemoval` | Mapped | [`FittingWithOutlierRemoval`](astrobaryon-fitting.md) |
| `Gaussian1D` | Mapped | [`Gaussian1D`](astrobaryon-modeling.md) |
| `Gaussian2D` | Mapped | [`Gaussian2D`](astrobaryon-modeling.md) |
| `GeneralSersic2D` | Mapped | [`GeneralSersic2D`](astrobaryon-modeling.md) |
| `HEALPix` | Not provided | A base class of the projections: Baryon has no class inheritance. [`WCS`](astrobaryon-wcs.md) projects |
| `Hermite1D` | Mapped | [`Hermite1D`](astrobaryon-modeling.md) |
| `Hermite2D` | Coming | Roadmap 4.2.7: AstroPy 8.0.3's values differ from the Hermite series its own `fit_deriv` describes from a `y_degree` of 2, so it waits for AstroPy's fix |
| `Identity` | Mapped | [Models that give several values](astrobaryon-transforms.md#the-models) |
| `InputParameterError` | Not provided | A parameter a model cannot take stops the program with a message |
| `InverseSIP` | Mapped | [Models that give several values](astrobaryon-transforms.md#on-the-sky) |
| `JointFitter` | Not provided | Needs parameters linked by name at run time; fit a model of your own that holds both |
| `KingProjectedAnalytic1D` | Mapped | [`KingProjectedAnalytic1D`](astrobaryon-modeling.md) |
| `LMLSQFitter` | Mapped | [`LMLSQFitter`](astrobaryon-fitting.md#the-fitters) |
| `Legendre1D` | Mapped | [`Legendre1D`](astrobaryon-modeling.md) |
| `Legendre2D` | Mapped | [`Legendre2D`](astrobaryon-modeling.md) |
| `LevMarLSQFitter` | Mapped | [`LevMarLSQFitter`](astrobaryon-fitting.md) |
| `Linear1D` | Mapped | [`Linear1D`](astrobaryon-modeling.md) |
| `LinearLSQFitter` | Mapped | [`LinearLSQFitter`](astrobaryon-fitting.md) |
| `LogParabola1D` | Mapped | [`LogParabola1D`](astrobaryon-modeling.md) |
| `Logarithmic1D` | Mapped | [`Logarithmic1D`](astrobaryon-modeling.md) |
| `Lorentz1D` | Mapped | [`Lorentz1D`](astrobaryon-modeling.md) |
| `Lorentz2D` | Mapped | [`Lorentz2D`](astrobaryon-modeling.md) |
| `Mapping` | Mapped | [Models that give several values](astrobaryon-transforms.md#the-models): one to four values, from a tuple |
| `Model` | Not provided | A base class: Baryon has no class inheritance, so each model is its own struct, with the traits `Fittable1DModel` and `Fittable2DModel` |
| `ModelBoundingBox` | Not provided | Boxes that limit where a model is evaluated are not provided: call the model where you need it |
| `ModelDefinitionError` | Not provided | A model's definition is checked when it is compiled |
| `ModelLinearityError` | Not provided | `LinearLSQFitter` takes a model with the trait `Linear1DModel` or `Linear2DModel`, checked when it is compiled |
| `ModelsError` | Not provided | Raised for sets of models, which Baryon does not have: fit each model in a loop |
| `Moffat1D` | Mapped | [`Moffat1D`](astrobaryon-modeling.md) |
| `Moffat2D` | Mapped | [`Moffat2D`](astrobaryon-modeling.md) |
| `Multiply` | Mapped | [`Multiply`](astrobaryon-modeling.md) |
| `NFW` | Mapped | [`NFW`](astrobaryon-modeling.md#halos-of-dark-matter) |
| `Optimization` | Not provided | A base class: Baryon has no class inheritance, so each fitter runs its own search |
| `OrthoPolynomialBase` | Not provided | A base class: Baryon has no class inheritance, so each series is its own struct |
| `Parameter` | Mapped | [`Parameter`](astrobaryon-modeling.md) |
| `ParameterError` | Not provided | A parameter a model cannot take stops the program with a message |
| `Pix2SkyProjection` | Not provided | A base class of the projections: Baryon has no class inheritance. [`WCS`](astrobaryon-wcs.md) projects |
| `Planar2D` | Mapped | [`Planar2D`](astrobaryon-modeling.md) |
| `Plummer1D` | Mapped | [`Plummer1D`](astrobaryon-modeling.md) |
| `Polynomial1D` | Mapped | [`Polynomial1D`](astrobaryon-modeling.md) |
| `Polynomial2D` | Mapped | [`Polynomial2D`](astrobaryon-modeling.md) |
| `PolynomialModel` | Not provided | A base class: Baryon has no class inheritance, so each polynomial is its own struct |
| `PowerLaw1D` | Mapped | [`PowerLaw1D`](astrobaryon-modeling.md) |
| `Projection` | Not provided | A base class of the projections: Baryon has no class inheritance. [`WCS`](astrobaryon-wcs.md) projects |
| `PseudoConic` | Not provided | A base class of the projections: Baryon has no class inheritance. [`WCS`](astrobaryon-wcs.md) projects |
| `PseudoCylindrical` | Not provided | A base class of the projections: Baryon has no class inheritance. [`WCS`](astrobaryon-wcs.md) projects |
| `QuadCube` | Not provided | A base class of the projections: Baryon has no class inheritance. [`WCS`](astrobaryon-wcs.md) projects |
| `RedshiftScaleFactor` | Mapped | [`RedshiftScaleFactor`](astrobaryon-modeling.md) |
| `RickerWavelet1D` | Mapped | [`RickerWavelet1D`](astrobaryon-modeling.md) |
| `RickerWavelet2D` | Mapped | [`RickerWavelet2D`](astrobaryon-modeling.md) |
| `Ring2D` | Mapped | [`Ring2D`](astrobaryon-modeling.md) |
| `RotateCelestial2Native` | Mapped | [Models that give several values](astrobaryon-transforms.md#on-the-sky) |
| `RotateNative2Celestial` | Mapped | [Models that give several values](astrobaryon-transforms.md#on-the-sky) |
| `Rotation2D` | Mapped | [Models that give several values](astrobaryon-transforms.md#the-models) |
| `RotationSequence3D` | Mapped | [Models that give several values](astrobaryon-transforms.md#on-the-sky) |
| `SIP` | Mapped | [Models that give several values](astrobaryon-transforms.md#on-the-sky) |
| `SLSQP` | Not provided | The search inside [`SLSQPLSQFitter`](astrobaryon-fitting.md#sequential-least-squares); `optimize.minimize` with `method="SLSQP"` runs it on any function |
| `SLSQPLSQFitter` | Mapped | [`SLSQPLSQFitter`](astrobaryon-fitting.md#sequential-least-squares) |
| `Scale` | Mapped | [`Scale`](astrobaryon-modeling.md) |
| `Schechter1D` | Mapped | [`Schechter1D`](astrobaryon-modeling.md) |
| `Sersic1D` | Mapped | [`Sersic1D`](astrobaryon-modeling.md) |
| `Sersic2D` | Mapped | [`Sersic2D`](astrobaryon-modeling.md) |
| `Shift` | Mapped | [`Shift`](astrobaryon-modeling.md) |
| `Simplex` | Not provided | The search inside [`SimplexLSQFitter`](astrobaryon-fitting.md#the-simplex); `optimize.minimize` with `method="Nelder-Mead"` runs it on any function |
| `SimplexLSQFitter` | Mapped | [`SimplexLSQFitter`](astrobaryon-fitting.md) |
| `Sine1D` | Mapped | [`Sine1D`](astrobaryon-modeling.md) |
| `Sky2PixProjection` | Not provided | A base class of the projections: Baryon has no class inheritance. [`WCS`](astrobaryon-wcs.md) projects |
| `SmoothlyBrokenPowerLaw1D` | Mapped | [`SmoothlyBrokenPowerLaw1D`](astrobaryon-modeling.md) |
| `SphericalRotationSequence` | Mapped | [Models that give several values](astrobaryon-transforms.md#on-the-sky) |
| `Spline1D` | Mapped | [`Spline1D`](astrobaryon-modeling.md#splines) |
| `SplineExactKnotsFitter` | Mapped | [`SplineExactKnotsFitter`](astrobaryon-modeling.md#splines) |
| `SplineInterpolateFitter` | Mapped | [`SplineInterpolateFitter`](astrobaryon-modeling.md#splines) |
| `SplineSmoothingFitter` | Mapped | [`SplineSmoothingFitter`](astrobaryon-modeling.md#splines) |
| `SplineSplrepFitter` | Mapped | [`SplineSplrepFitter`](astrobaryon-modeling.md#splines) |
| `TRFLSQFitter` | Mapped | [`TRFLSQFitter`](astrobaryon-fitting.md) |
| `Tabular1D` | Mapped | [`Tabular1D`](astrobaryon-modeling.md#tables-as-models) |
| `Tabular2D` | Mapped | [`Tabular2D`](astrobaryon-modeling.md#tables-as-models) |
| `Tangent1D` | Mapped | [`Tangent1D`](astrobaryon-modeling.md) |
| `Trapezoid1D` | Mapped | [`Trapezoid1D`](astrobaryon-modeling.md) |
| `TrapezoidDisk2D` | Mapped | [`TrapezoidDisk2D`](astrobaryon-modeling.md) |
| `UnitsMapping` | Not provided | Parameters hold plain numbers, so a model's inputs have no units to map |
| `Voigt1D` | Mapped | [`Voigt1D`](astrobaryon-modeling.md) |
| `Zenithal` | Not provided | A base class of the projections: Baryon has no class inheritance. [`WCS`](astrobaryon-wcs.md) projects |
| `bind_bounding_box` | Not provided | As `ModelBoundingBox` |
| `bind_compound_bounding_box` | Not provided | As `ModelBoundingBox` |
| `compose_models_with_units` | Not provided | Parameters hold plain numbers, so models compose without units |
| `custom_model` | Not provided | A model of your own is [a struct with a fitting trait](astrobaryon-fitting.md#a-model-of-your-own) |
| `ellipse_extent` | Mapped | [`ellipse_extent`](astrobaryon-modeling.md#two-helpers) |
| `fix_inputs` | Mapped | [`fix_inputs`](astrobaryon-modeling.md) |
| `is_separable` | Mapped | [Models that give several values](astrobaryon-transforms.md#on-the-sky) |
| `leastsquare` | Not provided | The sum a fitter makes small; `((model(x) - y) ** 2).sum()` is that sum |
| `leastsquare_1d` | Not provided | As `leastsquare` |
| `leastsquare_2d` | Not provided | As `leastsquare` |
| `leastsquare_3d` | Not provided | As `leastsquare` |
| `parallel_fit_dask` | Not provided | Dask: fit each model in a [`prange`](parallel-loops.md) loop |
| `poly_map_domain` | Mapped | [`poly_map_domain`](astrobaryon-modeling.md#two-helpers) |
| `projcodes` | Mapped | [Models that give several values](astrobaryon-transforms.md#on-the-sky): a function, `projcodes()` |
| `separability_matrix` | Mapped | [Models that give several values](astrobaryon-transforms.md#on-the-sky) |
| `tabular_model` | Not provided | It makes a class while the program runs; [`Tabular1D` and `Tabular2D`](astrobaryon-modeling.md#tables-as-models) are there from the start |

## `astropy.nddata`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `BitFlagNameMap` | Not provided | A class made while the program runs; a [`dict[str, int]`](astrobaryon-nddata.md#blocks-and-flags) names the flags |
| `CCDData` | Mapped | [`CCDData`](astrobaryon-nddata.md#nddata-and-ccddata) |
| `Covariance` | Coming | Roadmap 4.2.15: arithmetic, uncertainty propagation and the other containers |
| `Cutout2D` | Mapped | [`Cutout2D`](astrobaryon-nddata.md) |
| `FlagCollection` | Coming | Roadmap 4.2.15: arithmetic, uncertainty propagation and the other containers |
| `IncompatibleUncertaintiesException` | Not provided | An error class: a function that raises `ValueError` today cannot raise another without breaking programs that catch it, which 1.0.0 promises not to do; catch `ValueError` |
| `InvalidBitFlag` | Not provided | The type of a flag in a `BitFlagNameMap`; a [`dict[str, int]`](astrobaryon-nddata.md#blocks-and-flags) holds plain integers |
| `InverseVariance` | Mapped | [`InverseVariance`](astrobaryon-nddata.md#nddata-and-ccddata) |
| `MissingDataAssociationException` | Not provided | An error class: an uncertainty here holds no link back to its image, so nothing could raise it |
| `NDArithmeticMixin` | Not provided | A base class: Baryon has no class inheritance, so each container is its own struct |
| `NDData` | Mapped | [`NDData`](astrobaryon-nddata.md#nddata-and-ccddata) |
| `NDDataArray` | Not provided | AstroPy keeps it for old programs; use [`NDData` or `CCDData`](astrobaryon-nddata.md) |
| `NDDataBase` | Not provided | A base class: Baryon has no class inheritance, so each container is its own struct |
| `NDDataRef` | Mapped | [`NDDataRef`](astrobaryon-nddata.md#images-without-a-unit) |
| `NDIOMixin` | Not provided | A base class: Baryon has no class inheritance, so each container is its own struct |
| `NDSlicingMixin` | Not provided | A base class: Baryon has no class inheritance, so each container is its own struct |
| `NDUncertainty` | Not provided | A base class: Baryon has no class inheritance, so [`Uncertainty`](astrobaryon-nddata.md#uncertainties) is one struct for every kind |
| `NoOverlapError` | Mapped | [`NoOverlapError`](astrobaryon-nddata.md#cutout2d) |
| `PartialOverlapError` | Mapped | [`PartialOverlapError`](astrobaryon-nddata.md#cutout2d) |
| `StdDevUncertainty` | Mapped | [`StdDevUncertainty`](astrobaryon-nddata.md#nddata-and-ccddata) |
| `UnknownUncertainty` | Mapped | [`UnknownUncertainty`](astrobaryon-nddata.md#uncertainties) |
| `VarianceUncertainty` | Mapped | [`VarianceUncertainty`](astrobaryon-nddata.md#nddata-and-ccddata) |
| `add_array` | Mapped | [`add_array`](astrobaryon-nddata.md#blocks-and-flags) |
| `bitfield_to_boolean_mask` | Mapped | [`bitfield_to_boolean_mask`](astrobaryon-nddata.md#blocks-and-flags) |
| `block_reduce` | Mapped | [`block_reduce`](astrobaryon-nddata.md#blocks-and-flags) |
| `block_replicate` | Mapped | [`block_replicate`](astrobaryon-nddata.md#blocks-and-flags) |
| `extend_bit_flag_map` | Not provided | It makes a class while the program runs; a [`dict[str, int]`](astrobaryon-nddata.md#blocks-and-flags) names the flags |
| `extract_array` | Mapped | [`extract_array`](astrobaryon-nddata.md) |
| `fits_ccddata_reader` | Mapped | [`fits_ccddata_reader`](astrobaryon-nddata.md#blocks-and-flags) |
| `fits_ccddata_writer` | Mapped | [`fits_ccddata_writer`](astrobaryon-nddata.md#blocks-and-flags) |
| `interpret_bit_flags` | Mapped | [`interpret_bit_flags`](astrobaryon-nddata.md#blocks-and-flags) |
| `overlap_slices` | Mapped | [`overlap_slices`](astrobaryon-nddata.md) |
| `reshape_as_blocks` | Mapped | [`reshape_as_blocks`](astrobaryon-nddata.md#blocks-and-flags) |
| `subpixel_indices` | Mapped | [`subpixel_indices`](astrobaryon-nddata.md#blocks-and-flags) |
| `support_nddata` | Not provided | A decorator that changes the arguments a function takes, which Baryon has no form for; pass `ccd.data` |
