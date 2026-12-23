"""The colour models that Decompose is recorded for, and the colours that Gradient Map and Palette
Map give, for `inside_gimp.py`, all on `chart.png`. `parts.byn` works them out in the same order.
"""

MODELS = ["hsv", "hsl", "cmyk", "lab", "lch", "ycbcr470", "ycbcr709"]

# In linear light: the two ends of a gradient, and the seven colours of a palette.
ENDS = [(0.0, 0.1, 0.4), (1.0, 0.5, 0.0)]
PALETTE = [(k / 6, 1 - k / 6, k % 2) for k in range(7)]
