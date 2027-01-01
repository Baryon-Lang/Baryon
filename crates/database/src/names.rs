//! What each name in a file refers to: the result of name resolution, read through
//! [`Db::resolve`](crate::Db::resolve).
//!
//! Name resolution runs after parsing. For every name a file reads, such as `x` in `y = x + 1`,
//! it finds the definition the name refers to: a local variable or parameter, a module-level
//! function, class or constant of this or another module, an imported module, a standard
//! library name, or a name the language itself provides ([`BUILTINS`]). The type checker, the
//! language server's "go to definition" and "rename" all start from this map.

use crate::{File, ModuleName};
use diagnostics::Diagnostic;
use syntax::{NodeId, SyntaxTree};

/// The names every module can use without an import: the names the language adds and the
/// Python built-ins it keeps (language reference, "Syntax", "Names the language adds"), the
/// standard traits (language reference, "Types", "Traits"), and the names decision 0031 adds:
/// `Protocol`, the base of a user trait, `Embed`, which embeds a struct in another, and `Dyn`,
/// reserved for trait objects (roadmap 3.5). `open`, `File`, the type it returns, and `input` are
/// decision 0036's, and `DataFrame` and `concat`, which stacks frames, are decision 0045's.
/// `elementwise` is the decorator decision 0073 gives the standard library, and `property` the
/// one decision 0083 gives a struct's computed attributes. `Quantity`, a number with a unit of
/// measure, and `def_unit`, which names a unit, are decision 0078's. `default_types` is the class
/// decorator decision 0091 gives a generic class's default type arguments. `Warning` is the base
/// of a warning category, as `Exception` is of an error type (decision 0082). `Borrow` marks a
/// `__getitem__` that hands out the element itself (decision 0101). `builtin` is the decorator
/// decision 0072 gives the standard library's declarations of functions the runtime implements.
/// `next` takes one value from an iterator, as decision 0053's loops do (roadmap 1.7.93).
/// `Hashable` bounds a type parameter that is the key of a `dict` (roadmap 1.7.94).
pub const BUILTINS: [&str; 84] = [
    "f64",
    "f32",
    "i64",
    "i32",
    "i16",
    "i8",
    "u64",
    "u32",
    "u16",
    "u8",
    "complex64",
    "complex128",
    "Final",
    "Struct",
    "Copy",
    "Array",
    "Fixed",
    "InOut",
    "Owned",
    "Borrow",
    "Self",
    "Raises",
    "prange",
    "simd",
    "unsafe",
    "test",
    "bench",
    "layout",
    "default_types",
    "elementwise",
    "builtin",
    "property",
    "Callable",
    "print",
    "len",
    "range",
    "round",
    "abs",
    "min",
    "max",
    "sum",
    "any",
    "all",
    "divmod",
    "pow",
    "chr",
    "ord",
    "hex",
    "bin",
    "oct",
    "enumerate",
    "zip",
    "sorted",
    "reversed",
    "next",
    "int",
    "float",
    "complex",
    "bool",
    "str",
    "repr",
    "list",
    "dict",
    "set",
    "tuple",
    "open",
    "File",
    "input",
    "Exception",
    "Warning",
    "Enum",
    "Number",
    "Float",
    "VectorSpace",
    "Hashable",
    "Protocol",
    "Embed",
    "Dyn",
    "DataFrame",
    "concat",
    "cut",
    "qcut",
    "Quantity",
    "def_unit",
];

