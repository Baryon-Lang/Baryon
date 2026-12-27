"""Prints with AstroPy 8.0.3 what `covariance.byn` prints with Baryon (roadmap 4.2.15.11).

    python3 -I covariance.py > covariance.txt
"""

import warnings

import numpy as np
from astropy.nddata import Covariance

warnings.simplefilter("ignore")


# Parts and new variances keep the unit in Baryon, where AstroPy drops it.
KEPT = {"ones": "adu2", "column": "adu2", "row": "adu2", "order": "adu2"}


def show(name: str, cov: Covariance):
    print(name, cov, KEPT.get(name, cov.unit), cov.nnz, cov.stored_nnz)
    whole = cov.to_dense()
    for i in range(len(whole)):
        print(" ".join([f"{value:.12f}" for value in whole[i, :]]))


def main() -> None:
    # A spectrum of 12 values smoothed over three, each new value every other old one.
    smooth: np.ndarray = np.zeros((5, 12))
    for i in range(5):
        smooth[i, 2 * i] = 0.25
        smooth[i, 2 * i + 1] = 0.5
        smooth[i, 2 * i + 2] = 0.25
    variance = np.linspace(1.0, 3.2, 12)
    line = Covariance.from_matrix_multiplication(smooth, variance, unit="adu2")
    show("line", line)
    print(line.variance)
    twice = Covariance.from_matrix_multiplication(smooth[:3, :5], line.to_dense())
    show("twice", twice)

    matrix = np.array([
        [2.0, 1.0, 0.0, 0.0], [1.0, 3.0, 0.5, 0.0], [0.0, 0.5, 1.0, 0.25], [0.0, 0.0, 0.25, 4.0],
    ])
    image = Covariance(matrix, data_shape=(2, 2), unit="adu2")
    show("image", image)
    rows, columns, values = image.find()
    print(rows, columns, values)
    rows, columns, values = image.find(correlation=True)
    print(rows, columns, values)
    rows, columns, values = image.coordinate_data()
    print(rows, columns, values)
    print(image.to_dense(correlation=True))
    print(image.data_index_map)
    show("ones", image.apply_new_variance(np.array([1.0, 2.0, 3.0, 4.0])))
    show("column", image.match_to_data_slice(np.s_[:, 1]))
    show("row", image.match_to_data_slice(np.s_[:1, :]))
    show("order", line.match_to_data_slice(np.array([4, 3, 1])))

    show("no small rho", Covariance.from_array(matrix, rho_tol=0.2))
    show("no small cov", Covariance.from_array(matrix, cov_tol=0.6, data_shape=(4, 1)))
    show("alone", Covariance.from_variance(np.array([1.0, 0.5, 2.5]), unit="Jy2"))
    draws = np.array([
        [1.0, 2.0, 4.0, 3.5, 1.5], [0.5, 1.0, 2.5, 1.5, 1.0], [9.0, 7.0, 8.0, 7.5, 8.5],
    ])
    show("draws", Covariance.from_samples(draws))
    var, rho = Covariance.to_correlation(matrix)
    print(var, rho.toarray())
    print(Covariance.revert_correlation(var, rho).toarray())

    lopsided = Covariance(np.array([[1.0, 2.0], [3.0, 4.0]]))
    show("lopsided", lopsided)
    try:
        Covariance(np.array([[1.0, 2.0, 3.0], [3.0, 4.0, 5.0]]))
    except ValueError as error:
        print(error)
    try:
        Covariance(matrix, data_shape=(3, 2))
    except ValueError as error:
        print(error)
    try:
        Covariance.from_samples(np.array([[1.0], [2.0]]))
    except ValueError as error:
        print(error)
    try:
        Covariance.from_matrix_multiplication(smooth, np.array([1.0, 2.0]))
    except ValueError as error:
        print(error)
    try:
        image.apply_new_variance(np.array([1.0]))
    except ValueError as error:
        print(error)


main()
