# AstroPy coverage

Every public name of the AstroPy 8.0.3 subpackages AstroBaryon has started, and what Baryon has
for it. This is the coverage list of the [transition guide from AstroPy](astropy-transition.md):
the test `every_astropy_name_is_in_the_coverage_list` in
`crates/driver/tests/build/astropy_coverage.rs` fails when a name of
`tests/fixtures/astropy_names/public_names.txt`, which the recorder writes from AstroPy's
source, is missing here, so an AstroPy release that adds a name shows up as an entry to write.
The names are those in a literal `__all__` of AstroPy's source outside its tests, 738 of them,
in the thirteen subpackages below. Another subpackage, such as `astropy.table`, joins the list
when the recorder's list of subpackages grows.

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
| `AiryDisk2DKernel` | Not yet built | Roadmap 4.2.9 |
| `Box1DKernel` | Mapped | [`Box1DKernel`](astrobaryon-convolution.md) |
| `Box2DKernel` | Mapped | [`Box2DKernel`](astrobaryon-convolution.md) |
| `CustomKernel` | Mapped | [`CustomKernel`](astrobaryon-convolution.md) |
| `Gaussian1DKernel` | Mapped | [`Gaussian1DKernel`](astrobaryon-convolution.md) |
| `Gaussian2DKernel` | Mapped | [`Gaussian2DKernel`](astrobaryon-convolution.md) |
| `Kernel` | Not provided | A base class: Baryon has no class inheritance, so each kernel is its own struct, with `Kernel1D` and `Kernel2D` for any array |
| `Kernel1D` | Mapped | [`Kernel1D`](astrobaryon-convolution.md) |
| `Kernel2D` | Mapped | [`Kernel2D`](astrobaryon-convolution.md) |
| `KernelArithmeticError` | Not yet built | Roadmap 4.2.9, with kernel arithmetic |
| `KernelError` | Not yet built | Roadmap 4.2.9, with kernel arithmetic |
| `KernelSizeError` | Mapped | [`KernelSizeError`](astrobaryon-convolution.md) |
| `Model1DKernel` | Not yet built | Roadmap 4.2.9 |
| `Model2DKernel` | Not yet built | Roadmap 4.2.9 |
| `Moffat2DKernel` | Not yet built | Roadmap 4.2.9 |
| `RickerWavelet1DKernel` | Not yet built | Roadmap 4.2.9 |
| `RickerWavelet2DKernel` | Not yet built | Roadmap 4.2.9 |
| `Ring2DKernel` | Not yet built | Roadmap 4.2.9 |
| `Tophat2DKernel` | Mapped | [`Tophat2DKernel`](astrobaryon-convolution.md) |
| `Trapezoid1DKernel` | Not yet built | Roadmap 4.2.9 |
| `TrapezoidDisk2DKernel` | Not yet built | Roadmap 4.2.9 |
| `discretize_model` | Not yet built | Roadmap 4.2.9 |
| `kernel_arithmetics` | Not yet built | Roadmap 4.2.9 |

