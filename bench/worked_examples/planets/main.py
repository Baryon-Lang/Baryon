"""The four giant planets round the Sun, by Newton's law of gravity, in plain Python."""

import sys
from math import pi, sqrt

G = 4.0 * pi * pi
"""The constant of gravity, in astronomical units, years and masses of the Sun."""


class Body:
    """One body: its name, mass, place and speed."""

    def __init__(self, name, mass, place, speed):
        self.name = name
        self.mass = mass
        self.x, self.y = place
        self.u, self.v = speed


def circling(name, mass, distance):
    """A planet started on a circle round the Sun."""
    return Body(name, mass, (distance, 0.0), (0.0, sqrt(G / distance)))


def solar_system():
    """The Sun and the four giant planets in a line. The Sun moves a little against the planets,
    so that the five together stay in one place."""
    bodies = [
        Body("Sun", 1.0, (0.0, 0.0), (0.0, 0.0)),
        circling("Jupiter", 9.548e-4, 5.203),
        circling("Saturn", 2.859e-4, 9.537),
        circling("Uranus", 4.366e-5, 19.189),
        circling("Neptune", 5.151e-5, 30.070),
    ]
    for body in bodies[1:]:
        bodies[0].v -= body.mass * body.v
    return bodies


def pull(bodies, dt):
    """Changes every speed by what the others' gravity does in the time `dt`."""
    for i, one in enumerate(bodies):
        for other in bodies[i + 1 :]:
            x = other.x - one.x
            y = other.y - one.y
            squared = x * x + y * y
            strength = G * dt / (squared * sqrt(squared))
            one.u += strength * other.mass * x
            one.v += strength * other.mass * y
            other.u -= strength * one.mass * x
            other.v -= strength * one.mass * y


def main():
    """Reads the command line, works and prints."""
    years = int(sys.argv[1])
    steps_a_year = 100
    dt = 1.0 / steps_a_year
    bodies = solar_system()
    rounds = [0] * len(bodies)
    first = [0.0] * len(bodies)
    last = [0.0] * len(bodies)
    pull(bodies, dt / 2.0)
    for step in range(years * steps_a_year):
        before = [body.y - bodies[0].y for body in bodies]
        for body in bodies:
            body.x += dt * body.u
            body.y += dt * body.v
        pull(bodies, dt)
        for i in range(1, len(bodies)):
            after = bodies[i].y - bodies[0].y
            if before[i] < 0.0 <= after:
                time = (step + before[i] / (before[i] - after)) * dt
                if rounds[i] == 0:
                    first[i] = time
                last[i] = time
                rounds[i] += 1
    for i in range(1, len(bodies)):
        year = (last[i] - first[i]) / (rounds[i] - 1)
        print(f"{bodies[i].name:8} {rounds[i]:5} times round, {year:8.3f} years each")


main()
