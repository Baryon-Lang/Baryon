"""The filters of `filters.xcf` for `inside_gimp_filters.py`: GIMP's name, the picture that the
filter is for, and its settings. `soft` has colours and alpha everywhere; `spot`, for the fast
Gaussian, is flat near its edges because GIMP strays there. A list holds groups of settings, each
set after the one before it: which channel a setting is for is a setting too.
"""

GREEN = (0.2, 0.5, 0.1)  # in linear light, as every colour here
RANGE = {"low-input": 0.1, "high-input": 0.8, "gamma": 1.7, "low-output": 0.05, "high-output": 0.9}
RISE = [(0.0, 0.0), (0.4, 0.7), (1.0, 1.0)]

BLUR = "gegl:gaussian-blur"
CASES = [
    (BLUR, "spot", {"std-dev-x": 1.8, "std-dev-y": 2.6}),
    (BLUR, "spot", {"std-dev-x": 0.8, "std-dev-y": 3.0, "filter": "fir"}),
    (
        BLUR,
        "spot",
        {
            "std-dev-x": 4.0,
            "std-dev-y": 4.0,
            "filter": "iir",
            "clip-extent": False,
            "abyss-policy": "none",
        },
    ),
    ("gegl:box-blur", "soft", {"radius": 2}),
    ("gegl:motion-blur-linear", "soft", {"length": 7.5, "angle": 30.0}),
    (
        "gegl:median-blur",
        "soft",
        {"radius": 2, "high-precision": True, "neighborhood": "square", "percentile": 30.0},
    ),
    ("gegl:median-blur", "soft", {"radius": 1, "high-precision": True}),
    ("gegl:mean-curvature-blur", "soft", {"iterations": 6}),
    ("gegl:pixelize", "soft", {"size-x": 5, "size-y": 4, "offset-x": 2, "offset-y": 1}),
    (
        "gegl:pixelize",
        "soft",
        {
            "size-x": 9,
            "size-y": 8,
            "norm": "round",
            "ratio-x": 0.4,
            "ratio-y": 0.6,
            "background": GREEN,
        },
    ),
    ("gegl:unsharp-mask", "spot", {"std-dev": 2.0, "scale": 0.7}),
    ("gegl:unsharp-mask", "spot", {"std-dev": 0.6, "scale": 1.6, "threshold": 0.35}),
    ("gegl:high-pass", "spot", {"std-dev": 2.0, "contrast": 2.5}),
    ("gegl:difference-of-gaussians", "soft", {"radius1": 0.6, "radius2": 0.9}),
    ("gegl:edge-laplace", "soft", {}),
    ("gegl:local-threshold", "spot", {"radius": 2.0, "low": 0.35, "high": 1.0}),
    ("gimp:levels", "soft", RANGE | {"trc": "PERCEPTUAL"}),
    ("gimp:levels", "soft", RANGE | {"trc": "LINEAR"}),
    (
        "gimp:levels",
        "soft",
        [
            {"trc": "PERCEPTUAL", "gamma": 1.5},
            {"channel": "RED"} | RANGE,
            {"channel": "ALPHA", "low-output": 0.2},
        ],
    ),
    (
        "gimp:curves",
        "soft",
        [
            {"channel": "VALUE", "curve": RISE},
            {"channel": "BLUE", "curve": [(0.2, 0.1), (0.8, 0.9)]},
        ],
    ),
    ("gimp:curves", "soft", [{"trc": "LINEAR"}, {"channel": "VALUE", "curve": RISE}]),
    (
        "gimp:hue-saturation",
        "soft",
        [
            {"range": "ALL", "hue": 0.1, "saturation": 0.3, "lightness": 0.2},
            {"range": "RED", "hue": -0.2, "saturation": -0.4, "overlap": 0.5},
            {"range": "CYAN", "hue": 0.3, "lightness": -0.3},
        ],
    ),
    ("gimp:colorize", "soft", {"color": (0.6, 0.2, 0.2)}),
    ("gimp:threshold", "soft", {"low": 0.3, "high": 0.7}),
    ("gimp:threshold", "soft", {"low": 0.3, "high": 0.7, "channel": "RED"}),
    ("gimp:threshold", "soft", {"low": 0.3, "high": 0.7, "channel": "LUMINANCE"}),
    ("gimp:posterize", "soft", {"levels": 5}),
    ("gimp:desaturate", "soft", {"mode": "LUMINANCE"}),
    ("gimp:desaturate", "soft", {"mode": "LUMA"}),
    ("gimp:desaturate", "soft", {"mode": "AVERAGE"}),
    ("gegl:exposure", "soft", {"black-level": 0.05, "exposure": 1.0}),
    ("gegl:saturation", "soft", {"scale": 1.6}),
    ("gegl:sepia", "soft", {"scale": 0.4}),
    ("gegl:sepia", "soft", {"scale": 1.0, "srgb": False}),
    (
        "gegl:channel-mixer",
        "soft",
        {
            "rr-gain": 0.7,
            "rg-gain": 0.4,
            "rb-gain": -0.2,
            "gr-gain": 0.1,
            "preserve-luminosity": True,
        },
    ),
    ("gegl:mono-mixer", "soft", {"red": 0.5, "green": 0.3, "blue": 0.4}),
    (
        "gegl:color-temperature",
        "soft",
        {"original-temperature": 5000.0, "intended-temperature": 9000.0},
    ),
    ("gegl:hue-chroma", "soft", {"hue": -30.0, "chroma": 10.0, "lightness": -10.0}),
    (
        "gegl:color-to-alpha",
        "soft",
        {"color": GREEN, "transparency-threshold": 0.1, "opacity-threshold": 0.6},
    ),
    ("gegl:invert-gamma", "soft", {}),
    ("gegl:invert-linear", "soft", {}),
    ("gegl:value-invert", "soft", {}),
    ("gegl:stretch-contrast", "soft", {}),
    ("gegl:stretch-contrast", "soft", {"keep-colors": False, "perceptual": True}),
    ("gegl:stretch-contrast-hsv", "soft", {}),
    ("gegl:color-enhance", "soft", {}),
    ("gegl:rgb-clip", "soft", {"low-limit": 0.2, "high-limit": 0.7}),
    ("gegl:edge-sobel", "soft", {"horizontal": True, "vertical": False, "keep-sign": False}),
]
CASES += [
    ("gegl:edge", "soft", {"algorithm": name, "amount": amount, "border-behavior": border})
    for name, amount, border in [
        ("sobel", 3.0, "clamp"),
        ("prewitt", 1.5, "none"),
        ("gradient", 1.5, "clamp"),
        ("roberts", 0.4, "clamp"),
        ("differential", 0.8, "loop"),
        ("laplace", 1.5, "white"),
    ]
]

