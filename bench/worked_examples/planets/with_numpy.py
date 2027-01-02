"""The four giant planets round the Sun, by Newton's law of gravity, with NumPy's arrays."""

import sys

import numpy as np

G = 4.0 * np.pi * np.pi
"""The constant of gravity, in astronomical units, years and masses of the Sun."""
NAMES = ["Sun", "Jupiter", "Saturn", "Uranus", "Neptune"]


def main():
    """Reads the command line, works and prints."""
    years = int(sys.argv[1])
    steps_a_year = 100
    dt = 1.0 / steps_a_year
    masses = np.array([1.0, 9.548e-4, 2.859e-4, 4.366e-5, 5.151e-5])
    distances = np.array([0.0, 5.203, 9.537, 19.189, 30.070])
    places = np.stack([distances, np.zeros(5)], axis=1)
    speeds = np.zeros((5, 2))
    speeds[1:, 1] = np.sqrt(G / distances[1:])
    speeds[0] = -masses[1:] @ speeds[1:]
    one, other = np.triu_indices(5, 1)
    signs = np.zeros((5, len(one)))
    signs[one, np.arange(len(one))] = masses[other]
    signs[other, np.arange(len(one))] = -masses[one]

    def pull(dt):
        """Changes every speed by what the others' gravity does in the time `dt`."""
        apart = places[other] - places[one]
        squared = (apart * apart).sum(axis=1)
        strength = G * dt / (squared * np.sqrt(squared))
        speeds[:] += signs @ (strength[:, None] * apart)

    rounds = np.zeros(5, dtype=int)
    first = np.zeros(5)
    last = np.zeros(5)
    pull(dt / 2.0)
    for step in range(years * steps_a_year):
        before = places[:, 1] - places[0, 1]
        places += dt * speeds
        pull(dt)
        after = places[:, 1] - places[0, 1]
        crossed = (before < 0.0) & (after >= 0.0)
        if crossed.any():
            time = (step + before[crossed] / (before[crossed] - after[crossed])) * dt
            first[crossed] = np.where(rounds[crossed] == 0, time, first[crossed])
            last[crossed] = time
            rounds[crossed] += 1
    for i in range(1, 5):
        year = (last[i] - first[i]) / (rounds[i] - 1)
        print(f"{NAMES[i]:8} {rounds[i]:5} times round, {year:8.3f} years each")


main()
