# AstroPy coverage

Every public name of the AstroPy 8.0.3 subpackages AstroBaryon has started, and what Baryon has
for it. This is the coverage list of the [transition guide from AstroPy](astropy-transition.md):
the test `every_astropy_name_is_in_the_coverage_list` in
`crates/driver/tests/build/astropy_coverage.rs` fails when a name of
`tests/fixtures/astropy_names/public_names.txt`, which the recorder writes from AstroPy's
source, is missing here, so an AstroPy release that adds a name shows up as an entry to write.
The names are those in a literal `__all__` of AstroPy's source outside its tests, 867 of them,
in fourteen subpackages: `astropy.constants` to `astropy.nddata` below, and `astropy.stats` to
`astropy.wcs` on [AstroPy coverage: stats to wcs](astropy-coverage-stats-to-wcs.md). Another
subpackage, such as `astropy.table`, joins the list when the recorder's list of subpackages
grows.

Each name is one of:

- **Mapped**: built, with AstroPy's name; the link goes to its reference page.
- **Not yet built**: planned, in the roadmap row named.
- **Not provided**: left out, with the reason and what to use instead.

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
| `BoundsError` | Not yet built | Roadmap 4.2.4: a bad angle raises `ValueError` and an unknown site `KeyError` meanwhile |
| `CIRS` | Mapped | [`CIRS`](sky-coordinates.md) |
| `CartesianDifferential` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `CartesianRepresentation` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `CartesianRepresentationAttribute` | Not provided | A descriptor for a frame's attributes: each frame takes its attributes as `__init__` keywords |
| `CompositeTransform` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `ConvertError` | Not yet built | Roadmap 4.2.4: a bad angle raises `ValueError` and an unknown site `KeyError` meanwhile |
| `CoordinateAttribute` | Not provided | A descriptor for a frame's attributes: each frame takes its attributes as `__init__` keywords |
| `CoordinateFrameInfo` | Not provided | The `info` attribute of AstroPy's mixin columns: tables of coordinates are roadmap 4.2.6 |
| `CoordinateMatchResult` | Not yet built | Roadmap 4.2.4.5 |
| `CoordinateSearchResult` | Not yet built | Roadmap 4.2.4.5 |
| `CoordinateTransform` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `CustomBarycentricEcliptic` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `CylindricalDifferential` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `CylindricalRepresentation` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `DifferentialAttribute` | Not provided | A descriptor for a frame's attributes: each frame takes its attributes as `__init__` keywords |
| `Distance` | Not yet built | Roadmap 4.2.4; a distance is a `Quantity` of length meanwhile |
| `DynamicMatrixTransform` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `EarthLocation` | Mapped | [`EarthLocation`](angles-and-locations.md) |
| `EarthLocationAttribute` | Not provided | A descriptor for a frame's attributes: each frame takes its attributes as `__init__` keywords |
| `FK4` | Mapped | [`FK4`](sky-frames.md) |
| `FK4NoETerms` | Mapped | [`FK4NoETerms`](sky-frames.md) |
| `FK5` | Mapped | [`FK5`](sky-coordinates.md) |
| `FunctionTransform` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `FunctionTransformWithFiniteDifference` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `GCRS` | Mapped | [`GCRS`](sky-coordinates.md) |
| `GRS80GeodeticRepresentation` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `Galactic` | Mapped | [`Galactic`](sky-coordinates.md) |
| `GalacticLSR` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `Galactocentric` | Mapped | [`Galactocentric`](sky-frames.md) |
| `GenericFrame` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `GeocentricMeanEcliptic` | Mapped | [`GeocentricMeanEcliptic`](sky-frames.md) |
| `GeocentricTrueEcliptic` | Mapped | [`GeocentricTrueEcliptic`](sky-frames.md) |
| `HADec` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `HCRS` | Mapped | [`HCRS`](sky-frames.md) |
| `HeliocentricEclipticIAU76` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `HeliocentricMeanEcliptic` | Mapped | [`HeliocentricMeanEcliptic`](sky-frames.md) |
| `HeliocentricTrueEcliptic` | Mapped | [`HeliocentricTrueEcliptic`](sky-frames.md) |
| `ICRS` | Mapped | [`ICRS`](sky-coordinates.md) |
| `ITRS` | Mapped | [`ITRS`](sky-coordinates.md) |
| `IllegalHourError` | Not yet built | Roadmap 4.2.4: a bad angle raises `ValueError` and an unknown site `KeyError` meanwhile |
| `IllegalHourWarning` | Mapped | [`IllegalHourWarning`](angles-and-locations.md) |
| `IllegalMinuteError` | Not yet built | Roadmap 4.2.4: a bad angle raises `ValueError` and an unknown site `KeyError` meanwhile |
| `IllegalMinuteWarning` | Mapped | [`IllegalMinuteWarning`](angles-and-locations.md) |
| `IllegalSecondError` | Not yet built | Roadmap 4.2.4: a bad angle raises `ValueError` and an unknown site `KeyError` meanwhile |
| `IllegalSecondWarning` | Mapped | [`IllegalSecondWarning`](angles-and-locations.md) |
| `LSR` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `LSRD` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `LSRK` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `Latitude` | Mapped | [`Latitude`](angles-and-locations.md) |
| `Longitude` | Mapped | [`Longitude`](angles-and-locations.md) |
| `NonRotationTransformationError` | Not yet built | Roadmap 4.2.4: a bad angle raises `ValueError` and an unknown site `KeyError` meanwhile |
| `NonRotationTransformationWarning` | Not provided | A warning class: nothing here gives it |
| `PhysicsSphericalDifferential` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `PhysicsSphericalRepresentation` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `PrecessedGeocentric` | Mapped | [`PrecessedGeocentric`](sky-frames.md) |
| `QuantityAttribute` | Not provided | A descriptor for a frame's attributes: each frame takes its attributes as `__init__` keywords |
| `RadialDifferential` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `RadialRepresentation` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `RangeError` | Not yet built | Roadmap 4.2.4: a bad angle raises `ValueError` and an unknown site `KeyError` meanwhile |
| `RepresentationMapping` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `SkyCoord` | Mapped | [`SkyCoord`](sky-coordinates.md) |
| `SkyCoordInfo` | Not provided | The `info` attribute of AstroPy's mixin columns: tables of coordinates are roadmap 4.2.6 |
| `SkyOffsetFrame` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `SpectralCoord` | Not yet built | Roadmap 4.2.4: spectral and Stokes coordinates |
| `SpectralQuantity` | Not yet built | Roadmap 4.2.4: spectral and Stokes coordinates |
| `SphericalCosLatDifferential` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `SphericalDifferential` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `SphericalRepresentation` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `StaticMatrixTransform` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `StokesCoord` | Not yet built | Roadmap 4.2.4: spectral and Stokes coordinates |
| `StokesSymbol` | Not yet built | Roadmap 4.2.4: spectral and Stokes coordinates |
| `Supergalactic` | Mapped | [`Supergalactic`](sky-frames.md) |
| `TEME` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `TETE` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `TimeAttribute` | Not provided | A descriptor for a frame's attributes: each frame takes its attributes as `__init__` keywords |
| `TransformGraph` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `UnitSphericalCosLatDifferential` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `UnitSphericalDifferential` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `UnitSphericalRepresentation` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `UnknownSiteException` | Not yet built | Roadmap 4.2.4: a bad angle raises `ValueError` and an unknown site `KeyError` meanwhile |
| `WGS72GeodeticRepresentation` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `WGS84GeodeticRepresentation` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `angular_separation` | Not yet built | Roadmap 4.2.4; `SkyCoord.separation`, `position_angle` and `from_name` do the coordinate's own forms |
| `cartesian_to_spherical` | Not yet built | Roadmap 4.2.4; `SkyCoord.separation`, `position_angle` and `from_name` do the coordinate's own forms |
| `concatenate` | Not yet built | Roadmap 4.2.4; `SkyCoord.separation`, `position_angle` and `from_name` do the coordinate's own forms |
| `concatenate_representations` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `custom_stokes_symbol_mapping` | Not yet built | Roadmap 4.2.4: spectral and Stokes coordinates |
| `frame_transform_graph` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `galactocentric_frame_defaults` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `get_body` | Mapped | [`get_body`](sky-coordinates.md) |
| `get_body_barycentric` | Mapped | [`get_body_barycentric`](sky-bodies.md#where-a-body-is-from-the-barycentre); always in au |
| `get_body_barycentric_posvel` | Mapped | [`get_body_barycentric_posvel`](sky-bodies.md#where-a-body-is-from-the-barycentre); always in au and au a day |
| `get_constellation` | Not yet built | Roadmap 4.2.4; `SkyCoord.separation`, `position_angle` and `from_name` do the coordinate's own forms |
| `get_icrs_coordinates` | Not yet built | Roadmap 4.2.4; `SkyCoord.separation`, `position_angle` and `from_name` do the coordinate's own forms |
| `get_sun` | Mapped | [`get_sun`](sky-coordinates.md) |
| `golden_spiral_grid` | Not yet built | Roadmap 4.2.4; `SkyCoord.separation`, `position_angle` and `from_name` do the coordinate's own forms |
| `is_rotation_or_reflection` | Not yet built | Roadmap 4.2.4; `SkyCoord.separation`, `position_angle` and `from_name` do the coordinate's own forms |
| `make_transform_graph_docs` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `match_coordinates_3d` | Not yet built | Roadmap 4.2.4; `match_coordinates_sky` matches by angle |
| `match_coordinates_sky` | Mapped | [Matching catalogs](sky-matching.md) |
| `offset_by` | Not yet built | Roadmap 4.2.4; `SkyCoord.separation`, `position_angle` and `from_name` do the coordinate's own forms |
| `position_angle` | Not yet built | Roadmap 4.2.4; `SkyCoord.separation`, `position_angle` and `from_name` do the coordinate's own forms |
| `rotation_matrix` | Not yet built | Roadmap 4.2.4; `SkyCoord.separation`, `position_angle` and `from_name` do the coordinate's own forms |
| `search_around_3d` | Not yet built | Roadmap 4.2.4; `search_around_sky` searches by angle |
| `search_around_sky` | Mapped | [Matching catalogs](sky-matching.md) |
| `solar_system_ephemeris` | Not provided | Program-wide state; the settings file's `solar_system_ephemeris` line and `get_body`'s `ephemeris=` name the file ([JPL ephemeris files](jpl-ephemeris.md)) |
| `spherical_to_cartesian` | Not yet built | Roadmap 4.2.4; `SkyCoord.separation`, `position_angle` and `from_name` do the coordinate's own forms |
| `uniform_spherical_random_surface` | Not yet built | Roadmap 4.2.4; `SkyCoord.separation`, `position_angle` and `from_name` do the coordinate's own forms |
| `uniform_spherical_random_volume` | Not yet built | Roadmap 4.2.4; `SkyCoord.separation`, `position_angle` and `from_name` do the coordinate's own forms |

## `astropy.cosmology`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `BaryonComponent` | Not provided | A trait or mixin class: Baryon has no class inheritance, so every model is one `FLRW` struct with all their methods |
| `CosmoMeta` | Not provided | Machinery for defining a cosmology class: the models are a closed set, each parameter a field of `FLRW` |
| `Cosmology` | Not provided | A trait or mixin class: Baryon has no class inheritance, so every model is one `FLRW` struct with all their methods |
| `CosmologyError` | Mapped | [`CosmologyError`](astrobaryon-cosmology.md) |
| `CosmologyFromFormat` | Not yet built | Roadmap 4.2.8: reading and writing cosmologies in files and other forms |
| `CosmologyRead` | Not yet built | Roadmap 4.2.8: reading and writing cosmologies in files and other forms |
| `CosmologyToFormat` | Not yet built | Roadmap 4.2.8: reading and writing cosmologies in files and other forms |
| `CosmologyWrite` | Not yet built | Roadmap 4.2.8: reading and writing cosmologies in files and other forms |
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
| `convert_registry` | Not yet built | Roadmap 4.2.8: reading and writing cosmologies in files and other forms |
| `cosmology_equal` | Not yet built | Roadmap 4.2.8 |
| `default_cosmology` | Not yet built | Roadmap 4.2.8; name the set, `Planck18()`, meanwhile |
| `dimensionless_redshift` | Not yet built | Roadmap 4.2.3: equivalencies |
| `ellipkinc` | Not provided | SciPy functions AstroPy re-exports for its own use: Baryon's `special` and `integrate` modules have them |
| `hyp2f1` | Not provided | SciPy functions AstroPy re-exports for its own use: Baryon's `special` and `integrate` modules have them |
| `io` | Not yet built | Roadmap 4.2.8: reading and writing cosmologies in files and other forms |
| `littleh` | Not yet built | Roadmap 4.2.3: equivalencies |
| `mrt_identify` | Not yet built | Roadmap 4.2.8: reading and writing cosmologies in files and other forms |
| `quad` | Not provided | SciPy functions AstroPy re-exports for its own use: Baryon's `special` and `integrate` modules have them |
| `read_mrt` | Not yet built | Roadmap 4.2.8: reading and writing cosmologies in files and other forms |
| `readwrite_registry` | Not yet built | Roadmap 4.2.8: reading and writing cosmologies in files and other forms |
| `realizations` | Not provided | The list and module of built-in sets: each set is a function of `astrobaryon.cosmology`, `Planck18()` |
| `redshift` | Not yet built | Roadmap 4.2.3: equivalencies |
| `redshift_distance` | Not yet built | Roadmap 4.2.3: equivalencies |
| `redshift_hubble` | Not yet built | Roadmap 4.2.3: equivalencies |
| `redshift_temperature` | Not yet built | Roadmap 4.2.3: equivalencies |
| `traits` | Not provided | A submodule: its names are listed under their own entries |
| `units` | Not provided | A submodule: its names are listed under their own entries |
| `validate_non_negative` | Not provided | Machinery for defining a cosmology class: the models are a closed set, each parameter a field of `FLRW` |
| `validate_to_float` | Not provided | Machinery for defining a cosmology class: the models are a closed set, each parameter a field of `FLRW` |
| `validate_to_scalar` | Not provided | Machinery for defining a cosmology class: the models are a closed set, each parameter a field of `FLRW` |
| `validate_with_unit` | Not provided | Machinery for defining a cosmology class: the models are a closed set, each parameter a field of `FLRW` |
| `w0waCDM` | Mapped | [`w0waCDM`](astrobaryon-cosmology.md) |
| `w0wzCDM` | Mapped | [`w0wzCDM`](astrobaryon-cosmology.md) |
| `wCDM` | Mapped | [`wCDM`](astrobaryon-cosmology.md) |
| `with_H0` | Not yet built | Roadmap 4.2.3: equivalencies |
| `with_redshift` | Not yet built | Roadmap 4.2.3: equivalencies |
| `wpwaCDM` | Mapped | [`wpwaCDM`](astrobaryon-cosmology.md) |
| `write_mrt` | Not yet built | Roadmap 4.2.8: reading and writing cosmologies in files and other forms |
| `z_at_value` | Not provided | A function taking a bound method: Baryon cannot pass one yet, so it is a method, `cosmo.z_at_value("age", 2.0 * u.Gyr)` ([For AstroPy users](astrobaryon-cosmology.md#for-astropy-users)) |

## `astropy.io.fits`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `BITPIX2DTYPE` | Not provided | NumPy dtype tables: an array's element type gives its `BITPIX` ([FITS files](data-files.md#fits-files)) |
| `BinTableHDU` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `Card` | Mapped | [FITS headers](fits-headers.md#index-access-comments-and-cards): `fits.Card`, `value` typed by the context (card 206) |
| `ColDefs` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `Column` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `CompImageHDU` | Mapped | [`CompImageHDU`](fits-compressed.md#compressed-images) |
| `CompImageHeader` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `CompImageSection` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `DELAYED` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `DTYPE2BITPIX` | Not provided | NumPy dtype tables: an array's element type gives its `BITPIX` ([FITS files](data-files.md#fits-files)) |
| `Delayed` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `ExtensionHDU` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `FITSDiff` | Not yet built | Roadmap 4.2.5: comparing files |
| `FitsHDU` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `Group` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `GroupData` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `GroupsHDU` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `Gzip1` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](fits-compressed.md#compressed-images)) |
| `Gzip2` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](fits-compressed.md#compressed-images)) |
| `HCompress1` | Not yet built | Roadmap 4.2.5.4 |
| `HDUDiff` | Not yet built | Roadmap 4.2.5: comparing files |
| `HDUList` | Mapped | [`HDUList`](data-files.md#opening-a-file), from `fits.open`, for reading |
| `HeaderDiff` | Not yet built | Roadmap 4.2.5: comparing files |
| `ImageDataDiff` | Not yet built | Roadmap 4.2.5: comparing files |
| `ImageHDU` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `InvalidHDUException` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `NoCompress` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](fits-compressed.md#compressed-images)) |
| `NonstandardExtHDU` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `PLIO1` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](fits-compressed.md#compressed-images)) |
| `PrimaryHDU` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `Quantize` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](fits-compressed.md#compressed-images)) |
| `RawDataDiff` | Not yet built | Roadmap 4.2.5: comparing files |
| `Rice1` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](fits-compressed.md#compressed-images)) |
| `Section` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `StreamingHDU` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `TableDataDiff` | Not yet built | Roadmap 4.2.5: comparing files |
| `TableHDU` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `Undefined` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `_CompBinTableHDU` | Not provided | Private: the name starts with `_` |
| `_bintable_header_to_image_header` | Not provided | Private: the name starts with `_` |
| `_image_header_to_empty_bintable` | Not provided | Private: the name starts with `_` |
| `_validate_tile_shape` | Not provided | Private: the name starts with `_` |
| `append` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `compress_image_data` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](fits-compressed.md#compressed-images)) |
| `decompress_image_data_section` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](fits-compressed.md#compressed-images)) |
| `delval` | Mapped | [`delval`](data-files.md#changing-and-listing-a-file) |
| `fitsopen` | Mapped | [`fitsopen`](data-files.md#opening-a-file) |
| `getdata` | Mapped | [`getdata`](data-files.md#fits-files) |
| `getheader` | Mapped | [`getheader`](data-files.md#fits-files) |
| `getval` | Mapped | [`getval`](data-files.md#changing-and-listing-a-file) |
| `info` | Mapped | [`info`](data-files.md#changing-and-listing-a-file) |
| `printdiff` | Not yet built | Roadmap 4.2.5: comparing files |
| `register_hdu` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `setval` | Mapped | [`setval`](data-files.md#changing-and-listing-a-file) |
| `table_to_hdu` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `tabledump` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `tableload` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `unregister_hdu` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `update` | Not yet built | Roadmap 4.2.5: HDUs made or changed in the program; `fits.open`, `getdata`, `getheader` and `writeto` read and write meanwhile |
| `writeto` | Mapped | [`writeto`](data-files.md#fits-files) |

## `astropy.modeling`

The names of `astropy.modeling` and its modules `models`, `fitting`, `physical_models` and the rest.

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `AffineTransformation2D` | Not yet built | Roadmap 4.2.7.7, with models of several values |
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
| `Conic` | Not yet built | Roadmap 4.2.7: projections as models, which give two values; [`WCS`](astrobaryon-wcs.md) projects meanwhile |
| `Const1D` | Mapped | [`Const1D`](astrobaryon-modeling.md) |
| `Const2D` | Mapped | [`Const2D`](astrobaryon-modeling.md) |
| `Cosine1D` | Mapped | [`Cosine1D`](astrobaryon-modeling.md) |
| `Cylindrical` | Not yet built | Roadmap 4.2.7: projections as models, which give two values; [`WCS`](astrobaryon-wcs.md) projects meanwhile |
| `Disk2D` | Mapped | [`Disk2D`](astrobaryon-modeling.md) |
| `DogBoxLSQFitter` | Not yet built | Roadmap 4.2.7; `TRFLSQFitter` fits the same models meanwhile |
| `Drude1D` | Mapped | [`Drude1D`](astrobaryon-modeling.md) |
| `Ellipse2D` | Mapped | [`Ellipse2D`](astrobaryon-modeling.md) |
| `EulerAngleRotation` | Not yet built | Roadmap 4.2.7.7, with models of several values |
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
| `HEALPix` | Not yet built | Roadmap 4.2.7: projections as models, which give two values; [`WCS`](astrobaryon-wcs.md) projects meanwhile |
| `Hermite1D` | Mapped | [`Hermite1D`](astrobaryon-modeling.md) |
| `Hermite2D` | Not yet built | Roadmap 4.2.7: AstroPy 8.0.3's values differ from the Hermite series its own `fit_deriv` describes from a `y_degree` of 2, so it waits for AstroPy's fix |
| `Identity` | Not yet built | Roadmap 4.2.7.7, with models of several values |
| `InputParameterError` | Not provided | A parameter a model cannot take stops the program with a message |
| `InverseSIP` | Not yet built | Roadmap 4.2.7.7, with models of several values |
| `JointFitter` | Not provided | Needs parameters linked by name at run time; fit a model of your own that holds both |
| `KingProjectedAnalytic1D` | Mapped | [`KingProjectedAnalytic1D`](astrobaryon-modeling.md) |
| `LMLSQFitter` | Not yet built | Roadmap 4.2.7; `LevMarLSQFitter` runs the same method meanwhile |
| `Legendre1D` | Mapped | [`Legendre1D`](astrobaryon-modeling.md) |
| `Legendre2D` | Mapped | [`Legendre2D`](astrobaryon-modeling.md) |
| `LevMarLSQFitter` | Mapped | [`LevMarLSQFitter`](astrobaryon-fitting.md) |
| `Linear1D` | Mapped | [`Linear1D`](astrobaryon-modeling.md) |
| `LinearLSQFitter` | Mapped | [`LinearLSQFitter`](astrobaryon-fitting.md) |
| `LogParabola1D` | Mapped | [`LogParabola1D`](astrobaryon-modeling.md) |
| `Logarithmic1D` | Mapped | [`Logarithmic1D`](astrobaryon-modeling.md) |
| `Lorentz1D` | Mapped | [`Lorentz1D`](astrobaryon-modeling.md) |
| `Lorentz2D` | Mapped | [`Lorentz2D`](astrobaryon-modeling.md) |
| `Mapping` | Not yet built | Roadmap 4.2.7.7, with models of several values |
| `Model` | Not provided | A base class: Baryon has no class inheritance, so each model is its own struct, with the traits `Fittable1DModel` and `Fittable2DModel` |
| `ModelBoundingBox` | Not provided | Boxes that limit where a model is evaluated are not provided: call the model where you need it |
| `ModelDefinitionError` | Not provided | A model's definition is checked when it is compiled |
| `ModelLinearityError` | Not provided | `LinearLSQFitter` takes a model with the trait `Linear1DModel` or `Linear2DModel`, checked when it is compiled |
| `ModelsError` | Not provided | Raised for sets of models, which Baryon does not have: fit each model in a loop |
| `Moffat1D` | Mapped | [`Moffat1D`](astrobaryon-modeling.md) |
| `Moffat2D` | Mapped | [`Moffat2D`](astrobaryon-modeling.md) |
| `Multiply` | Mapped | [`Multiply`](astrobaryon-modeling.md) |
| `NFW` | Not yet built | Roadmap 4.2.7, with parameters that have units |
| `Optimization` | Not provided | A base class: Baryon has no class inheritance, so each fitter runs its own search |
| `OrthoPolynomialBase` | Not provided | A base class: Baryon has no class inheritance, so each series is its own struct |
| `Parameter` | Mapped | [`Parameter`](astrobaryon-modeling.md) |
| `ParameterError` | Not provided | A parameter a model cannot take stops the program with a message |
| `Pix2SkyProjection` | Not yet built | Roadmap 4.2.7: projections as models, which give two values; [`WCS`](astrobaryon-wcs.md) projects meanwhile |
| `Planar2D` | Mapped | [`Planar2D`](astrobaryon-modeling.md) |
| `Plummer1D` | Mapped | [`Plummer1D`](astrobaryon-modeling.md) |
| `Polynomial1D` | Mapped | [`Polynomial1D`](astrobaryon-modeling.md) |
| `Polynomial2D` | Mapped | [`Polynomial2D`](astrobaryon-modeling.md) |
| `PolynomialModel` | Not provided | A base class: Baryon has no class inheritance, so each polynomial is its own struct |
| `PowerLaw1D` | Mapped | [`PowerLaw1D`](astrobaryon-modeling.md) |
| `Projection` | Not yet built | Roadmap 4.2.7: projections as models, which give two values; [`WCS`](astrobaryon-wcs.md) projects meanwhile |
| `PseudoConic` | Not yet built | Roadmap 4.2.7: projections as models, which give two values; [`WCS`](astrobaryon-wcs.md) projects meanwhile |
| `PseudoCylindrical` | Not yet built | Roadmap 4.2.7: projections as models, which give two values; [`WCS`](astrobaryon-wcs.md) projects meanwhile |
| `QuadCube` | Not yet built | Roadmap 4.2.7: projections as models, which give two values; [`WCS`](astrobaryon-wcs.md) projects meanwhile |
| `RedshiftScaleFactor` | Mapped | [`RedshiftScaleFactor`](astrobaryon-modeling.md) |
| `RickerWavelet1D` | Mapped | [`RickerWavelet1D`](astrobaryon-modeling.md) |
| `RickerWavelet2D` | Mapped | [`RickerWavelet2D`](astrobaryon-modeling.md) |
| `Ring2D` | Mapped | [`Ring2D`](astrobaryon-modeling.md) |
| `RotateCelestial2Native` | Not yet built | Roadmap 4.2.7.7, with models of several values |
| `RotateNative2Celestial` | Not yet built | Roadmap 4.2.7.7, with models of several values |
| `Rotation2D` | Not yet built | Roadmap 4.2.7.7, with models of several values |
| `RotationSequence3D` | Not yet built | Roadmap 4.2.7.7, with models of several values |
| `SIP` | Not yet built | Roadmap 4.2.7.7, with models of several values |
| `SLSQP` | Not provided | The search inside `SLSQPLSQFitter`, not called by itself |
| `SLSQPLSQFitter` | Not yet built | Roadmap 4.2.7; `TRFLSQFitter` fits the same models meanwhile |
| `Scale` | Mapped | [`Scale`](astrobaryon-modeling.md) |
| `Schechter1D` | Mapped | [`Schechter1D`](astrobaryon-modeling.md) |
| `Sersic1D` | Mapped | [`Sersic1D`](astrobaryon-modeling.md) |
| `Sersic2D` | Mapped | [`Sersic2D`](astrobaryon-modeling.md) |
| `Shift` | Mapped | [`Shift`](astrobaryon-modeling.md) |
| `Simplex` | Not provided | The search inside [`SimplexLSQFitter`](astrobaryon-fitting.md#the-simplex); `optimize.minimize` with `method="Nelder-Mead"` runs it on any function |
| `SimplexLSQFitter` | Mapped | [`SimplexLSQFitter`](astrobaryon-fitting.md) |
| `Sine1D` | Mapped | [`Sine1D`](astrobaryon-modeling.md) |
| `Sky2PixProjection` | Not yet built | Roadmap 4.2.7: projections as models, which give two values; [`WCS`](astrobaryon-wcs.md) projects meanwhile |
| `SmoothlyBrokenPowerLaw1D` | Mapped | [`SmoothlyBrokenPowerLaw1D`](astrobaryon-modeling.md) |
| `SphericalRotationSequence` | Not yet built | Roadmap 4.2.7.7, with models of several values |
| `Spline1D` | Not yet built | Roadmap 4.2.7; SciPy's splines are in [`interpolate`](interpolation.md) meanwhile |
| `SplineExactKnotsFitter` | Not yet built | Roadmap 4.2.7; SciPy's splines are in [`interpolate`](interpolation.md) meanwhile |
| `SplineInterpolateFitter` | Not yet built | Roadmap 4.2.7; SciPy's splines are in [`interpolate`](interpolation.md) meanwhile |
| `SplineSmoothingFitter` | Not yet built | Roadmap 4.2.7; SciPy's splines are in [`interpolate`](interpolation.md) meanwhile |
| `SplineSplrepFitter` | Not yet built | Roadmap 4.2.7; SciPy's splines are in [`interpolate`](interpolation.md) meanwhile |
| `TRFLSQFitter` | Mapped | [`TRFLSQFitter`](astrobaryon-fitting.md) |
| `Tabular1D` | Not yet built | Roadmap 4.2.7 |
| `Tabular2D` | Not yet built | Roadmap 4.2.7 |
| `Tangent1D` | Mapped | [`Tangent1D`](astrobaryon-modeling.md) |
| `Trapezoid1D` | Mapped | [`Trapezoid1D`](astrobaryon-modeling.md) |
| `TrapezoidDisk2D` | Mapped | [`TrapezoidDisk2D`](astrobaryon-modeling.md) |
| `UnitsMapping` | Not provided | Parameters hold plain numbers, so a model's inputs have no units to map |
| `Voigt1D` | Mapped | [`Voigt1D`](astrobaryon-modeling.md) |
| `Zenithal` | Not yet built | Roadmap 4.2.7: projections as models, which give two values; [`WCS`](astrobaryon-wcs.md) projects meanwhile |
| `bind_bounding_box` | Not provided | As `ModelBoundingBox` |
| `bind_compound_bounding_box` | Not provided | As `ModelBoundingBox` |
| `compose_models_with_units` | Not provided | Parameters hold plain numbers, so models compose without units |
| `custom_model` | Not provided | A model of your own is [a struct with a fitting trait](astrobaryon-fitting.md#a-model-of-your-own) |
| `ellipse_extent` | Not yet built | Roadmap 4.2.7 |
| `fix_inputs` | Mapped | [`fix_inputs`](astrobaryon-modeling.md) |
| `is_separable` | Not yet built | Roadmap 4.2.7.7, with models of several values |
| `leastsquare` | Not provided | The sum a fitter makes small; `((model(x) - y) ** 2).sum()` is that sum |
| `leastsquare_1d` | Not provided | As `leastsquare` |
| `leastsquare_2d` | Not provided | As `leastsquare` |
| `leastsquare_3d` | Not provided | As `leastsquare` |
| `parallel_fit_dask` | Not provided | Dask: fit each model in a [`prange`](parallel-loops.md) loop |
| `poly_map_domain` | Not yet built | Roadmap 4.2.7 |
| `projcodes` | Not yet built | Roadmap 4.2.7: projections as models, which give two values; [`WCS`](astrobaryon-wcs.md) projects meanwhile |
| `separability_matrix` | Not yet built | Roadmap 4.2.7.7, with models of several values |
| `tabular_model` | Not yet built | Roadmap 4.2.7 |

## `astropy.nddata`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `BitFlagNameMap` | Not provided | A class made while the program runs; a [`dict[str, int]`](astrobaryon-nddata.md#blocks-and-flags) names the flags |
| `CCDData` | Mapped | [`CCDData`](astrobaryon-nddata.md#nddata-and-ccddata) |
| `Covariance` | Not yet built | Roadmap 4.2.15: arithmetic, uncertainty propagation and the other containers |
| `Cutout2D` | Mapped | [`Cutout2D`](astrobaryon-nddata.md) |
| `FlagCollection` | Not yet built | Roadmap 4.2.15: arithmetic, uncertainty propagation and the other containers |
| `IncompatibleUncertaintiesException` | Not yet built | Roadmap 4.2.15: arithmetic, uncertainty propagation and the other containers |
| `InvalidBitFlag` | Not provided | The type of a flag in a `BitFlagNameMap`; a [`dict[str, int]`](astrobaryon-nddata.md#blocks-and-flags) holds plain integers |
| `InverseVariance` | Mapped | [`InverseVariance`](astrobaryon-nddata.md#nddata-and-ccddata) |
| `MissingDataAssociationException` | Not yet built | Roadmap 4.2.15: arithmetic, uncertainty propagation and the other containers |
| `NDArithmeticMixin` | Not provided | A base class: Baryon has no class inheritance, so each container is its own struct |
| `NDData` | Mapped | [`NDData`](astrobaryon-nddata.md#nddata-and-ccddata) |
| `NDDataArray` | Not yet built | Roadmap 4.2.15: arithmetic, uncertainty propagation and the other containers |
| `NDDataBase` | Not provided | A base class: Baryon has no class inheritance, so each container is its own struct |
| `NDDataRef` | Not yet built | Roadmap 4.2.15: arithmetic, uncertainty propagation and the other containers |
| `NDIOMixin` | Not provided | A base class: Baryon has no class inheritance, so each container is its own struct |
| `NDSlicingMixin` | Not provided | A base class: Baryon has no class inheritance, so each container is its own struct |
| `NDUncertainty` | Not provided | A base class: Baryon has no class inheritance, so [`Uncertainty`](astrobaryon-nddata.md#uncertainties) is one struct for every kind |
| `NoOverlapError` | Not yet built | Roadmap 4.2.15: `extract_array` and `Cutout2D` raise `ValueError` with AstroPy's message meanwhile |
| `PartialOverlapError` | Not yet built | Roadmap 4.2.15: `extract_array` and `Cutout2D` raise `ValueError` with AstroPy's message meanwhile |
| `StdDevUncertainty` | Mapped | [`StdDevUncertainty`](astrobaryon-nddata.md#nddata-and-ccddata) |
| `UnknownUncertainty` | Not yet built | Roadmap 4.2.15: arithmetic, uncertainty propagation and the other containers |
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