SHADOW = {"x": 6.0, "y": -4.0, "radius": 2.3, "color": GREEN, "opacity": 0.8}
HARD = SHADOW | {"radius": 0.0, "opacity": 1.0}
MATRIX = "gegl:convolution-matrix"
DISTANCE = "gegl:distance-transform"
# The filters of `filters-more.xcf`.
MORE = [
    ("gegl:alien-map", "soft", {"cpn-1-frequency": 2.0, "cpn-2-phaseshift": 70.0}),
    (
        "gegl:alien-map",
        "soft",
        {"color-model": "hsl", "cpn-3-frequency": 1.5, "cpn-1-keep": True},
    ),
    ("gegl:dropshadow", "soft", SHADOW),
    ("gegl:dropshadow", "soft", SHADOW | {"radius": 0.7, "x": -3.0, "y": 5.0}),
    ("gegl:dropshadow", "soft", SHADOW | {"radius": 1.1, "grow-radius": 3.0}),
    ("gegl:dropshadow", "soft", HARD | {"grow-radius": 2.4}),
    ("gegl:dropshadow", "soft", HARD | {"grow-radius": 2.0, "grow-shape": "diamond"}),
    ("gegl:dropshadow", "soft", HARD | {"grow-radius": -2.0}),
    ("gegl:dropshadow", "soft", HARD | {"grow-radius": -1.6, "grow-shape": "square"}),
    ("gegl:dropshadow", "soft", HARD | {"x": 2.5, "y": -1.75}),
    ("gegl:dropshadow", "spot", SHADOW | {"x": 9.0, "y": 7.0}),
    ("gegl:image-gradient", "soft", {}),
    ("gegl:image-gradient", "soft", {"output-mode": "direction"}),
    ("gegl:image-gradient", "soft", {"output-mode": "both"}),
    (MATRIX, "soft", {"b2": -1.0, "c3": 3.0, "d4": 0.5}),
    (
        MATRIX,
        "soft",
        {"a1": 1.0, "e4": 2.0, "divisor": 3.0, "offset": 0.1, "normalize": False, "red": False},
    ),
    (MATRIX, "soft", {"b3": 1.0, "border": "loop", "alpha-weight": False, "alpha": False}),
    (MATRIX, "soft", {"b3": 1.0, "c1": 1.0, "border": "none"}),
    (DISTANCE, "spot", {}),
    (DISTANCE, "soft", {"metric": "chebyshev", "threshold-lo": 0.3, "threshold-hi": 0.8}),
    (
        DISTANCE,
        "soft",
        {"metric": "manhattan", "threshold-lo": 0.2, "averaging": 4, "edge-handling": "above"},
    ),
    (DISTANCE, "soft", {"threshold-lo": 0.3, "normalize": False}),
    ("gegl:normal-map", "soft", {}),
    ("gegl:normal-map", "soft", {"scale": 4.0, "flip-x": True, "full-z": True}),
    ("gegl:normal-map", "soft", {"scale": 4.0, "flip-y": True, "tileable": True}),
    ("gegl:normal-map", "soft", {"x-component": "blue", "y-component": "red"}),
]
