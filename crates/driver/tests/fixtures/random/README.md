# Random numbers recorded from NumPy

`draws.byn` draws from `default_rng` through every method, shape and form of seed;
`draws.txt` is what NumPy 2.5.5 prints for the same calls.

`record.py` runs the text of `draws.byn` as a Python program with NumPy's generator, so the two
make the same calls in the same order: `python -I record.py > draws.txt`.
