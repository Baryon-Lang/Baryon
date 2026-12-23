"""The cases of Dilate, Erode, Distance Map and Normal Map, for `inside_gimp.py`: GIMP's operation
and its settings, for `soft.png`. `maps.byn` works out the same cases in the same order.
"""

SPREAD = "gegl:value-propagate"
DISTANCE = "gegl:distance-transform"
NORMALS = "gegl:normal-map"

MAPS = [(SPREAD, {"mode": "white"}), (SPREAD, {"mode": "black"})]
MAPS += [
    (DISTANCE, {"threshold-lo": 0.1, "normalize": False} | more)
    for more in [
        {"metric": "euclidean", "edge-handling": "below"},
        {"metric": "euclidean", "edge-handling": "above", "threshold-lo": 0.01},
        {"metric": "manhattan", "edge-handling": "below"},
        {"metric": "chebyshev", "edge-handling": "above", "threshold-lo": 0.01},
        {"averaging": 3},
        {"normalize": True, "threshold-hi": 0.9},
        {"threshold-lo": 0.0, "edge-handling": "above"},
    ]
]
MAPS += [
    (NORMALS, {"scale": 10.0} | more)
    for more in [{}, {"flip-x": True, "full-z": True}, {"flip-y": True, "tileable": True}]
]
