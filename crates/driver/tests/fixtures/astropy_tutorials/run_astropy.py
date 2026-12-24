"""Runs the AstroPy programs of `docs/reference/astropy-tutorials.md` with AstroPy 8.0.3 and
says whether each prints what the page shows: `python run_astropy.py`. They make the files they read.
"""

import re
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
PAGE = HERE.parents[4] / "docs/reference/astropy-tutorials.md"


def main() -> None:
    """Runs each program and compares."""
    blocks = re.compile(
        r"\n## ([^\n]+)\n(?:(?!\n## ).)*?With AstroPy:\n\n```python\n(.*?)```\n"
        r".*?Both print:\n\n```text\n(.*?)```\n",
        re.DOTALL,
    )
    for title, program, wanted in blocks.findall(PAGE.read_text()):
        with tempfile.TemporaryDirectory() as place:
            ran = subprocess.run(
                [sys.executable, "-c", program], cwd=place, capture_output=True, text=True
            )
        print(title, "agrees" if ran.stdout == wanted else f"differs:\n{ran.stdout}{ran.stderr}")


main()