## `astropy.coordinates`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `AffineTransform` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `AltAz` | Mapped | [`AltAz`](sky-coordinates.md) |
| `Angle` | Mapped | [`Angle`](angles-and-locations.md) |
| `Attribute` | Not provided | A descriptor for a frame's attributes: each frame takes its attributes as `__init__` keywords |
| `BarycentricMeanEcliptic` | Mapped | [`BarycentricMeanEcliptic`](sky-coordinates.md) |
| `BarycentricTrueEcliptic` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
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
| `FK4` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `FK4NoETerms` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `FK5` | Mapped | [`FK5`](sky-coordinates.md) |
| `FunctionTransform` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `FunctionTransformWithFiniteDifference` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `GCRS` | Mapped | [`GCRS`](sky-coordinates.md) |
| `GRS80GeodeticRepresentation` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `Galactic` | Mapped | [`Galactic`](sky-coordinates.md) |
| `GalacticLSR` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `Galactocentric` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `GenericFrame` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `GeocentricMeanEcliptic` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `GeocentricTrueEcliptic` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `HADec` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `HCRS` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `HeliocentricEclipticIAU76` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `HeliocentricMeanEcliptic` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `HeliocentricTrueEcliptic` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `ICRS` | Mapped | [`ICRS`](sky-coordinates.md) |
| `ITRS` | Mapped | [`ITRS`](sky-coordinates.md) |
| `IllegalHourError` | Not yet built | Roadmap 4.2.4: a bad angle raises `ValueError` and an unknown site `KeyError` meanwhile |
| `IllegalHourWarning` | Not provided | A warning class: Baryon has no run-time warnings |
| `IllegalMinuteError` | Not yet built | Roadmap 4.2.4: a bad angle raises `ValueError` and an unknown site `KeyError` meanwhile |
| `IllegalMinuteWarning` | Not provided | A warning class: Baryon has no run-time warnings |
| `IllegalSecondError` | Not yet built | Roadmap 4.2.4: a bad angle raises `ValueError` and an unknown site `KeyError` meanwhile |
| `IllegalSecondWarning` | Not provided | A warning class: Baryon has no run-time warnings |
| `LSR` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `LSRD` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `LSRK` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
| `Latitude` | Mapped | [`Latitude`](angles-and-locations.md) |
| `Longitude` | Mapped | [`Longitude`](angles-and-locations.md) |
| `NonRotationTransformationError` | Not yet built | Roadmap 4.2.4: a bad angle raises `ValueError` and an unknown site `KeyError` meanwhile |
| `NonRotationTransformationWarning` | Not provided | A warning class: Baryon has no run-time warnings |
| `PhysicsSphericalDifferential` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `PhysicsSphericalRepresentation` | Not yet built | Roadmap 4.2.4: representations; `SkyCoord` gives `x`, `y`, `z`, `unit_vector` and the spherical parts meanwhile |
| `PrecessedGeocentric` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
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
| `Supergalactic` | Not yet built | Roadmap 4.2.4: the frames beyond the prototype's closed set |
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
| `get_body_barycentric` | Not yet built | Roadmap 4.2.4.7 |
| `get_body_barycentric_posvel` | Not yet built | Roadmap 4.2.4.7 |
| `get_constellation` | Not yet built | Roadmap 4.2.4; `SkyCoord.separation`, `position_angle` and `from_name` do the coordinate's own forms |
| `get_icrs_coordinates` | Not yet built | Roadmap 4.2.4; `SkyCoord.separation`, `position_angle` and `from_name` do the coordinate's own forms |
| `get_sun` | Mapped | [`get_sun`](sky-coordinates.md) |
| `golden_spiral_grid` | Not yet built | Roadmap 4.2.4; `SkyCoord.separation`, `position_angle` and `from_name` do the coordinate's own forms |
| `is_rotation_or_reflection` | Not yet built | Roadmap 4.2.4; `SkyCoord.separation`, `position_angle` and `from_name` do the coordinate's own forms |
| `make_transform_graph_docs` | Not provided | The transform graph: the frames are a closed set that `transform_to` connects directly (roadmap 4.2.4.2), so a program cannot add a frame or a transform |
| `match_coordinates_3d` | Not yet built | Roadmap 4.2.4.5 |
| `match_coordinates_sky` | Not yet built | Roadmap 4.2.4.5 |
| `offset_by` | Not yet built | Roadmap 4.2.4; `SkyCoord.separation`, `position_angle` and `from_name` do the coordinate's own forms |
| `position_angle` | Not yet built | Roadmap 4.2.4; `SkyCoord.separation`, `position_angle` and `from_name` do the coordinate's own forms |
| `rotation_matrix` | Not yet built | Roadmap 4.2.4; `SkyCoord.separation`, `position_angle` and `from_name` do the coordinate's own forms |
| `search_around_3d` | Not yet built | Roadmap 4.2.4.5 |
| `search_around_sky` | Not yet built | Roadmap 4.2.4.5 |
| `solar_system_ephemeris` | Not yet built | Roadmap 4.2.4.7 |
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
| `BinTableHDU` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `Card` | Mapped | [FITS headers](fits-headers.md#index-access-comments-and-cards): `fits.Card`, `value` typed by the context (card 206) |
| `ColDefs` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `Column` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `CompImageHDU` | Mapped | [`CompImageHDU`](data-files.md#compressed-images) |
| `CompImageHeader` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `CompImageSection` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `DELAYED` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `DTYPE2BITPIX` | Not provided | NumPy dtype tables: an array's element type gives its `BITPIX` ([FITS files](data-files.md#fits-files)) |
| `Delayed` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `ExtensionHDU` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `FITSDiff` | Not yet built | Roadmap 4.2.5: comparing files |
| `FitsHDU` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `Group` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `GroupData` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `GroupsHDU` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `Gzip1` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](data-files.md#compressed-images)) |
| `Gzip2` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](data-files.md#compressed-images)) |
| `HCompress1` | Not yet built | Roadmap 4.2.5.4 |
| `HDUDiff` | Not yet built | Roadmap 4.2.5: comparing files |
| `HDUList` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `HeaderDiff` | Not yet built | Roadmap 4.2.5: comparing files |
| `ImageDataDiff` | Not yet built | Roadmap 4.2.5: comparing files |
| `ImageHDU` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `InvalidHDUException` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `NoCompress` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](data-files.md#compressed-images)) |
| `NonstandardExtHDU` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `PLIO1` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](data-files.md#compressed-images)) |
| `PrimaryHDU` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `Quantize` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](data-files.md#compressed-images)) |
| `RawDataDiff` | Not yet built | Roadmap 4.2.5: comparing files |
| `Rice1` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](data-files.md#compressed-images)) |
| `Section` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `StreamingHDU` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `TableDataDiff` | Not yet built | Roadmap 4.2.5: comparing files |
| `TableHDU` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `Undefined` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `_CompBinTableHDU` | Not provided | Private: the name starts with `_` |
| `_bintable_header_to_image_header` | Not provided | Private: the name starts with `_` |
| `_image_header_to_empty_bintable` | Not provided | Private: the name starts with `_` |
| `_validate_tile_shape` | Not provided | Private: the name starts with `_` |
| `append` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `compress_image_data` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](data-files.md#compressed-images)) |
| `decompress_image_data_section` | Not provided | The codecs behind `CompImageHDU`: `compression_type` names them ([Compressed images](data-files.md#compressed-images)) |
| `delval` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `fitsopen` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `getdata` | Mapped | [`getdata`](data-files.md#fits-files) |
| `getheader` | Mapped | [`getheader`](data-files.md#fits-files) |
| `getval` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `info` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `printdiff` | Not yet built | Roadmap 4.2.5: comparing files |
| `register_hdu` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `setval` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `table_to_hdu` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `tabledump` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `tableload` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `unregister_hdu` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `update` | Not yet built | Roadmap 4.2.5: `fits.open` and HDU objects; `getdata`, `getheader` and `writeto` read and write meanwhile |
| `writeto` | Mapped | [`writeto`](data-files.md#fits-files) |

## `astropy.nddata`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `BitFlagNameMap` | Not yet built | Roadmap 4.2.15 |
| `CCDData` | Not yet built | Roadmap 4.2.15.1 and 4.2.15: `NDData` and `CCDData` wait for cards 203 and 204 |
| `Covariance` | Not yet built | Roadmap 4.2.15.1 and 4.2.15: `NDData` and `CCDData` wait for cards 203 and 204 |
| `Cutout2D` | Mapped | [`Cutout2D`](astrobaryon-nddata.md) |
| `FlagCollection` | Not yet built | Roadmap 4.2.15.1 and 4.2.15: `NDData` and `CCDData` wait for cards 203 and 204 |
| `IncompatibleUncertaintiesException` | Not yet built | Roadmap 4.2.15.1 and 4.2.15: `NDData` and `CCDData` wait for cards 203 and 204 |
| `InvalidBitFlag` | Not yet built | Roadmap 4.2.15 |
| `InverseVariance` | Not yet built | Roadmap 4.2.15.1 and 4.2.15: `NDData` and `CCDData` wait for cards 203 and 204 |
| `MissingDataAssociationException` | Not yet built | Roadmap 4.2.15.1 and 4.2.15: `NDData` and `CCDData` wait for cards 203 and 204 |
| `NDArithmeticMixin` | Not provided | A base class: Baryon has no class inheritance, so each container is its own struct |
| `NDData` | Not yet built | Roadmap 4.2.15.1 and 4.2.15: `NDData` and `CCDData` wait for cards 203 and 204 |
| `NDDataArray` | Not yet built | Roadmap 4.2.15.1 and 4.2.15: `NDData` and `CCDData` wait for cards 203 and 204 |
| `NDDataBase` | Not provided | A base class: Baryon has no class inheritance, so each container is its own struct |
| `NDDataRef` | Not yet built | Roadmap 4.2.15.1 and 4.2.15: `NDData` and `CCDData` wait for cards 203 and 204 |
| `NDIOMixin` | Not provided | A base class: Baryon has no class inheritance, so each container is its own struct |
| `NDSlicingMixin` | Not provided | A base class: Baryon has no class inheritance, so each container is its own struct |
| `NDUncertainty` | Not yet built | Roadmap 4.2.15.1 and 4.2.15: `NDData` and `CCDData` wait for cards 203 and 204 |
| `NoOverlapError` | Not yet built | Roadmap 4.2.15: `extract_array` and `Cutout2D` raise `ValueError` with AstroPy's message meanwhile |
| `PartialOverlapError` | Not yet built | Roadmap 4.2.15: `extract_array` and `Cutout2D` raise `ValueError` with AstroPy's message meanwhile |
| `StdDevUncertainty` | Not yet built | Roadmap 4.2.15.1 and 4.2.15: `NDData` and `CCDData` wait for cards 203 and 204 |
| `UnknownUncertainty` | Not yet built | Roadmap 4.2.15.1 and 4.2.15: `NDData` and `CCDData` wait for cards 203 and 204 |
| `VarianceUncertainty` | Not yet built | Roadmap 4.2.15.1 and 4.2.15: `NDData` and `CCDData` wait for cards 203 and 204 |
| `add_array` | Not yet built | Roadmap 4.2.15 |
| `bitfield_to_boolean_mask` | Not yet built | Roadmap 4.2.15 |
| `block_reduce` | Not yet built | Roadmap 4.2.15 |
| `block_replicate` | Not yet built | Roadmap 4.2.15 |
| `extend_bit_flag_map` | Not yet built | Roadmap 4.2.15 |
| `extract_array` | Mapped | [`extract_array`](astrobaryon-nddata.md) |
| `fits_ccddata_reader` | Not yet built | Roadmap 4.2.15.1 and 4.2.15: `NDData` and `CCDData` wait for cards 203 and 204 |
| `fits_ccddata_writer` | Not yet built | Roadmap 4.2.15.1 and 4.2.15: `NDData` and `CCDData` wait for cards 203 and 204 |
| `interpret_bit_flags` | Not yet built | Roadmap 4.2.15 |
| `overlap_slices` | Mapped | [`overlap_slices`](astrobaryon-nddata.md) |
| `reshape_as_blocks` | Not yet built | Roadmap 4.2.15 |
| `subpixel_indices` | Not yet built | Roadmap 4.2.15 |
| `support_nddata` | Not yet built | Roadmap 4.2.15 |

## `astropy.stats`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `Events` | Mapped | [`Events`](astrobaryon-blocks.md) |
| `FitnessFunc` | Not provided | A base class for user fitness functions: `bayesian_blocks` takes AstroPy's three by name ([Bayesian blocks](astrobaryon-blocks.md)) |
| `PointMeasures` | Mapped | [`PointMeasures`](astrobaryon-blocks.md) |
| `RegularEvents` | Mapped | [`RegularEvents`](astrobaryon-blocks.md) |
| `RipleysKEstimator` | Not yet built | Roadmap 4.2.9 |
| `SigmaClip` | Mapped | [`SigmaClip`](astrobaryon-stats.md) |
| `SigmaClippedStats` | Not yet built | Roadmap 4.2.9 |
| `akaike_info_criterion` | Not yet built | Roadmap 4.2.9 |
| `akaike_info_criterion_lsq` | Not yet built | Roadmap 4.2.9 |
| `bayesian_blocks` | Mapped | [`bayesian_blocks`](astrobaryon-blocks.md) |
| `bayesian_info_criterion` | Not yet built | Roadmap 4.2.9 |
| `bayesian_info_criterion_lsq` | Not yet built | Roadmap 4.2.9 |
| `binned_binom_proportion` | Not yet built | Roadmap 4.2.9 |
| `binom_conf_interval` | Not yet built | Roadmap 4.2.9 |
| `biweight_location` | Mapped | [`biweight_location`](astrobaryon-stats.md) |
| `biweight_midcorrelation` | Not yet built | Roadmap 4.2.9 |
| `biweight_midcovariance` | Not yet built | Roadmap 4.2.9 |
| `biweight_midvariance` | Mapped | [`biweight_midvariance`](astrobaryon-stats.md) |
| `biweight_scale` | Mapped | [`biweight_scale`](astrobaryon-stats.md) |
| `bootstrap` | Not yet built | Roadmap 4.2.9 |
| `calculate_bin_edges` | Mapped | [`calculate_bin_edges`](astrobaryon-blocks.md) |
| `cdf_from_intervals` | Not yet built | Roadmap 4.2.9 |
| `circcorrcoef` | Not yet built | Roadmap 4.2.9 |
| `circmean` | Not yet built | Roadmap 4.2.9 |
| `circmoment` | Not yet built | Roadmap 4.2.9 |
| `circstd` | Not yet built | Roadmap 4.2.9 |
| `circvar` | Not yet built | Roadmap 4.2.9 |
| `fold_intervals` | Not yet built | Roadmap 4.2.9 |
| `freedman_bin_width` | Mapped | [`freedman_bin_width`](astrobaryon-blocks.md) |
| `gaussian_fwhm_to_sigma` | Mapped | [`gaussian_fwhm_to_sigma`](astrobaryon-stats.md) |
| `gaussian_sigma_to_fwhm` | Mapped | [`gaussian_sigma_to_fwhm`](astrobaryon-stats.md) |
| `histogram` | Mapped | [`histogram`](astrobaryon-blocks.md) |
| `histogram_intervals` | Not yet built | Roadmap 4.2.9 |
| `interval_overlap_length` | Not yet built | Roadmap 4.2.9 |
| `jackknife_resampling` | Not yet built | Roadmap 4.2.9 |
| `jackknife_stats` | Not yet built | Roadmap 4.2.9 |
| `knuth_bin_width` | Mapped | [`knuth_bin_width`](astrobaryon-blocks.md) |
| `kuiper` | Not yet built | Roadmap 4.2.9 |
| `kuiper_false_positive_probability` | Not yet built | Roadmap 4.2.9 |
| `kuiper_two` | Not yet built | Roadmap 4.2.9 |
| `mad_std` | Mapped | [`mad_std`](astrobaryon-stats.md) |
| `median_absolute_deviation` | Mapped | [`median_absolute_deviation`](astrobaryon-stats.md) |
| `poisson_conf_interval` | Not yet built | Roadmap 4.2.9 |
| `rayleightest` | Not yet built | Roadmap 4.2.9 |
| `scott_bin_width` | Mapped | [`scott_bin_width`](astrobaryon-blocks.md) |
| `sigma_clip` | Mapped | [`sigma_clip`](astrobaryon-stats.md) |
| `sigma_clipped_stats` | Mapped | [`sigma_clipped_stats`](astrobaryon-stats.md) |
| `signal_to_noise_oir_ccd` | Not yet built | Roadmap 4.2.9 |
| `vonmisesmle` | Not yet built | Roadmap 4.2.9 |
| `vtest` | Not yet built | Roadmap 4.2.9 |

## `astropy.time`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `AstropyDatetimeLeapSecondWarning` | Not provided | A warning class: Baryon has no run-time warnings |
| `OperandTypeError` | Not yet built | Roadmap 4.2.2: a scale `Time` cannot reach raises `ValueError` or stops the program meanwhile ([For AstroPy users](astrobaryon-time.md#for-astropy-users)) |
| `STANDARD_TIME_SCALES` | Not yet built | Roadmap 4.2.2; the scales and formats are listed on [Time](astrobaryon-time.md) |
| `ScaleValueError` | Not yet built | Roadmap 4.2.2: a scale `Time` cannot reach raises `ValueError` or stops the program meanwhile ([For AstroPy users](astrobaryon-time.md#for-astropy-users)) |
| `TIME_DELTA_FORMATS` | Not yet built | Roadmap 4.2.2; the scales and formats are listed on [Time](astrobaryon-time.md) |
| `TIME_DELTA_SCALES` | Not yet built | Roadmap 4.2.2; the scales and formats are listed on [Time](astrobaryon-time.md) |
| `TIME_FORMATS` | Not yet built | Roadmap 4.2.2; the scales and formats are listed on [Time](astrobaryon-time.md) |
| `TIME_SCALES` | Not yet built | Roadmap 4.2.2; the scales and formats are listed on [Time](astrobaryon-time.md) |
| `Time` | Mapped | [`Time`](astrobaryon-time.md) |
| `TimeBase` | Not provided | A base class: Baryon has no class inheritance, so each format is its own struct: `Time` takes a format by name |
| `TimeBesselianEpoch` | Not yet built | Roadmap 4.2.2: the format, taken by name, `format="..."`; its class is not provided, as for the built formats |
| `TimeBesselianEpochString` | Not yet built | Roadmap 4.2.2: the format, taken by name, `format="..."`; its class is not provided, as for the built formats |
| `TimeCxcSec` | Not yet built | Roadmap 4.2.2: the format, taken by name, `format="..."`; its class is not provided, as for the built formats |
| `TimeDatetime` | Not yet built | Roadmap 4.2.2: the format, taken by name, `format="..."`; its class is not provided, as for the built formats |
| `TimeDatetime64` | Not yet built | Roadmap 4.2.2: the format, taken by name, `format="..."`; its class is not provided, as for the built formats |
| `TimeDecimalYear` | Not yet built | Roadmap 4.2.2: the format, taken by name, `format="..."`; its class is not provided, as for the built formats |
| `TimeDelta` | Mapped | [`TimeDelta`](astrobaryon-time.md) |
| `TimeDeltaDatetime` | Not yet built | Roadmap 4.2.2: the format, taken by name, `format="..."`; its class is not provided, as for the built formats |
| `TimeDeltaFormat` | Not provided | A base class: Baryon has no class inheritance, so each format is its own struct: `Time` takes a format by name |
| `TimeDeltaJD` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeDeltaMissingUnitWarning` | Not provided | A warning class: Baryon has no run-time warnings |
| `TimeDeltaNumeric` | Not provided | A base class: Baryon has no class inheritance, so each format is its own struct: `Time` takes a format by name |
| `TimeDeltaQuantityString` | Not yet built | Roadmap 4.2.2: the format, taken by name, `format="..."`; its class is not provided, as for the built formats |
| `TimeDeltaSec` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeEpochDate` | Not provided | A base class: Baryon has no class inheritance, so each format is its own struct: `Time` takes a format by name |
| `TimeEpochDateString` | Not provided | A base class: Baryon has no class inheritance, so each format is its own struct: `Time` takes a format by name |
| `TimeFITS` | Not yet built | Roadmap 4.2.2: the format, taken by name, `format="..."`; its class is not provided, as for the built formats |
| `TimeFormat` | Not provided | A base class: Baryon has no class inheritance, so each format is its own struct: `Time` takes a format by name |
| `TimeFromEpoch` | Not provided | A base class: Baryon has no class inheritance, so each format is its own struct: `Time` takes a format by name |
| `TimeGPS` | Not yet built | Roadmap 4.2.2: the format, taken by name, `format="..."`; its class is not provided, as for the built formats |
| `TimeGalexSec` | Not yet built | Roadmap 4.2.2: the format, taken by name, `format="..."`; its class is not provided, as for the built formats |
| `TimeISO` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeISOT` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeInfo` | Not provided | The `info` attribute of AstroPy's mixin columns: tables of times are roadmap 4.2.6 |
| `TimeInfoBase` | Not provided | The `info` attribute of AstroPy's mixin columns: tables of times are roadmap 4.2.6 |
| `TimeJD` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeJulianEpoch` | Not yet built | Roadmap 4.2.2: the format, taken by name, `format="..."`; its class is not provided, as for the built formats |
| `TimeJulianEpochString` | Not yet built | Roadmap 4.2.2: the format, taken by name, `format="..."`; its class is not provided, as for the built formats |
| `TimeMJD` | Not provided | A format class: `Time` and `TimeDelta` take the format by name, `format="iso"`, and this one is built ([Time](astrobaryon-time.md)) |
| `TimeNumeric` | Not provided | A base class: Baryon has no class inheritance, so each format is its own struct: `Time` takes a format by name |
| `TimePlotDate` | Not yet built | Roadmap 4.2.2: the format, taken by name, `format="..."`; its class is not provided, as for the built formats |
| `TimeString` | Not provided | A base class: Baryon has no class inheritance, so each format is its own struct: `Time` takes a format by name |
| `TimeUnique` | Not provided | A base class: Baryon has no class inheritance, so each format is its own struct: `Time` takes a format by name |
| `TimeUnix` | Not yet built | Roadmap 4.2.2: the format, taken by name, `format="..."`; its class is not provided, as for the built formats |
| `TimeUnixTai` | Not yet built | Roadmap 4.2.2: the format, taken by name, `format="..."`; its class is not provided, as for the built formats |
| `TimeYMDHMS` | Not yet built | Roadmap 4.2.2: the format, taken by name, `format="..."`; its class is not provided, as for the built formats |
| `TimeYearDayTime` | Not yet built | Roadmap 4.2.2: the format, taken by name, `format="..."`; its class is not provided, as for the built formats |
| `TimezoneInfo` | Not yet built | Roadmap 4.2.2, with the `datetime` format |
| `update_leap_seconds` | Not provided | A download: AstroBaryon reads its tables offline, from the bundled files or files the settings name ([Settings](astrobaryon-settings.md)) |

## `astropy.timeseries`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `BasePeriodogram` | Not provided | A base class: Baryon has no class inheritance, so each periodogram is its own struct |
| `BaseTimeSeries` | Not yet built | Roadmap 4.2.15 |
| `BinnedTimeSeries` | Not yet built | Roadmap 4.2.15 |
| `BoxLeastSquares` | Mapped | [`BoxLeastSquares`](astrobaryon-bls.md) |
| `BoxLeastSquaresResults` | Mapped | [`BoxLeastSquaresResults`](astrobaryon-bls.md) |
| `LombScargleMultiband` | Not yet built | Roadmap 4.2.9 |
| `TimeSeries` | Not yet built | Roadmap 4.2.15 |
| `aggregate_downsample` | Not yet built | Roadmap 4.2.15 |
| `autocheck_required_columns` | Not yet built | Roadmap 4.2.15 |
| `available_methods` | Not provided | An internal function of the periodograms: `LombScargle(method=...)` and `BoxLeastSquares` choose them ([Lomb-Scargle](astrobaryon-lombscargle.md), [BLS](astrobaryon-bls.md)) |
| `bls_fast` | Not provided | An internal function of the periodograms: `LombScargle(method=...)` and `BoxLeastSquares` choose them ([Lomb-Scargle](astrobaryon-lombscargle.md), [BLS](astrobaryon-bls.md)) |
| `bls_slow` | Not provided | An internal function of the periodograms: `LombScargle(method=...)` and `BoxLeastSquares` choose them ([Lomb-Scargle](astrobaryon-lombscargle.md), [BLS](astrobaryon-bls.md)) |
| `construct_regularization` | Not yet built | Roadmap 4.2.9 |
| `design_matrix` | Not provided | An internal function of the periodograms: `LombScargle(method=...)` and `BoxLeastSquares` choose them ([Lomb-Scargle](astrobaryon-lombscargle.md), [BLS](astrobaryon-bls.md)) |
| `kepler_fits_reader` | Not yet built | Roadmap 4.2.15 |
| `lombscargle` | Not provided | An internal function of the periodograms: `LombScargle(method=...)` and `BoxLeastSquares` choose them ([Lomb-Scargle](astrobaryon-lombscargle.md), [BLS](astrobaryon-bls.md)) |
| `lombscargle_mbfast` | Not yet built | Roadmap 4.2.9 |
| `lombscargle_mbflex` | Not yet built | Roadmap 4.2.9 |
| `lombscargle_multiband` | Not yet built | Roadmap 4.2.9 |
| `periodic_fit` | Not provided | An internal function of the periodograms: `LombScargle(method=...)` and `BoxLeastSquares` choose them ([Lomb-Scargle](astrobaryon-lombscargle.md), [BLS](astrobaryon-bls.md)) |

## `astropy.units`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `Base` | Not provided | A class of AstroPy's run-time units: Baryon's units are part of a number's type, checked when the program is compiled ([Units](units.md)) |
| `CDS` | Not yet built | Roadmap 4.2.3: unit text formats |
| `CompositeUnit` | Not provided | A class of AstroPy's run-time units: Baryon's units are part of a number's type, checked when the program is compiled ([Units](units.md)) |
| `Console` | Not yet built | Roadmap 4.2.3: unit text formats |
| `Decibel` | Not yet built | Roadmap 4.2.3: logarithmic quantities; `u.mag`, `u.dex` and `u.dB` are plain units meanwhile ([Magnitudes](astrobaryon-units.md#magnitudes)) |
| `DecibelUnit` | Not yet built | Roadmap 4.2.3: logarithmic quantities; `u.mag`, `u.dex` and `u.dB` are plain units meanwhile ([Magnitudes](astrobaryon-units.md#magnitudes)) |
| `Dex` | Not yet built | Roadmap 4.2.3: logarithmic quantities; `u.mag`, `u.dex` and `u.dB` are plain units meanwhile ([Magnitudes](astrobaryon-units.md#magnitudes)) |
| `DexUnit` | Not yet built | Roadmap 4.2.3: logarithmic quantities; `u.mag`, `u.dex` and `u.dB` are plain units meanwhile ([Magnitudes](astrobaryon-units.md#magnitudes)) |
| `Equivalency` | Not yet built | Roadmap 4.2.3: equivalencies |
| `FITS` | Not yet built | Roadmap 4.2.3: unit text formats |
| `FunctionQuantity` | Not provided | A class of AstroPy's run-time units: Baryon's units are part of a number's type, checked when the program is compiled ([Units](units.md)) |
| `FunctionUnitBase` | Not provided | A class of AstroPy's run-time units: Baryon's units are part of a number's type, checked when the program is compiled ([Units](units.md)) |
| `Generic` | Not yet built | Roadmap 4.2.3: unit text formats |
| `IrreducibleUnit` | Not provided | A class of AstroPy's run-time units: Baryon's units are part of a number's type, checked when the program is compiled ([Units](units.md)) |
| `Latex` | Not yet built | Roadmap 4.2.3: unit text formats |
| `LatexInline` | Not yet built | Roadmap 4.2.3: unit text formats |
| `LogQuantity` | Not yet built | Roadmap 4.2.3: logarithmic quantities; `u.mag`, `u.dex` and `u.dB` are plain units meanwhile ([Magnitudes](astrobaryon-units.md#magnitudes)) |
| `LogUnit` | Not yet built | Roadmap 4.2.3: logarithmic quantities; `u.mag`, `u.dex` and `u.dB` are plain units meanwhile ([Magnitudes](astrobaryon-units.md#magnitudes)) |
| `MagUnit` | Not yet built | Roadmap 4.2.3: logarithmic quantities; `u.mag`, `u.dex` and `u.dB` are plain units meanwhile ([Magnitudes](astrobaryon-units.md#magnitudes)) |
| `Magnitude` | Not yet built | Roadmap 4.2.3: logarithmic quantities; `u.mag`, `u.dex` and `u.dB` are plain units meanwhile ([Magnitudes](astrobaryon-units.md#magnitudes)) |
| `NamedUnit` | Not provided | A class of AstroPy's run-time units: Baryon's units are part of a number's type, checked when the program is compiled ([Units](units.md)) |
| `OGIP` | Not yet built | Roadmap 4.2.3: unit text formats |
| `PrefixUnit` | Not provided | A class of AstroPy's run-time units: Baryon's units are part of a number's type, checked when the program is compiled ([Units](units.md)) |
| `Quantity` | Mapped | [`Quantity`](units.md) |
| `QuantityInfo` | Not provided | The `info` attribute of AstroPy's mixin columns: tables of quantities are roadmap 4.2.6 |
| `QuantityInfoBase` | Not provided | The `info` attribute of AstroPy's mixin columns: tables of quantities are roadmap 4.2.6 |
| `QuantityLike` | Not provided | A type alias for annotations: a Baryon annotation names `Quantity[u.km]` |
| `SpecificTypeQuantity` | Not provided | A class of AstroPy's run-time units: Baryon's units are part of a number's type, checked when the program is compiled ([Units](units.md)) |
| `StructuredUnit` | Not yet built | Roadmap 4.2.3: units parsed from text or made at run time |
| `UFUNC_HELPERS` | Not provided | NumPy ufunc machinery: Baryon's maths functions take quantities directly |
| `UNSUPPORTED_UFUNCS` | Not provided | NumPy ufunc machinery: Baryon's maths functions take quantities directly |
| `Unicode` | Not yet built | Roadmap 4.2.3: unit text formats |
| `Unit` | Not yet built | Roadmap 4.2.3: units parsed from text or made at run time |
| `UnitBase` | Not provided | A class of AstroPy's run-time units: Baryon's units are part of a number's type, checked when the program is compiled ([Units](units.md)) |
| `UnitConversionError` | Not provided | A mismatched unit is a compile error ([Units](units.md)) |
| `UnitLike` | Not provided | A type alias for annotations: a Baryon annotation names `Quantity[u.km]` |
| `UnitParserWarning` | Not provided | A warning class: Baryon has no run-time warnings |
| `UnitPower` | Not provided | A type alias for annotations: a Baryon annotation names `Quantity[u.km]` |
| `UnitPowerLike` | Not provided | A type alias for annotations: a Baryon annotation names `Quantity[u.km]` |
| `UnitPrefix` | Not yet built | Roadmap 4.2.3: units parsed from text or made at run time |
| `UnitScale` | Not provided | A type alias for annotations: a Baryon annotation names `Quantity[u.km]` |
| `UnitScaleError` | Not provided | A mismatched unit is a compile error ([Units](units.md)) |
| `UnitScaleLike` | Not provided | A type alias for annotations: a Baryon annotation names `Quantity[u.km]` |
| `UnitTypeError` | Not provided | A mismatched unit is a compile error ([Units](units.md)) |
| `UnitsError` | Not provided | A mismatched unit is a compile error ([Units](units.md)) |
| `UnitsWarning` | Not provided | A warning class: Baryon has no run-time warnings |
| `UnrecognizedUnit` | Not provided | A class of AstroPy's run-time units: Baryon's units are part of a number's type, checked when the program is compiled ([Units](units.md)) |
| `VOUnit` | Not yet built | Roadmap 4.2.3: unit text formats |
| `add_enabled_aliases` | Not provided | The run-time unit registry: every unit is known when the program is compiled |
| `add_enabled_equivalencies` | Not yet built | Roadmap 4.2.3: equivalencies |
| `add_enabled_units` | Not provided | The run-time unit registry: every unit is known when the program is compiled |
| `allclose` | Not yet built | Roadmap 4.2.3 |
| `beam_angular_area` | Not yet built | Roadmap 4.2.3: equivalencies |
| `brightness_temperature` | Not yet built | Roadmap 4.2.3: equivalencies |
| `can_have_arbitrary_unit` | Not provided | NumPy ufunc machinery: Baryon's maths functions take quantities directly |
| `check_output` | Not provided | NumPy ufunc machinery: Baryon's maths functions take quantities directly |
| `converters_and_unit` | Not provided | NumPy ufunc machinery: Baryon's maths functions take quantities directly |
| `def_unit` | Mapped | [`def_unit`](units.md) |
| `dimensionless_angles` | Not yet built | Roadmap 4.2.3: equivalencies |
| `dimensionless_unscaled` | Mapped | [`dimensionless_unscaled`](astrobaryon-units.md) |
| `doppler_optical` | Not yet built | Roadmap 4.2.3: equivalencies |
| `doppler_radio` | Not yet built | Roadmap 4.2.3: equivalencies |
| `doppler_redshift` | Not yet built | Roadmap 4.2.3: equivalencies |
| `doppler_relativistic` | Not yet built | Roadmap 4.2.3: equivalencies |
| `enable` | Not provided | The run-time unit registry: every unit is known when the program is compiled |
| `get_current_unit_registry` | Not provided | The run-time unit registry: every unit is known when the program is compiled |
| `get_format` | Not yet built | Roadmap 4.2.3: unit text formats |
| `isclose` | Not yet built | Roadmap 4.2.3 |
| `logarithmic` | Not yet built | Roadmap 4.2.3: equivalencies |
| `magnetic_flux_field` | Not yet built | Roadmap 4.2.3: equivalencies |
| `mass_energy` | Not yet built | Roadmap 4.2.3: equivalencies |
| `molar_mass_amu` | Not yet built | Roadmap 4.2.3: equivalencies |
| `one` | Mapped | [`one`](astrobaryon-units.md) |
| `parallax` | Not yet built | Roadmap 4.2.3: equivalencies |
| `pixel_scale` | Not yet built | Roadmap 4.2.3: equivalencies |
| `plate_scale` | Not yet built | Roadmap 4.2.3: equivalencies |
| `quantity_input` | Not provided | A decorator that checks units at run time: a parameter's type, `Quantity[u.m]`, checks them when the program is compiled |
| `set_enabled_aliases` | Not provided | The run-time unit registry: every unit is known when the program is compiled |
| `set_enabled_equivalencies` | Not yet built | Roadmap 4.2.3: equivalencies |
| `set_enabled_units` | Not provided | The run-time unit registry: every unit is known when the program is compiled |
| `spectral` | Not yet built | Roadmap 4.2.3: equivalencies |
| `spectral_density` | Not yet built | Roadmap 4.2.3: equivalencies |
| `temperature` | Not yet built | Roadmap 4.2.3: equivalencies |
| `temperature_energy` | Not yet built | Roadmap 4.2.3: equivalencies |
| `thermodynamic_temperature` | Not yet built | Roadmap 4.2.3: equivalencies |
| `zero_point_flux` | Not yet built | Roadmap 4.2.3: equivalencies |

## `astropy.utils.iers`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `Conf` | Not provided | Downloads and their settings: AstroBaryon reads its tables offline, from the bundled file or the file the settings name ([Settings](astrobaryon-settings.md)) |
| `FROM_IERS_A` | Not yet built | Roadmap 4.2.2: the status codes of a table lookup |
| `FROM_IERS_A_PREDICTION` | Not yet built | Roadmap 4.2.2: the status codes of a table lookup |
| `FROM_IERS_B` | Not yet built | Roadmap 4.2.2: the status codes of a table lookup |
| `IERS` | Not provided | A base class: Baryon has no class inheritance, so each table is its own struct; `IERS_A` reads the table |
| `IERSDegradedAccuracyWarning` | Not provided | A warning class: Baryon has no run-time warnings |
| `IERSRangeError` | Mapped | [`IERSRangeError`](time.md) |
| `IERSStaleWarning` | Not provided | A warning class: Baryon has no run-time warnings |
| `IERSWarning` | Not provided | A warning class: Baryon has no run-time warnings |
| `IERS_A` | Mapped | [`IERS_A`](time.md) |
| `IERS_A_FILE` | Not provided | The bundled file's name: `bundled_date` and the settings file's `iers_file` say which table is read |
| `IERS_A_README` | Not provided | The bundled file's name: `bundled_date` and the settings file's `iers_file` say which table is read |
| `IERS_A_URL` | Not provided | Downloads and their settings: AstroBaryon reads its tables offline, from the bundled file or the file the settings name ([Settings](astrobaryon-settings.md)) |
| `IERS_A_URL_MIRROR` | Not provided | Downloads and their settings: AstroBaryon reads its tables offline, from the bundled file or the file the settings name ([Settings](astrobaryon-settings.md)) |
| `IERS_Auto` | Not provided | Downloads and their settings: AstroBaryon reads its tables offline, from the bundled file or the file the settings name ([Settings](astrobaryon-settings.md)) |
| `IERS_B` | Not yet built | Roadmap 4.2.2 |
| `IERS_B_FILE` | Not yet built | Roadmap 4.2.2 |
| `IERS_B_README` | Not yet built | Roadmap 4.2.2 |
| `IERS_B_URL` | Not provided | Downloads and their settings: AstroBaryon reads its tables offline, from the bundled file or the file the settings name ([Settings](astrobaryon-settings.md)) |
| `IERS_LEAP_SECOND_FILE` | Not yet built | Roadmap 4.2.2 |
| `IERS_LEAP_SECOND_URL` | Not provided | Downloads and their settings: AstroBaryon reads its tables offline, from the bundled file or the file the settings name ([Settings](astrobaryon-settings.md)) |
| `IETF_LEAP_SECOND_URL` | Not provided | Downloads and their settings: AstroBaryon reads its tables offline, from the bundled file or the file the settings name ([Settings](astrobaryon-settings.md)) |
| `LeapSeconds` | Not yet built | Roadmap 4.2.2 |
| `TIME_BEFORE_IERS_RANGE` | Not yet built | Roadmap 4.2.2: the status codes of a table lookup |
| `TIME_BEYOND_IERS_RANGE` | Not yet built | Roadmap 4.2.2: the status codes of a table lookup |
| `conf` | Not provided | Downloads and their settings: AstroBaryon reads its tables offline, from the bundled file or the file the settings name ([Settings](astrobaryon-settings.md)) |
| `earth_orientation_table` | Mapped | [`earth_orientation_table`](time.md) |

## `astropy.visualization`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `AsinhMapping` | Not yet built | Roadmap 4.2.10: colour images |
| `AsinhStretch` | Mapped | [`AsinhStretch`](astrobaryon-visualization.md) |
| `AsinhZScaleMapping` | Not yet built | Roadmap 4.2.10: colour images |
| `AsymmetricPercentileInterval` | Mapped | [`AsymmetricPercentileInterval`](astrobaryon-visualization.md) |
| `BaseFrame` | Not provided | A base class: Baryon has no class inheritance, so each stretch, interval or frame is its own struct |
| `BaseInterval` | Not provided | A base class: Baryon has no class inheritance, so each stretch, interval or frame is its own struct |
| `BaseStretch` | Not provided | A base class: Baryon has no class inheritance, so each stretch, interval or frame is its own struct |
| `BaseTransform` | Not provided | A base class: Baryon has no class inheritance, so each stretch, interval or frame is its own struct |
| `CompositeStretch` | Mapped | [`CompositeStretch`](astrobaryon-visualization.md) |
| `CompositeTransform` | Mapped | [`CompositeTransform`](astrobaryon-visualization.md) |
| `ContrastBiasStretch` | Mapped | [`ContrastBiasStretch`](astrobaryon-visualization.md) |
| `CoordinateHelper` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `CoordinateTransform` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `CurvedTransform` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `EllipticalFrame` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `HistEqStretch` | Mapped | [`HistEqStretch`](astrobaryon-visualization.md) |
| `ImageNormalize` | Mapped | [`ImageNormalize`](astrobaryon-visualization.md) |
| `LinearMapping` | Not yet built | Roadmap 4.2.10: colour images |
| `LinearStretch` | Mapped | [`LinearStretch`](astrobaryon-visualization.md) |
| `LogStretch` | Mapped | [`LogStretch`](astrobaryon-visualization.md) |
| `LuptonAsinhStretch` | Not yet built | Roadmap 4.2.10: colour images |
| `LuptonAsinhZscaleStretch` | Not yet built | Roadmap 4.2.10: colour images |
| `ManualInterval` | Mapped | [`ManualInterval`](astrobaryon-visualization.md) |
| `Mapping` | Not yet built | Roadmap 4.2.10: colour images |
| `MinMaxInterval` | Mapped | [`MinMaxInterval`](astrobaryon-visualization.md) |
| `MplQuantityConverter` | Not provided | Matplotlib settings: Baryon's plots are its own, not Matplotlib |
| `PercentileInterval` | Mapped | [`PercentileInterval`](astrobaryon-visualization.md) |
| `Pixel2WorldTransform` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `PowerDistStretch` | Mapped | [`PowerDistStretch`](astrobaryon-visualization.md) |
| `PowerStretch` | Mapped | [`PowerStretch`](astrobaryon-visualization.md) |
| `Quadrangle` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `RectangularFrame` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `RectangularFrame1D` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `SimpleNorm` | Mapped | [`SimpleNorm`](astrobaryon-visualization.md) |
| `SinhStretch` | Mapped | [`SinhStretch`](astrobaryon-visualization.md) |
| `SphericalCircle` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `Spine` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `SqrtStretch` | Mapped | [`SqrtStretch`](astrobaryon-visualization.md) |
| `SquaredStretch` | Mapped | [`SquaredStretch`](astrobaryon-visualization.md) |
| `SymmetricInterval` | Mapped | [`SymmetricInterval`](astrobaryon-visualization.md) |
| `WCSAxes` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `WCSAxesSubplot` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `WCSPixel2WorldTransform` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `WCSWorld2PixelTransform` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `World2PixelTransform` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `ZScaleInterval` | Mapped | [`ZScaleInterval`](astrobaryon-visualization.md) |
| `add_beam` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `add_scalebar` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `astropy_mpl_style` | Not provided | Matplotlib settings: Baryon's plots are its own, not Matplotlib |
| `astropy_mpl_style_1` | Not provided | Matplotlib settings: Baryon's plots are its own, not Matplotlib |
| `auto_assign_coord_positions` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `custom_ucd_coord_meta_mapping` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `fits2bitmap` | Not provided | A command-line script |
| `hist` | Not yet built | Roadmap 4.2.10; `histogram` with AstroPy's bin rules is in [`astrobaryon.stats`](astrobaryon-blocks.md) |
| `imshow_norm` | Mapped | [`imshow_norm`](astrobaryon-visualization.md) |
| `imshow_simple_norm` | Mapped | [`imshow_simple_norm`](astrobaryon-visualization.md) |
| `main` | Not provided | A command-line script |
| `make_lupton_rgb` | Not yet built | Roadmap 4.2.10: colour images |
| `make_rgb` | Not yet built | Roadmap 4.2.10: colour images |
| `quantity_support` | Not provided | Matplotlib settings: Baryon's plots are its own, not Matplotlib |
| `select_step_degree` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `select_step_hour` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `select_step_scalar` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `simple_norm` | Mapped | [`simple_norm`](astrobaryon-visualization.md) |
| `time_support` | Not provided | Matplotlib settings: Baryon's plots are its own, not Matplotlib |
| `transform_contour_set_inplace` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |
| `transform_coord_meta_from_wcs` | Not yet built | Roadmap 4.2.10: plot axes in sky coordinates |

## `astropy.wcs`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `Auxprm` | Not yet built | Roadmap 3.32: the parts of wcslib's structure beyond the celestial slice |
| `BaseHighLevelWCS` | Not provided | A base class: Baryon has no class inheritance, so each WCS is its own struct: `WCS` has the shared API's methods itself |
| `BaseLowLevelWCS` | Not provided | A base class: Baryon has no class inheritance, so each WCS is its own struct: `WCS` has the shared API's methods itself |
| `Celprm` | Not yet built | Roadmap 3.32: the parts of wcslib's structure beyond the celestial slice |
| `DistortionLookupTable` | Not yet built | Roadmap 3.32: the parts of wcslib's structure beyond the celestial slice |
| `FITSFixedWarning` | Not provided | A warning class: Baryon has no run-time warnings |
| `FITSWCSAPIMixin` | Not provided | A base class: Baryon has no class inheritance, so each WCS is its own struct: `WCS` has the shared API's methods itself |
| `HighLevelWCSMixin` | Not provided | A base class: Baryon has no class inheritance, so each WCS is its own struct: `WCS` has the shared API's methods itself |
| `HighLevelWCSWrapper` | Not yet built | Roadmap 3.32: the shared WCS API's wrappers and slicing |
| `InconsistentAxisTypesError` | Not yet built | Roadmap 3.32: `WCS` raises `ValueError` with the message meanwhile |
| `InvalidCoordinateError` | Not yet built | Roadmap 3.32: `WCS` raises `ValueError` with the message meanwhile |
| `InvalidPrjParametersError` | Not yet built | Roadmap 3.32: `WCS` raises `ValueError` with the message meanwhile |
| `InvalidSubimageSpecificationError` | Not yet built | Roadmap 3.32: `WCS` raises `ValueError` with the message meanwhile |
| `InvalidTabularParametersError` | Not yet built | Roadmap 3.32: `WCS` raises `ValueError` with the message meanwhile |
| `InvalidTransformError` | Not yet built | Roadmap 3.32: `WCS` raises `ValueError` with the message meanwhile |
| `NoConvergence` | Mapped | [`NoConvergence`](astrobaryon-wcs.md) |
| `NoSolutionError` | Not yet built | Roadmap 3.32: `WCS` raises `ValueError` with the message meanwhile |
| `NoWcsKeywordsFoundError` | Not yet built | Roadmap 3.32: `WCS` raises `ValueError` with the message meanwhile |
| `NonseparableSubimageCoordinateSystemError` | Not yet built | Roadmap 3.32: `WCS` raises `ValueError` with the message meanwhile |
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
| `Prjprm` | Not yet built | Roadmap 3.32: the parts of wcslib's structure beyond the celestial slice |
| `RA_DEC_ORDER` | Not provided | Docstring templates AstroPy uses to write its own documentation |
| `RETURNS` | Not provided | Docstring templates AstroPy uses to write its own documentation |
| `SingularMatrixError` | Not yet built | Roadmap 3.32: `WCS` raises `ValueError` with the message meanwhile |
| `Sip` | Mapped | [`Sip`](astrobaryon-wcs.md) |
| `SlicedFITSWCS` | Not yet built | Roadmap 3.32: the shared WCS API's wrappers and slicing |
| `SlicedLowLevelWCS` | Not yet built | Roadmap 3.32: the shared WCS API's wrappers and slicing |
| `TWO_OR_MORE_ARGS` | Not provided | Docstring templates AstroPy uses to write its own documentation |
| `Tabprm` | Not yet built | Roadmap 3.32: the parts of wcslib's structure beyond the celestial slice |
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
| `WcsError` | Not yet built | Roadmap 3.32: `WCS` raises `ValueError` with the message meanwhile |
| `Wcsprm` | Mapped | [`Wcsprm`](astrobaryon-wcs.md) |
| `Wtbarr` | Not yet built | Roadmap 3.32: the parts of wcslib's structure beyond the celestial slice |
| `add_stokes_axis_to_wcs` | Not yet built | Roadmap 3.32 |
| `celestial_frame_to_wcs` | Not yet built | Roadmap 3.32 |
| `custom_ctype_to_ucd_mapping` | Not yet built | Roadmap 3.32 |
| `custom_frame_to_wcs_mappings` | Not yet built | Roadmap 3.32 |
| `custom_wcs_to_frame_mappings` | Not yet built | Roadmap 3.32 |
| `deserialize_class` | Not yet built | Roadmap 3.32: the shared WCS API's wrappers and slicing |
| `find_all_wcs` | Not yet built | Roadmap 3.32 |
| `fit_wcs_from_points` | Not yet built | Roadmap 3.32 |
| `high_level_objects_to_values` | Not yet built | Roadmap 3.32: the shared WCS API's wrappers and slicing |
| `is_proj_plane_distorted` | Not yet built | Roadmap 3.32 |
| `local_partial_pixel_derivatives` | Not yet built | Roadmap 3.32 |
| `non_celestial_pixel_scales` | Not yet built | Roadmap 3.32 |
| `obsgeo_to_frame` | Not yet built | Roadmap 3.32 |
| `pixel_to_pixel` | Not yet built | Roadmap 3.32 |
| `pixel_to_skycoord` | Mapped | [`pixel_to_skycoord`](astrobaryon-wcs.md) |
| `proj_plane_pixel_area` | Mapped | [`proj_plane_pixel_area`](astrobaryon-wcs.md) |
| `proj_plane_pixel_scales` | Mapped | [`proj_plane_pixel_scales`](astrobaryon-wcs.md) |
| `sanitize_slices` | Not yet built | Roadmap 3.32: the shared WCS API's wrappers and slicing |
| `skycoord_to_pixel` | Mapped | [`skycoord_to_pixel`](astrobaryon-wcs.md) |
| `validate` | Not yet built | Roadmap 3.32 |
| `validate_physical_types` | Not yet built | Roadmap 3.32: the shared WCS API's wrappers and slicing |
| `values_to_high_level_objects` | Not yet built | Roadmap 3.32: the shared WCS API's wrappers and slicing |
| `wcs_info_str` | Not yet built | Roadmap 3.32 |
| `wcs_to_celestial_frame` | Not yet built | Roadmap 3.32 |
