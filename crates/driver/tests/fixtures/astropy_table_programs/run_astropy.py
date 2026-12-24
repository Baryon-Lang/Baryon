"""Run the AstroPy programs of docs/reference/astropy-table-programs.md and compare what they print
with the page.

Run with AstroPy 8.0.3 in this directory: `python3 run_astropy.py`. Files go to a new directory.
"""

import os
import pathlib
import shutil
import subprocess
import sys
import tempfile

here = pathlib.Path(__file__).resolve().parent
page = (here.parents[4] / "docs/reference/astropy-table-programs.md").read_text()
wrong = 0
with tempfile.TemporaryDirectory() as directory:
    for name in ["vizier.vot", "gaia.fits", "log.csv"]:
        shutil.copy(here / name, directory)
    for section in page.split("\nWith AstroPy:\n\n```python\n")[1:]:
        program = section.split("```\n")[0]
        printed = section.split("Both print:\n\n```text\n")[1].split("```\n")[0]
        ran = subprocess.run(
            [sys.executable, "-W", "ignore", "-c", program], cwd=directory,
            capture_output=True, text=True, env=os.environ,
        )
        if ran.stdout != printed or ran.returncode != 0:
            wrong += 1
            print(ran.stdout, ran.stderr[-2000:])
print("programs that print something else:", wrong)
