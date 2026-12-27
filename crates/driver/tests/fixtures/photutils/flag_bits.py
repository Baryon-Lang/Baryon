"""Makes flag_bits.txt with Photutils 3.2.0 and NumPy 2.5.5:

    python3 -I crates/driver/tests/fixtures/photutils/flag_bits.py > flag_bits.txt
"""

from pathlib import Path

PROGRAM = Path(__file__).with_name("flag_bits.byn").read_text(encoding="utf-8")
PYTHON = PROGRAM.replace(" -> Raises[None, ValueError]", "").replace("Array(", "np.array(")
PYTHON = PYTHON.replace("Array.", "np.")
exec("import numpy as np\n" + PYTHON + "\nmain()\n")
