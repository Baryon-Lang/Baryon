"""Records what indexing Photutils' lists of sources gives, for `indexing.byn` to print the same:
`SourceCatalog`, `ApertureStats`, `IsophoteList`, `EPSFStars` and `SegmentationImage` (roadmap
4.7.20).

Run with Python 3.13, NumPy 2, AstroPy 8.0.3 and Photutils 3.1.1: `python record.py >
indexing.txt`, with the variables that `../rounded/README.md` sets.
"""

import warnings

import numpy as np
from astropy.stats import SigmaClip
from photutils.aperture import ApertureStats, CircularAperture
from photutils.isophote import Ellipse, EllipseGeometry
from photutils.psf import EPSFStar, EPSFStars
from photutils.segmentation import SegmentationImage, SourceCatalog


def show(name, values):
    """Prints a name and each number of `values` to ten digits."""
    print(name, *(f"{value:.9e}" for value in np.ravel(values)))


def whole(name, values):
    """Prints a name and each whole number of `values`."""
    print(name, *(int(value) for value in np.ravel(values)))


def catalogs(data, segm):
    """Prints catalogs of some of the sources of `data`."""
    catalog = SourceCatalog(data, segm)
    print("catalog", len(catalog))
    some = {"first": catalog[0], "last": catalog[-1], "slice": catalog[1:4],
            "tail": catalog[-2:], "backward": catalog[::-2], "list": catalog[[4, -6, 2]],
            "sorted": catalog[np.argsort(catalog.segment_flux)],
            "bright": catalog[catalog.segment_flux > 600.0]}
    for name, part in some.items():
        whole(f"{name} labels", part.labels)
        show(f"{name} flux", part.segment_flux)
        show(f"{name} centroid", part.x_centroid)
        show(f"{name} kron", part.kron_flux)
    show("again", catalog[1:5][::2][1].segment_flux)
    for source in catalog:
        show("source", [source.max_value, source.y_centroid])


def statistics(data):
    """Prints statistics of some apertures on `data`."""
    aperture = CircularAperture([(8.0, 9.0), (30.5, 12.0), (52.0, 10.0), (12.0, 32.0)], r=5.0)
    stats = ApertureStats(data, aperture, sigma_clip=SigmaClip(sigma=2.5))
    print("statistics", len(stats))
    some = {"first": stats[0], "last": stats[-1], "slice": stats[1:3], "list": stats[[2, 0]],
            "sorted": stats[np.argsort(stats.sum)], "bright": stats[stats.median > 9.0]}
    for name, part in some.items():
        whole(f"{name} ids", part.id)
        show(f"{name} sum", part.sum)
        show(f"{name} median", part.median)
        show(f"{name} fwhm", part.fwhm.value)
    for one in stats:
        whole("shape", one.data_cutout.shape)


def isophotes():
    """Prints isophotes of a model galaxy."""
    i, j = np.mgrid[:60, :60]
    galaxy = 1000.0 * np.exp(-((j - 30.0)**2 + 4.0 * (i - 30.0)**2) / 300.0)
    found = Ellipse(galaxy, EllipseGeometry(30.0, 30.0, 10.0, 0.4, 0.0)).fit_image(maxsma=20.0)
    print("isophotes", len(found))
    show("one", [found[12].sma, found[12].intens, found[-1].sma, found[-1].intens])
    show("slice", found[3:20:4].sma)
    both = found[-2:] + found[:2]
    show("both", both.intens)
    both.extend(found[7:9])
    both.insert(1, found[5])
    both.insert(-1, found[6])
    show("inserted", both.sma)
    del both[0]
    del both[-2]
    both[1] = found[10]
    show("deleted", both.sma)
    show("total", sum(iso.sma for iso in found))


def main():
    """Prints every case."""
    warnings.simplefilter("ignore")
    i, j = np.mgrid[:44, :64]
    data = ((37 * i + 61 * j) % 23) / 40.0
    labels = np.zeros(data.shape, int)
    places = [(9, 8), (12, 30), (10, 52), (32, 12), (30, 33), (33, 55)]
    for k, (y, x) in enumerate(places):
        near = (j - x)**2 / (1.0 + 0.3 * k) + (i - y)**2
        data += (30.0 + 9.0 * ((k * 5) % 7)) * np.exp(-near / 6.0)
        labels[near < 16.0] = 3 * k + 2
    segm = SegmentationImage(labels)
    catalogs(data, segm)
    statistics(data)
    isophotes()
    stars = EPSFStars([EPSFStar(data[y - 5:y + 6, x - 5:x + 6]) for y, x in places])
    print("stars", len(stars))
    show("star", [stars[1].flux, stars[-1].flux])
    show("fluxes", [star.flux for star in stars])
    part = segm[5:20, 25:]
    whole(f"part {part.shape[0]} {part.shape[1]}", part.labels)
    whole("areas", part.areas)
    whole("rows", [segm[-20:, :].n_labels, segm[::2, ::2].areas.sum()])
    try:
        print(segm[4:4, :].n_labels)
    except ValueError as error:
        print(error)


if __name__ == "__main__":
    main()