/// The standard library's modules. Until the standard library is written (roadmap 1.13),
/// importing one of these is accepted and its members are not checked. `sys`, `os` and
/// `subprocess` are decision 0036's: the command-line arguments, the exit status, the
/// environment, and running another program. So is `pathlib`, whose `Path` the library's own
/// source defines (decision 0038). `linalg` and `fft` are roadmap 3.10's linear algebra and
/// fast Fourier transforms, named as `numpy.linalg` and `numpy.fft` are. `stats` is roadmap
/// 3.16's statistics, `NumPy`'s `median`, `percentile` and the rest (decision 0042). `special` is
/// roadmap 3.18's special functions, named as `scipy.special` is (decision 0054). `fits` is
/// roadmap 3.14.3's FITS files, named as `astropy.io.fits` is (decision 0044), `netCDF4`
/// roadmap 3.14.5's `NetCDF` files, named as Unidata's `netCDF4` package is (decision 0047),
/// `h5by` roadmap 3.14.6.1's HDF5 files, with the `h5py` package's names (decision 0052), and
/// `byplot` and `ticker` roadmap 3.15's plots, with matplotlib's names (decision 0046). The
/// library files `byplot` draws through, such as `colors`, `axis` and `backend_svg`, are not
/// standard modules: only another library file can import them, so a program's own
/// `colors.byn` is never hidden by them. `zlib` is roadmap 3.27's deflate streams, named as
/// Python's `zlib` is (decision 0049), `gzip` its gzip files, named as Python's `gzip` is, and
/// `compression.zstd` roadmap 3.27.7's Zstandard frames, named as Python 3.14's
/// `compression.zstd` is. Its file is `<std>/compression.zstd.byn`, so
/// [`library_module`](crate::library_module) gives its dotted name. `bz2` is roadmap 3.27.9's
/// bzip2 streams, named as Python's `bz2` is, and `lzma` roadmap 3.27.10's xz files, named as
/// Python's `lzma` is. `integrate` is roadmap 3.19's numerical integration, named as `SciPy`'s
/// `scipy.integrate` is (decision 0054), and `interpolate` roadmap 3.21's interpolation, named
/// as `scipy.interpolate` is (decision 0069). `ndimage` is roadmap 3.22.1's image processing and
/// `spatial` roadmap 3.22.2's k-d tree and 3.22.9's triangles, with `spatial.distance` its
/// distances, named as `scipy.ndimage` and `scipy.spatial` are.
/// `time` is roadmap 1.13.19's clocks, named as Python's `time` is. `optimize` is roadmap
/// 3.20's root finding and optimization, named as `scipy.optimize` is (decision 0071).
/// `base64` is roadmap 3.29.1's base64 text, named as Python's `base64` is. `erfa` is roadmap
/// 3.31's ERFA astronomy routines, named as `pyerfa`'s
/// `erfa` is (decision 0039). `astrobaryon.utils.iers` is roadmap 4.2.2.1's Earth orientation
/// data and `astrobaryon.coordinates` roadmap 4.2.4's celestial coordinates, its offline catalog
/// lookup first (decision 0080); `astrobaryon.coordinates.erfa_astrom` its interpolator for
/// transforms at many times (roadmap 4.2.4.6). `astrobaryon.time` is roadmap 4.2.2.2's `Time`
/// and `TimeDelta`,
/// named as `AstroPy`'s `astropy.time` is, and `astrobaryon.units` and `astrobaryon.constants`
/// roadmap 4.2.3.1's table of units and its physical and astronomical constants, named as
/// `astropy.units` and `astropy.constants` are; `astrobaryon.units.imperial` is its imperial units,
/// `astropy.units.imperial` (roadmap 3.35.3), and `astrobaryon.cosmology.units` those of cosmology,
/// `astropy.cosmology.units` (roadmap 4.2.18.68). `astrobaryon.stats` is roadmap 4.2.9.1's sigma
/// clipping and robust statistics and `astrobaryon.convolution` its convolution with kernels,
/// named as `astropy.stats` and `astropy.convolution` are, and `astrobaryon.modeling.models`
/// and `astrobaryon.modeling.fitting` roadmap 4.2.7.1's models and the fitters that fit them to
/// data, named as `astropy.modeling.models` and `astropy.modeling.fitting` are, with
/// `astrobaryon.modeling` for what `astropy.modeling` itself holds and `astrobaryon.modeling.utils`
/// for its helpers, and
/// `astrobaryon.wcs` and `astrobaryon.wcs.utils` roadmap 3.32.1's celestial world coordinate
/// systems and their helpers, named as `astropy.wcs` and `astropy.wcs.utils` are, and
/// `astrobaryon.visualization` roadmap 4.2.10.1's image stretches and normalizations, with
/// `astrobaryon.visualization.wcsaxes` roadmap 4.2.10.3's sky axes, `frame` the shapes of their
/// frame and `utils` their helpers, named as
/// `astropy.visualization` is, and `astrobaryon.nddata` roadmap 4.2.15.1's cutouts and image
/// containers, named as `astropy.nddata` is, and `astrobaryon.timeseries` roadmap 4.2.9.2's
/// Lomb-Scargle and box least squares periodograms, named as `astropy.timeseries` is.
/// `gpu` is roadmap 4.5.2's device arrays, the visible copies between them and the host's, and
/// the errors a GPU can fail with (decision 0093).
/// `AstroBaryon`'s modules keep `AstroPy`'s paths under the `astrobaryon` package (decision 0039;
/// the chief designer, 2026-12-09), so `astropy.utils.iers` becomes `astrobaryon.utils.iers`.
/// Their files are `<std>/astrobaryon.utils.iers.byn` and `<std>/astrobaryon.coordinates.byn`,
/// as `compression.zstd`'s is; the table the first reads, `iers_finals`, is not a standard
/// module. `photutils.datasets` is roadmap 4.7.2's image and source-table generators of
/// Photutils-Baryon, the first of the `photutils` modules, which keep Photutils' names and paths
/// (the chief designer, 2026-12-09, card 126); `photutils.aperture` is roadmap 4.7.4's apertures
/// and aperture photometry, `photutils.background` roadmap 4.7.3's background estimation,
/// `photutils.detection` roadmap 4.7.8's peak and star finders, `photutils.centroids` roadmap
/// 4.7.7's centroids, `photutils.segmentation` roadmap 4.7.9's source segmentation, and
/// `photutils.morphology`, `photutils.profiles`, `photutils.psf_matching` and `photutils.utils`
/// roadmap 4.7.14's morphology, radial profiles and curves of growth, PSF matching kernels and
/// utilities, `photutils.psf` roadmap 4.7.11's point spread functions, and `photutils.isophote`
/// roadmap 4.7.13's elliptical isophote fitting. `regions` is roadmap 4.7.35's DS9 region files,
/// named as `AstroPy`'s `regions` package is.
/// `argparse` is roadmap 1.13.27's command-line parser, named as Python's `argparse` is, so a
/// tool built on any of these modules reads its flags and prints its help as a Python tool does.
/// `astrobaryon.utils.exceptions` is roadmap 1.7.26's warning category, `AstroPy`'s.
/// `warnings` is roadmap 1.7.23's warnings, named as Python's `warnings` is (decision 0082), and
/// `bytest` roadmap 1.7.25's test helpers, with `pytest`'s names and no "py" in its own (the
/// chief designer, 2026-12-09).
/// `enum` is roadmap 1.7.52's module that gives `Enum`, so a class written as Python writes it,
/// `from enum import Enum` line included, compiles unchanged.
/// `hashlib` is roadmap 1.13.22's SHA-1, SHA-256 and SHA-512, with Python's names, and
/// `xml.etree.ElementTree` roadmap 3.28.1's XML reader and writer. `astrobaryon.table` is roadmap
/// 4.2.6's `Table`, which reads and writes frames whose columns have units (decision 0100).
/// `re` is roadmap 3.26's regular expressions, named as Python's `re` is. `images` is roadmap
/// 4.6.3's image library, with Pillow's names (decision 0102), and `images.filters` and
/// `images.layers` roadmap 4.8.5.6's filters and blend modes for its pictures.
/// `images.editing` is roadmap 4.8.71's editor of a picture in layers, with undo.
/// `images.selections` is roadmap 4.8.13.2's selections, and `images.gimp_filters` 4.8.18.5's use
/// of the filters in GIMP's files.
/// `images.transforms` is roadmap 4.8.9's transforms and resampling of pictures and astronomical
/// frames.
/// `images.stacking` is roadmap 4.9.10's stacking of frames with rejection of outliers.
/// `images.paths` and `images.vectors` are roadmap 4.8.14's paths and vector layers.
/// `images.ImageChops`, `images.ImageEnhance`, `images.ImageFilter`, `images.ImageOps` and
/// `images.ImageStat` are the modules of Pillow's names (roadmap 4.8.39 and 4.8.59), and
/// `images.analysis` roadmap 4.8.42's functions of scikit-image's names (decision 0109).
/// `window` is roadmap 4.6.6's windows, mouse and keyboard, and `gui` 4.6.10's controls.
/// `os.path` is roadmap 1.7.92's questions about paths, `csv` roadmap 1.7.93's reader of CSV
/// files by row and `collections` roadmap 1.7.94's `Counter`, all with Python's names.
/// `signal` is roadmap 3.36's signal processing and `signal.windows` its windows, named as
/// `scipy.signal` and `scipy.signal.windows` are (decision 0115).
/// `itertools` is roadmap 1.7.111's loops over products and combinations, and `statistics`,
/// `string`, `textwrap`, `functools`, `shutil` and `datetime` are the other modules that short
/// Python programs use most (roadmap 1.7.112 to 1.7.118), with Python's names and answers. `glob`
/// and `fnmatch` are roadmap 1.7.127's files and names that match a pattern. `heapq` and `bisect`, a
/// list kept as a heap and a sorted list searched by halves, are roadmap 1.7.132's, and `json` is
/// roadmap 3.29.4's. `io` is roadmap 4.8.61's file in memory. `cmath` is roadmap 1.7.152's maths
/// of complex numbers. `tempfile` is roadmap 1.7.157's folders for a while. `shlex`, `calendar`,
/// `html` and `colorsys` are roadmap 1.7.161's. `urllib.parse` is roadmap 1.7.162's text of web
/// addresses, and `urllib.request` and `urllib.error` are roadmap 3.30.6's pages over HTTP and
/// HTTPS. `scratch` is roadmap 4.8.184's large arrays on disk, and `secrets` roadmap
/// 1.7.177's random numbers for passwords and keys. `getpass` is roadmap 1.7.178's password asked
/// for at the terminal.
pub const STANDARD_MODULES: [&str; 142] = [
    "math",
    "cmath",
    "random",
    "sys",
    "os",
    "os.path",
    "subprocess",
    "pathlib",
    "linalg",
    "fft",
    "stats",
    "special",
    "constants",
    "integrate",
    "interpolate",
    "ndimage",
    "images",
    "images.ImageChops",
    "images.ImageEnhance",
    "images.ImageFilter",
    "images.ImageOps",
    "images.ImageStat",
    "images.analysis",
    "images.animation",
    "images.brushes",
    "images.captions",
    "images.editing",
    "images.exif",
    "images.exr",
    "images.figures",
    "images.fills",
    "images.filters",
    "images.flames",
    "images.fonts",
    "images.gimp_filters",
    "images.layers",
    "images.paths",
    "images.printing",
    "images.profiles",
    "images.render",
    "images.resources",
    "images.retouch",
    "images.selections",
    "images.stacking",
    "images.symmetry",
    "images.transforms",
    "images.vectors",
    "images.web",
    "spatial",
    "spatial.distance",
    "signal",
    "signal.windows",
    "optimize",
    "fits",
    "netCDF4",
    "h5by",
    "byplot",
    "ticker",
    "zlib",
    "gzip",
    "compression.zstd",
    "bz2",
    "lzma",
    "time",
    "base64",
    "hashlib",
    "xml.etree.ElementTree",
    "re",
    "erfa",
    "astrobaryon.utils.exceptions",
    "astrobaryon.utils.iers",
    "astrobaryon.coordinates",
    "astrobaryon.coordinates.erfa_astrom",
    "astrobaryon.cosmology",
    "astrobaryon.cosmology.units",
    "astrobaryon.time",
    "astrobaryon.units",
    "astrobaryon.units.imperial",
    "astrobaryon.constants",
    "astrobaryon.stats",
    "astrobaryon.table",
    "astrobaryon.convolution",
    "astrobaryon.modeling",
    "astrobaryon.modeling.models",
    "astrobaryon.modeling.fitting",
    "astrobaryon.modeling.utils",
    "astrobaryon.wcs",
    "astrobaryon.wcs.utils",
    "astrobaryon.visualization",
    "astrobaryon.visualization.wcsaxes",
    "astrobaryon.visualization.wcsaxes.frame",
    "astrobaryon.visualization.wcsaxes.utils",
    "astrobaryon.nddata",
    "astrobaryon.timeseries",
    "photutils.datasets",
    "photutils.aperture",
    "photutils.background",
    "photutils.detection",
    "photutils.centroids",
    "photutils.segmentation",
    "photutils.simulation",
    "photutils.morphology",
    "photutils.profiles",
    "photutils.psf",
    "photutils.psf_matching",
    "photutils.utils",
    "photutils.isophote",
    "ccdproc",
    "regions",
    "argparse",
    "enum",
    "collections",
    "csv",
    "io",
    "itertools",
    "json",
    "heapq",
    "bisect",
    "statistics",
    "string",
    "textwrap",
    "functools",
    "shutil",
    "tempfile",
    "scratch",
    "secrets",
    "getpass",
    "datetime",
    "glob",
    "fnmatch",
    "shlex",
    "calendar",
    "html",
    "colorsys",
    "urllib.request",
    "urllib.error",
    "urllib.parse",
    "warnings",
    "bytest",
    "gpu",
    "window",
    "gui",
];

