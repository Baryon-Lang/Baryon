"""Runs the AstroPy programs of `docs/guide/astronomy-examples.md` and says whether each prints what
the page shows: `python run_astropy.py BARYON`, where BARYON is the `baryon` that makes their files.
The versions the page names were used: AstroPy 8.0.3, Photutils 3.2.0, NumPy 2.5.5.
"""

import re
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
PAGE = HERE.parents[4] / "docs/guide/astronomy-examples.md"


def main() -> None:
    """Makes the files, then runs each program beside them and compares."""
    text = PAGE.read_text()
    maker = re.search(r"File `make_files/main.byn`:\n\n```python\n(.*?)```\n", text, re.DOTALL)
    blocks = re.findall(
        r"\n## (\d+\. [^\n]+)\n(?:(?!\n## ).)*?With AstroPy:\n\n```python\n(.*?)```\n"
        r".*?```text\n\$ baryon run [^\n]+\n(.*?)```\n",
        text,
        re.DOTALL,
    )
    with tempfile.TemporaryDirectory() as place:
        source = Path(place) / "make_files"
        source.mkdir()
        (source / "main.byn").write_text(maker[1])
        subprocess.run([Path(sys.argv[1]).resolve(), "run", "make_files"], cwd=place, check=True)
        for title, program, wanted in blocks:
            ran = subprocess.run(
                [sys.executable, "-c", program], cwd=place, capture_output=True, text=True
            )
            print(title, "agrees" if ran.stdout == wanted else f"differs:\n{ran.stdout}{ran.stderr}")


main()
