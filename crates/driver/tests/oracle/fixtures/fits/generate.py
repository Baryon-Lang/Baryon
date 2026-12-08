"""Deterministic fixture generator for the FITS (`fits`) oracle differential suite.

Run with:
    uv run --with numpy==2.5.5 --with astropy==8.0.3 python3 generate.py
"""

from __future__ import annotations

import hashlib
import json
import os
import tempfile
from pathlib import Path
from typing import Any

import astropy
import numpy as np
from astropy.io import fits

HERE = Path(__file__).resolve().parent


def fnv1a64(data: bytes) -> str:
    """Computes the 64-bit FNV-1a digest of `data` as 16 lowercase hex chars."""
    digest = 0xCBF29CE484222325
    for byte in data:
        digest = ((digest ^ byte) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return f"{digest:016x}"


def sha256_hex(data: bytes) -> str:
    """Computes the SHA-256 hex digest of `data`."""
    return hashlib.sha256(data).hexdigest()


def array_hex(arr: np.ndarray) -> str:
    """Returns little-endian native-order bytes as lowercase hex for an ndarray."""
    dtype = arr.dtype.newbyteorder("<") if arr.dtype.byteorder == ">" else arr.dtype
    return np.ascontiguousarray(arr.astype(dtype)).tobytes().hex()


def image_entry(data: np.ndarray) -> dict[str, Any]:
    """Extracts expected dtype, shape, and little-endian hex bytes from an AstroPy array."""
    arr = np.asarray(data)
    return {
        "dtype": str(arr.dtype),
        "shape": list(arr.shape),
        "hex": array_hex(arr),
    }


def file_digest(path: Path) -> dict[str, Any]:
    """Computes `size`, `fnv1a64`, and `sha256` for `path`."""
    raw = path.read_bytes()
    return {
        "size": len(raw),
        "fnv1a64": fnv1a64(raw),
        "sha256": sha256_hex(raw),
    }


def make_all_dtype_arrays() -> list[tuple[str, np.ndarray]]:
    """Returns deterministic test arrays for all 10 Baryon/FITS numeric dtypes."""
    return [
        ("u8", np.array([[0, 1, 127], [128, 200, 255]], dtype=np.uint8)),
        ("i8", np.array([[-128, -1, 0], [1, 42, 127]], dtype=np.int8)),
        ("i16", np.array([[-32768, -257, 0], [1, 257, 32767]], dtype=np.int16)),
        ("u16", np.array([[0, 1, 32767], [32768, 50000, 65535]], dtype=np.uint16)),
        ("i32", np.array([[-2147483648, -65537, 0], [1, 65537, 2147483647]], dtype=np.int32)),
        (
            "u32",
            np.array([[0, 1, 2147483647], [2147483648, 3000000000, 4294967295]], dtype=np.uint32),
        ),
        (
            "i64",
            np.array(
                [[-9223372036854775808, -4294967297, 0], [1, 4294967297, 9223372036854775807]],
                dtype=np.int64,
            ),
        ),
        (
            "u64",
            np.array(
                [
                    [0, 1, 9223372036854775807],
                    [9223372036854775808, 12000000000000000000, 18446744073709551615],
                ],
                dtype=np.uint64,
            ),
        ),
        (
            "f32",
            np.array([[0.0, -0.0, -3.5], [1.25e-5, float("inf"), float("-inf")]], dtype=np.float32),
        ),
        (
            "f64",
            np.array(
                [[0.0, -0.0, 1.2345678901234567], [-1e-200, float("inf"), float("-inf")]],
                dtype=np.float64,
            ),
        ),
    ]


def build_dtypes_and_specials() -> dict[str, Any]:
    """Generates `dtypes.fits` (all 10 dtypes across HDU 0..9) and `specials.fits` (NaNs)."""
    dtypes_path = HERE / "dtypes.fits"
    arrays = make_all_dtype_arrays()
    hdus: list[fits.hdu.base.ExtensionHDU | fits.PrimaryHDU] = []
    for idx, (name, arr) in enumerate(arrays):
        if idx == 0:
            hdus.append(fits.PrimaryHDU(arr))
        else:
            hdus.append(fits.ImageHDU(arr, name=name.upper()))
    fits.HDUList(hdus).writeto(dtypes_path, overwrite=True)

    specials_path = HERE / "specials.fits"
    f32_nan = np.array([float("inf"), float("-inf"), float("nan"), -0.0, 1e-40], dtype=np.float32)
    f64_nan = np.array(
        [float("inf"), float("-inf"), float("nan"), -0.0, 5e-324], dtype=np.float64
    )
    fits.HDUList([fits.PrimaryHDU(f32_nan), fits.ImageHDU(f64_nan, name="F64SPEC")]).writeto(
        specials_path, overwrite=True
    )

    out: dict[str, Any] = {}
    with fits.open(dtypes_path) as hdul:
        for idx, (name, _) in enumerate(arrays):
            out[f"dtype.{name}"] = image_entry(hdul[idx].data)
    out["widening.i16_as_f32"] = image_entry(arrays[2][1].astype(np.float32))
    out["widening.i16_as_f64"] = image_entry(arrays[2][1].astype(np.float64))
    out["widening.u16_as_f64"] = image_entry(arrays[3][1].astype(np.float64))
    out["widening.i32_as_f64"] = image_entry(arrays[4][1].astype(np.float64))
    with fits.open(specials_path) as hdul:
        out["specials.f32"] = image_entry(hdul[0].data)
        out["specials.f64"] = image_entry(hdul[1].data)
    return out


def build_shapes_scaling_and_multi() -> dict[str, Any]:
    """Generates `shapes.fits`, `scaling.fits`, `multi_skip.fits`, and error fixtures."""
    out: dict[str, Any] = {}

    # 1D, 2D, 3D, and 4D non-square arrays for axis-reversal verification.
    a1 = np.array([10, -20, 30, -40, 50], dtype=np.int32)
    a2 = np.arange(15, dtype=np.int16).reshape((3, 5)) - 4
    a3 = (np.arange(24, dtype=np.float32).reshape((2, 3, 4)) - 5.0) * np.float32(0.5)
    a4 = np.arange(60, dtype=np.int16).reshape((2, 3, 2, 5)) * 3 - 20
    shapes_path = HERE / "shapes.fits"
    fits.HDUList(
        [
            fits.PrimaryHDU(a1),
            fits.ImageHDU(a2, name="D2"),
            fits.ImageHDU(a3, name="D3"),
            fits.ImageHDU(a4, name="D4"),
        ]
    ).writeto(shapes_path, overwrite=True)
    with fits.open(shapes_path) as hdul:
        out["shapes.d1"] = image_entry(hdul[0].data)
        out["shapes.d2"] = image_entry(hdul[1].data)
        out["shapes.d3"] = image_entry(hdul[2].data)
        out["shapes.d4"] = image_entry(hdul[3].data)

    # BSCALE / BZERO scaling across integer and float BITPIX.
    s_pos = fits.PrimaryHDU(np.array([[1.0, 2.5], [3.5, 4.5]], dtype=np.float64))
    s_pos.scale("int16", bscale=0.5, bzero=10.0)

    s_neg = fits.ImageHDU(np.array([[98.0, 99.25], [100.5, 102.0]], dtype=np.float64), name="NEG")
    s_neg.scale("int16", bscale=-0.25, bzero=100.0)

    # Raw integer storage with non-power-of-two decimal scaling to compare f32 vs f64 precision.
    raw_i32 = np.array([[-15, 0, 7], [12, 100, -200]], dtype=np.int32)
    s_i32 = fits.ImageHDU(raw_i32, name="SCALED_I32")
    s_i32.header["BSCALE"] = 0.1
    s_i32.header["BZERO"] = -5.5

    raw_f32 = np.array([[1.0, -2.0], [3.5, -0.5]], dtype=np.float32)
    s_f32 = fits.ImageHDU(raw_f32, name="SCALED_F32")
    s_f32.header["BSCALE"] = 2.5
    s_f32.header["BZERO"] = -1.25

    scaling_path = HERE / "scaling.fits"
    fits.HDUList([s_pos, s_neg, s_i32, s_f32]).writeto(scaling_path, overwrite=True)
    with fits.open(scaling_path) as hdul:
        out["scaling.pos_f64"] = image_entry(np.asarray(hdul[0].data, dtype=np.float64))
        out["scaling.pos_f32"] = image_entry(np.asarray(hdul[0].data, dtype=np.float32))
        out["scaling.neg_f64"] = image_entry(np.asarray(hdul[1].data, dtype=np.float64))
        out["scaling.i32_f64"] = image_entry(np.asarray(hdul[2].data, dtype=np.float64))
        out["scaling.i32_f32"] = image_entry(np.asarray(hdul[2].data, dtype=np.float32))
        out["scaling.f32_f64"] = image_entry(np.asarray(hdul[3].data, dtype=np.float64))
        out["scaling.f32_f32"] = image_entry(np.asarray(hdul[3].data, dtype=np.float32))

    # Multi-HDU skipping non-image BinTableHDU in ext=1.
    col1 = fits.Column(name="label", format="8A", array=np.array(["alpha", "beta"]))
    col2 = fits.Column(name="val", format="D", array=np.array([1.5, 2.5]))
    tbl = fits.BinTableHDU.from_columns([col1, col2], name="CATALOG")
    ext2 = fits.ImageHDU(np.array([[1, -2, 3], [4, -5, 6]], dtype=np.int32), name="SCI1")
    ext3 = fits.ImageHDU(np.array([[1.25, -2.5], [3.75, 4.0], [-5.5, 0.5]], dtype=np.float64), name="SCI2")
    multi_path = HERE / "multi_skip.fits"
    fits.HDUList([fits.PrimaryHDU(), tbl, ext2, ext3]).writeto(multi_path, overwrite=True)
    with fits.open(multi_path) as hdul:
        out["multi.ext2"] = image_entry(hdul[2].data)
        out["multi.ext3"] = image_entry(hdul[3].data)

    # Bad / truncated files for OSError validation.
    (HERE / "bad_magic.fits").write_bytes(b"not a fits file\n")
    valid_bytes = (HERE / "dtypes.fits").read_bytes()
    (HERE / "truncated.fits").write_bytes(valid_bytes[: 2880 + 4])
    return out


def build_headers_fixture() -> dict[str, Any]:
    """Generates `headers.fits` and returns expected AstroPy parsed card values."""
    hdr = fits.Header()
    hdr["OBJECT"] = ("M31", "target galaxy")
    hdr["EMPTY"] = ""
    hdr["SPACES"] = "        "
    hdr["TRAIL"] = "NGC224   "
    hdr["QUOTE"] = ("O'Brien", "with apostrophe")
    hdr["SLASH"] = ("a/b/c", "slash inside string")
    hdr["LONG1C"] = ("x" * 50, "fits 1 card")
    hdr["NCOMBINE"] = (3, "frame count")
    hdr["NEGI"] = (-42, "negative int")
    hdr["IMAX"] = 9223372036854775807
    hdr["IMIN"] = -9223372036854775808
    hdr["EXPTIME"] = (30.5, "seconds")
    hdr["NEGZERO"] = -0.0
    hdr["SCIFLT"] = (1.25e-5, "scientific")
    hdr["DONE"] = (True, "flag true")
    hdr["SKIPPED"] = (False, "flag false")
    hdr["COMMENT"] = "a valueless comment card"
    hdr["HISTORY"] = "created for oracle"

    # Inject a Fortran D-exponent card cleanly.
    hdu = fits.PrimaryHDU(np.array([[1.0, 2.0], [3.0, 4.0]], dtype=np.float64), header=hdr)
    hdu.header.append(fits.Card.fromstring("DECVAL  =              1.5D-03 / D exponent float"))

    path = HERE / "headers.fits"
    hdu.writeto(path, overwrite=True)

    cont_hdu = fits.PrimaryHDU(np.array([[1.0, 2.0]], dtype=np.float64))
    cont_hdu.header["LONGCONT"] = ("a" * 80, "forces CONTINUE")
    cont_hdu.writeto(HERE / "continue_card.fits", overwrite=True)

    # Read back with AstroPy to ground-truth every value.
    parsed = fits.getheader(path)
    return {
        "OBJECT": parsed["OBJECT"],
        "EMPTY": parsed["EMPTY"],
        "SPACES": parsed["SPACES"],
        "TRAIL": parsed["TRAIL"],
        "QUOTE": parsed["QUOTE"],
        "SLASH": parsed["SLASH"],
        "LONG1C": parsed["LONG1C"],
        "NCOMBINE": int(parsed["NCOMBINE"]),
        "NEGI": int(parsed["NEGI"]),
        "IMAX": int(parsed["IMAX"]),
        "IMIN": int(parsed["IMIN"]),
        "EXPTIME": float(parsed["EXPTIME"]),
        "SCIFLT": float(parsed["SCIFLT"]),
        "DECVAL": float(parsed["DECVAL"]),
        "DONE": bool(parsed["DONE"]),
        "SKIPPED": bool(parsed["SKIPPED"]),
    }


def write_dtype_case(path: Path, arr: np.ndarray) -> None:
    """Writes a raw array with no custom header matching `fits.writeto(path, arr)`."""
    fits.writeto(path, arr, overwrite=True)


def build_writing_manifest() -> dict[str, Any]:
    """Generates `writing.json` byte digests across all 10 dtypes, 1D–4D shapes, and Header edits."""
    out: dict[str, Any] = {}
    with tempfile.TemporaryDirectory() as tmp:
        tmp_dir = Path(tmp)
        for name, arr in make_all_dtype_arrays():
            target = tmp_dir / f"write_{name}.fits"
            write_dtype_case(target, arr)
            with fits.open(target) as hdul:
                out[f"dtype.{name}"] = {
                    "file": file_digest(target),
                    "readback": image_entry(hdul[0].data),
                }

        # 3D non-square write without header.
        arr3d = (np.arange(24, dtype=np.float32).reshape((2, 3, 4)) - 3.0) * np.float32(0.25)
        target_3d = tmp_dir / "write_3d.fits"
        write_dtype_case(target_3d, arr3d)
        with fits.open(target_3d) as hdul:
            out["shape_3d"] = {
                "file": file_digest(target_3d),
                "readback": image_entry(hdul[0].data),
            }

        # Header mutation write matching Baryon's exact Header mutation calls.
        base_path = HERE / "edit_base.fits"
        base_hdr = fits.Header()
        base_hdr["OBJECT"] = ("M31", "target")
        base_hdr["EXPTIME"] = (30.0, "seconds")
        base_hdr["NCOMBINE"] = (3, "frames")
        base_hdr["DONE"] = (True, "completed")
        img = np.arange(12, dtype=np.uint16).reshape((3, 4)) * 1000
        fits.writeto(base_path, img, base_hdr, overwrite=True)

        edited = fits.getheader(base_path)
        edited["exptime"] = 31.5
        edited["NCOMBINE"] = (5, "recombined")
        edited["FILTER"] = ("V", "band")
        edited["EMPTY"] = ""
        edited["QUOTE"] = "O'Brien"
        edited["NEWINT"] = -99
        edited["FLAG"] = False
        edited_path = tmp_dir / "edited.fits"
        fits.writeto(edited_path, img, edited)
        with fits.open(edited_path) as hdul:
            out["edited_header"] = {
                "file": file_digest(edited_path),
                "readback": image_entry(hdul[0].data),
                "EXPTIME": float(hdul[0].header["EXPTIME"]),
                "NCOMBINE": int(hdul[0].header["NCOMBINE"]),
                "FILTER": str(hdul[0].header["FILTER"]),
                "EMPTY": str(hdul[0].header["EMPTY"]),
                "QUOTE": str(hdul[0].header["QUOTE"]),
                "NEWINT": int(hdul[0].header["NEWINT"]),
                "FLAG": bool(hdul[0].header["FLAG"]),
            }
    return out


def main() -> None:
    """Generates all FITS oracle fixtures and JSON reference manifests deterministically."""
    os.environ["TZ"] = "UTC"
    reading = {}
    reading.update(build_dtypes_and_specials())
    reading.update(build_shapes_scaling_and_multi())
    headers = build_headers_fixture()
    writing = build_writing_manifest()

    (HERE / "reading.json").write_text(json.dumps(reading, indent=2, sort_keys=True) + "\n")
    (HERE / "headers.json").write_text(json.dumps(headers, indent=2, sort_keys=True) + "\n")
    (HERE / "writing.json").write_text(json.dumps(writing, indent=2, sort_keys=True) + "\n")
    print(f"Generated FITS oracle fixtures with astropy {astropy.__version__} / numpy {np.__version__}")


if __name__ == "__main__":
    main()