/// What a name refers to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Definition {
    /// A name bound inside a function, a comprehension or a class body: a parameter, a
    /// variable, a type parameter or a field. The id is the `Name` node of its first binding in
    /// the same file, so every use of one variable carries the same id.
    Local(NodeId),
    /// A function, class, constant or type alias defined at the top level of a module. The id
    /// is the `Name` node of the definition, in the given file.
    Item(File, NodeId),
    /// A module or package of the program, named by an import, such as `physics` after
    /// `import physics.nbody`.
    Module(ModuleName),
    /// A standard library module, or one of its members when `member` is set. Not checked until
    /// the standard library exists (roadmap 1.13).
    Standard {
        /// The module, one of [`STANDARD_MODULES`].
        module: &'static str,
        /// The member, such as `sqrt` in `math.sqrt`.
        member: Option<String>,
    },
    /// A name the language provides, one of [`BUILTINS`].
    Builtin(&'static str),
}

/// The names of one file, resolved: the definition each name refers to, and the errors found.
///
/// ```
/// use database::{Definition, Resolution};
/// use syntax::{Role, SyntaxKind, TreeBuilder};
/// use source::FileId;
///
/// // `print`: a module whose only name is node 2.
/// let mut builder = TreeBuilder::new(FileId::from_index(0));
/// builder.open(SyntaxKind::Module, Role::Root, 0, 5);
/// builder.open(SyntaxKind::ExpressionStatement, Role::Body, 0, 5);
/// builder.leaf(SyntaxKind::Name, Role::Value, 0, 5);
/// builder.close();
/// builder.close();
/// let tree = builder.finish();
/// let name = tree.children(tree.children(tree.root()).next().unwrap()).next().unwrap();
///
/// let resolution = Resolution::new(vec![(name, Definition::Builtin("print"))], Vec::new());
/// assert_eq!(resolution.definition(name), Some(&Definition::Builtin("print")));
/// assert_eq!(resolution.definition(tree.root()), None);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolution {
    /// Each resolved `Name` node and its definition, sorted by node.
    references: Vec<(NodeId, Definition)>,
    /// One error per name that refers to nothing, import that finds nothing, or definition
    /// that clashes with another, in source order.
    diagnostics: Vec<Diagnostic>,
}

