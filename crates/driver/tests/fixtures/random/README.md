# Random numbers recorded from NumPy and Python

`draws.byn` draws from `default_rng` through every method, shape and form of seed;
`draws.txt` is what NumPy 2.5.5 prints for the same calls.

`record.py` runs the text of `draws.byn` as a Python program with NumPy's generator, so the two
make the same calls in the same order: `python -I record.py > draws.txt`.

`python.byn` draws through every method of `Random`, and `python.txt` is what Python 3.13 prints for
the same program with its own `random` module.

`wide.byn` and `wide.txt` do the same for `randint` and `randrange` with the widest ranges an `int`
has.
