"""Makes peaks_and_catalogs.txt with Photutils 3.2.0 and NumPy 2.5.5:

    python3 -I crates/driver/tests/fixtures/photutils/peaks_and_catalogs.py > peaks_and_catalogs.txt
"""

import warnings
from pathlib import Path

warnings.simplefilter("ignore")
PROGRAM = Path(__file__).with_name("peaks_and_catalogs.byn").read_text(encoding="utf-8")
PYTHON = PROGRAM.replace(" -> Raises[None, ValueError | RuntimeError]", "")
PYTHON = PYTHON.replace("Array[f64, 2]", "np.ndarray").replace("Array.", "np.")
exec("import numpy as np\n" + PYTHON + "\nmain()\n")
