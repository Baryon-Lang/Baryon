"""The lines of `main.byn` in Python, with NumPy 2.5.5: writes `expected.txt`."""

import warnings

import numpy as np

warnings.simplefilter("ignore")
light = np.arange(0, 120000) * 7919 % 65521
frame = light.astype("u2").reshape(300, 400)
print(frame.std(), frame.var(), frame.std(ddof=1), frame.mean())
print(np.median(frame), np.median(frame[frame > 60000]))
cards = (light.reshape(300, 400) - 32760).astype("i2")
print(cards.std(), cards.var(ddof=1), np.median(cards))
small = frame[:5, :6]
print(np.median(small, axis=0), np.median(small, axis=1))
picture = (light % 256).astype("u1").reshape(300, 400)
print(picture.std(), np.median(picture))
stack = light[:60].reshape(3, 4, 5)
print(stack.std(), np.median(stack), np.median(stack, axis=0)[1, 2])
exposures = stack.astype("u2")
print(exposures.var(), np.median(exposures, axis=0)[3, 4], np.median(exposures))
long = (light * 30000).astype("i4")
print(long.std(), np.median(long), np.median(long.reshape(300, 400)))
print((frame > 30000).std(), np.zeros(0, "u2").std())
near = np.array([4000000000000000001, 4000000000000000003])
print(near.std(), near.var())
held = np.array([1, 2, 4, 9])
print(held.std(), held.var(ddof=1))
