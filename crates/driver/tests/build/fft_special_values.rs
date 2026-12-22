//! The `fft` module on input that holds NaN or infinity, checked against what `NumPy` 2.5.5
//! prints for the same input.

use super::examples::prints;

/// `irfft` ignores the imaginary part of the first entry, and of the last for an even length,
/// when it is NaN or infinite too (roadmap 1.9.1325, issue #1882): a NaN in the last one made
/// every sample NaN. The last
/// entry of an odd length has a true imaginary part, which counts.
#[test]
fn irfft_ignores_the_parts_a_real_signal_does_not_have() {
    prints(
        "irfft-ignored-parts",
        "\
from fft import irfft
from math import inf, nan


def main():
    print(irfft(Array([complex(1.0, nan), complex(2.0, 0.0)])))
    print(irfft(Array([complex(1.0, 0.0), complex(2.0, nan)])))
    print(irfft(Array([complex(1.0, inf), complex(2.0, 4.0), complex(3.0, nan)])))
    print(irfft(Array([complex(3.0, nan)]), 1))
",
        "[ 1.5 -0.5]\n[ 1.5 -0.5]\n[ 2.  -2.5  0.   1.5]\n[3.]\n",
    )
    .unwrap();
}