impl Resolution {
    /// Bundles the resolved names, in any order, with the errors found resolving them.
    #[must_use]
    pub fn new(mut references: Vec<(NodeId, Definition)>, diagnostics: Vec<Diagnostic>) -> Self {
        references.sort_by_key(|&(node, _)| node);
        Self {
            references,
            diagnostics,
        }
    }

    /// What the `Name` node `name` refers to, or `None` if it is not a resolved name: a name
    /// that refers to nothing, an attribute such as `y` in `x.y` that only types can resolve,
    /// a keyword argument's name, or any other node.
    ///
    /// Cost: a binary search, `O(log n)` in the number of names in the file.
    #[must_use]
    pub fn definition(&self, name: NodeId) -> Option<&Definition> {
        self.references
            .binary_search_by_key(&name, |&(node, _)| node)
            .ok()
            .map(|index| &self.references[index].1)
    }

    /// The names bound inside the function around the `Lambda` node `lambda` of `tree` that the
    /// lambda reads: the `Name` node of each one's first binding with the node of its first use
    /// in the lambda, in the order of those uses. The lambda's own parameters and the variables
    /// of comprehensions inside it are left out. A type parameter, `T` in `T(1)`, is listed
    /// too, since only types can tell it from a variable.
    ///
    /// The type checker, which gives a lambda's value the types of these, and lowering, which fills
    /// it, both read them here, so they cannot disagree on the order (the decision 0026 amendment
    /// of 2026-12-23).
    ///
    /// Cost: one walk over the lambda, with a binary search for each name.
    ///
    /// ```
    /// use database::{Definition, Resolution};
    /// use source::FileId;
    /// use syntax::{Role, SyntaxKind, TreeBuilder};
    ///
    /// // `k` beside `lambda x: x * k`.
    /// let mut builder = TreeBuilder::new(FileId::from_index(0));
    /// builder.open(SyntaxKind::Module, Role::Root, 0, 17);
    /// builder.leaf(SyntaxKind::Name, Role::Body, 0, 1);
    /// builder.open(SyntaxKind::Lambda, Role::Body, 2, 17);
    /// builder.open(SyntaxKind::Parameters, Role::Parameters, 9, 10);
    /// builder.open(SyntaxKind::Parameter, Role::Item, 9, 10);
    /// builder.leaf(SyntaxKind::Name, Role::Name, 9, 10);
    /// builder.close();
    /// builder.close();
    /// builder.open(SyntaxKind::BinaryOperation, Role::Body, 12, 17);
    /// builder.leaf(SyntaxKind::Name, Role::Left, 12, 13);
    /// builder.leaf(SyntaxKind::Name, Role::Right, 16, 17);
    /// builder.close();
    /// builder.close();
    /// builder.close();
    /// let tree = builder.finish();
    ///
    /// let outer = tree.child(tree.root(), Role::Body).unwrap();
    /// let lambda = tree.children(tree.root()).nth(1).unwrap();
    /// let product = tree.child(lambda, Role::Body).unwrap();
    /// let (x, k) = (tree.child(product, Role::Left), tree.child(product, Role::Right));
    /// let parameters = tree.child(lambda, Role::Parameters).unwrap();
    /// let parameter = tree.children(parameters).next().unwrap();
    /// let own = tree.child(parameter, Role::Name).unwrap();
    /// let references = vec![
    ///     (x.unwrap(), Definition::Local(own)),
    ///     (k.unwrap(), Definition::Local(outer)),
    /// ];
    /// let resolution = Resolution::new(references, Vec::new());
    /// assert_eq!(resolution.captured(&tree, lambda), [(outer, k.unwrap())]);
    /// ```
    #[must_use]
    pub fn captured(&self, tree: &SyntaxTree, lambda: NodeId) -> Vec<(NodeId, NodeId)> {
        let inside = tree.span(lambda);
        let mut found: Vec<(NodeId, NodeId)> = Vec::new();
        let mut pending = vec![lambda];
        while let Some(node) = pending.pop() {
            if let Some(&Definition::Local(binding)) = self.definition(node) {
                let bound = tree.span(binding);
                let own = bound.start() >= inside.start() && bound.end() <= inside.end();
                if !own && found.iter().all(|&(earlier, _)| earlier != binding) {
                    found.push((binding, node));
                }
            }
            let children: Vec<NodeId> = tree.children(node).collect();
            pending.extend(children.into_iter().rev());
        }
        found
    }

    /// Every resolved name and its definition, in source order.
    #[must_use]
    pub fn references(&self) -> &[(NodeId, Definition)] {
        &self.references
    }

    /// One error per name that refers to nothing, import that finds nothing, or definition that
    /// clashes with another, in source order.
    #[must_use]
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
}
