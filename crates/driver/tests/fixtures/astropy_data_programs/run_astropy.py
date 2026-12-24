"""Runs the AstroPy programs of `docs/reference/astropy-data-programs.md` with AstroPy 8.0.3 and
says whether each prints what the page shows: `python run_astropy.py`. The files they read are the
ones beside this script, copied to a directory of their own.
"""

import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
PAGE = HERE.parents[4] / "docs/reference/astropy-data-programs.md"


def main() -> None:
    """Runs each program and compares."""
    blocks = re.compile(
        r"\n## ([^\n]+)\n.*?With AstroPy:\n\n```python\n(.*?)```\n"
        r".*?Both print:\n\n```text\n(.*?)```\n",
        re.DOTALL,
    )
    for title, program, wanted in blocks.findall(PAGE.read_text()):
        with tempfile.TemporaryDirectory() as place:
            shutil.copytree(HERE / "raw", f"{place}/raw")
            for name in ("spec.fits", "lc.fits"):
                shutil.copy(HERE / name, place)
            ran = subprocess.run(
                [sys.executable, "-c", program], cwd=place, capture_output=True, text=True
            )
        print(title, "agrees" if ran.stdout == wanted else f"differs:\n{ran.stdout}{ran.stderr}")


main()
