//! The `fft` module (roadmap 3.10, decision 0040), built and run against `NumPy`'s `numpy.fft` for
//! the same input. Inputs come from `random.Philox`, which draws `NumPy`'s numbers bit for bit,
//! and results are printed to 12 significant digits, since `NumPy`'s pocketfft adds in its own
//! order. Frequencies of no samples, or of samples 0 apart, panic where `NumPy` raises.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// `fft` and `ifft` of a power-of-two length, 8, of lengths 6 and 7 through the mixed-radix
/// transform, and of length 1; `rfft` of 9 real samples and `irfft` back, with `n` given and
/// left out; `fftfreq` and `rfftfreq`. `NumPy` prints the same lines for
///
/// ```python
/// g = numpy.random.Generator(numpy.random.Philox(key=9))
/// for n in [8, 6, 7, 1]:
///     r = g.random(2 * n).reshape(n, 2) - 0.5
///     z = r[:, 0] + 1j * r[:, 1]
/// signal = g.random(9)
/// ```
#[test]
fn transforms_match_numpy() {
    let program = r#"
import fft
from fft import fftfreq, ifft, irfft, rfft, rfftfreq
from random import Philox


def show(x: Array[complex128, 1]):
    for value in x:
        print(f"{value.real:.12g},{value.imag:.12g}", end=" ")
    print()


def main():
    generator = Philox(9)
    for n in [8, 6, 7, 1]:
        z = Array.zeros(n, complex128)
        for j in range(n):
            z[j] = complex(generator.uniform() - 0.5, generator.uniform() - 0.5)
        show(fft.fft(z))
        show(ifft(z))
    signal = Array.zeros(9)
    for j in range(9):
        signal[j] = generator.uniform()
    spectrum = rfft(signal)
    show(spectrum)
    print(irfft(spectrum, 9))
    print(irfft(spectrum))
    print(fftfreq(8, 0.1))
    print(fftfreq(5))
    print(rfftfreq(9, 2.0))
"#;
    prints(
        "fft-transforms",
        program.trim_start(),
        "0.342570425154,1.14097259146 0.262082666731,0.530054305644 -0.520671287464,0.822796141154 -1.43208126667,0.624323153121 0.443121127427,-1.75066414332 -0.0959410416002,0.502066530934 0.10377826866,-0.451374287593 -1.39568005031,0.95240840154 \n\
         0.0428213031443,0.142621573933 -0.174460006289,0.119051050193 0.0129722835825,-0.0564217859491 -0.0119926302,0.0627583163668 0.0553901409284,-0.218833017915 -0.179010158334,0.0780403941402 -0.065083910933,0.102849517644 0.0327603333413,0.0662567882055 \n\
         -0.747091641036,0.117449488134 0.00616474210141,1.06251041168 1.09261472866,0.793438384043 -1.14585249546,1.04196246039 -0.248227053962,-0.314536447786 0.430391195629,-0.0495611023816 \n\
         -0.124515273506,0.019574914689 0.0717318659382,-0.00826018373026 -0.0413711756603,-0.0524227412976 -0.19097541591,0.173660410064 0.182102454776,0.132239730674 0.0010274570169,0.177085068613 \n\
         -0.42232594983,-0.555445218172 -1.41650326711,-0.406691923228 -0.582770192622,-0.14063952433 0.254516786634,0.0618748673033 0.0756640501718,1.06698781767 -1.45778580247,-0.0850753045231 0.69459895821,0.448736887152 \n\
         -0.0603322785471,-0.0793493168817 0.0992284226014,0.0641052695932 -0.208255114639,-0.0121536149319 0.0108091500245,0.152426831096 0.0363595409477,0.00883926675761 -0.0832528846603,-0.0200913606186 -0.202357609588,-0.0580988461755 \n\
         0.197594991555,-0.0157664447383 \n\
         0.197594991555,-0.0157664447383 \n\
         5.32176042283,0 -1.13717124087,-0.469744597906 -0.615254254798,0.734171847259 -0.859514948217,0.210832394764 0.647784509381,-0.288153124032 \n\
         [0.15482762 0.22196749 0.92809402 0.8101902  0.88147125 0.80759701\n\
         \u{20}0.23589236 0.83526224 0.44645823]\n\
         [0.09320801 0.39739051 1.07015093 0.86264276 1.0915511  0.40401755\n\
         \u{20}0.72986243 0.67293715]\n\
         [ 0.    1.25  2.5   3.75 -5.   -3.75 -2.5  -1.25]\n\
         [ 0.   0.2  0.4 -0.4 -0.2]\n\
         [0.         0.05555556 0.11111111 0.16666667 0.22222222]\n",
    )
    .unwrap();
}

/// The two paths for a length that is not a power of two: `fft` and `ifft` of length 12, whose
/// mixed-radix transform has a radix-4 and a radix-3 pass; `fft` of length 10, radix 2 and 5,
/// and of length 9, two radix-3 passes; and `fft` of length 29, a prime above 23, through
/// Bluestein's algorithm. One entry a line. `NumPy` prints the same lines for
///
/// ```python
/// g = numpy.random.Generator(numpy.random.Philox(key=10))
/// for n in [12, 10, 9, 29]:
///     r = g.random(2 * n).reshape(n, 2) - 0.5
///     z = r[:, 0] + 1j * r[:, 1]
/// ```
#[test]
fn mixed_radix_and_bluestein_lengths_match_numpy() {
    let program = r#"
from fft import fft, ifft
from random import Philox


def show(x: Array[complex128, 1]):
    for value in x:
        print(f"{value.real:.12g},{value.imag:.12g}")


def main():
    generator = Philox(10)
    for n in [12, 10, 9, 29]:
        z = Array.zeros(n, complex128)
        for j in range(n):
            z[j] = complex(generator.uniform() - 0.5, generator.uniform() - 0.5)
        show(fft(z))
        if n == 12:
            show(ifft(z))
"#;
    prints(
        "fft-mixed-radix",
        program.trim_start(),
        "-0.277588187349,1.40167256044\n\
         1.65542684251,1.67802841776\n\
         0.0911896703799,1.09476450693\n\
         0.591085162845,-1.99755145586\n\
         -0.00318204293408,-0.684844392996\n\
         0.232631860669,0.713497165984\n\
         -0.423048995155,-1.82310636736\n\
         0.649691834268,-0.215873991993\n\
         -0.285097875846,-1.62163600642\n\
         1.01720081409,-0.703964363578\n\
         -0.0486325712976,-0.734413278951\n\
         0.374318420053,-0.388561281107\n\
         -0.0231323489457,0.116806046704\n\
         0.0311932016711,-0.0323801067589\n\
         -0.0040527142748,-0.0612011065792\n\
         0.0847667345077,-0.0586636969648\n\
         -0.0237581563205,-0.135136333868\n\
         0.054140986189,-0.0179894993328\n\
         -0.0352540829296,-0.151925530613\n\
         0.019385988389,0.0594580971653\n\
         -0.000265170244506,-0.057070366083\n\
         0.0492570969037,-0.166462621322\n\
         0.00759913919833,0.0912303755775\n\
         0.137952236876,0.13983570148\n\
         1.10014502022,-0.137568510727\n\
         0.676382159942,0.738551078865\n\
         -1.82001412094,-0.198085746779\n\
         0.48991012342,0.116072055392\n\
         0.814556341988,-0.641464816939\n\
         0.30944888512,0.212774246758\n\
         0.652021977543,-0.508368695418\n\
         0.720138602325,1.02033576364\n\
         0.314948793488,-1.58298090979\n\
         -0.732895019413,-0.457093929132\n\
         -0.411223701227,0.402136210807\n\
         -0.98346335502,-1.16370725402\n\
         0.647239981258,-0.415794281044\n\
         -1.54839887982,0.884215763648\n\
         -1.24391902236,1.24248934142\n\
         1.24389369991,0.330170007414\n\
         -0.926823119135,-0.502697729418\n\
         0.0103444224416,0.0982122633406\n\
         -0.868533084715,0.430132939488\n\
         -0.0675848783523,-1.93071841588\n\
         1.33513778603,1.22502441797\n\
         -0.897916063189,-3.6223496938\n\
         0.962753268393,0.507352289438\n\
         0.195857846867,-3.46495071846\n\
         0.356327525254,1.42506170181\n\
         1.65186920098,1.91422905036\n\
         -1.12676759991,-0.755295931419\n\
         0.0443184630685,0.357881504824\n\
         -1.27001270544,1.28250316076\n\
         0.225146367419,0.934948975802\n\
         1.07089936262,-1.6887841956\n\
         -1.19067775085,-0.453130798034\n\
         -0.498320373791,-2.4438125892\n\
         -0.232704063329,-0.480200530942\n\
         0.757630919058,0.540499816781\n\
         -0.431832157073,0.944485131269\n\
         -0.767420627546,3.73329850454\n\
         1.05512644341,0.136379666287\n\
         2.21776384178,1.04021477368\n\
         -1.31466270154,1.07022085831\n\
         -1.17963291028,-3.33642954488\n\
         0.512894753452,0.928916892434\n\
         -0.70226527302,2.08986438353\n\
         1.75533470067,-0.325344072373\n\
         0.303739646307,-3.24242339744\n\
         -3.41837985281,-0.899369292145\n\
         -1.03795621644,-1.26614318777\n\
         1.2594345887,-1.82493082047\n",
    )
    .unwrap();
}

/// `fftn` of a 2 × 3 × 4 array and `ifftn` of a 2 × 2 × 3 × 2 array (roadmap 3.10.6), the
/// rank-3 and rank-4 overloads (decision 0067), one entry a line in row-major order. `NumPy`
/// prints the same lines for
///
/// ```python
/// g = numpy.random.Generator(numpy.random.Philox(key=12))
/// r = g.random(48).reshape(24, 2) - 0.5
/// x = (r[:, 0] + 1j * r[:, 1]).reshape(2, 3, 4)
/// r = g.random(48).reshape(24, 2) - 0.5
/// w = (r[:, 0] + 1j * r[:, 1]).reshape(2, 2, 3, 2)
/// numpy.fft.fftn(x), numpy.fft.ifftn(w)
/// ```
#[test]
fn transforms_over_every_axis_match_numpy() {
    let program = r#"
from fft import fftn, ifftn
from random import Philox


def main():
    generator = Philox(12)
    x = Array.zeros((2, 3, 4), complex128)
    for i in range(2):
        for j in range(3):
            for k in range(4):
                x[i, j, k] = complex(generator.uniform() - 0.5, generator.uniform() - 0.5)
    w = Array.zeros((2, 2, 3, 2), complex128)
    for i in range(2):
        for j in range(2):
            for k in range(3):
                for m in range(2):
                    w[i, j, k, m] = complex(generator.uniform() - 0.5, generator.uniform() - 0.5)
    y = fftn(x)
    for i in range(2):
        for j in range(3):
            for k in range(4):
                print(f"{y[i, j, k].real:.12g},{y[i, j, k].imag:.12g}")
    v = ifftn(w)
    for i in range(2):
        for j in range(2):
            for k in range(3):
                for m in range(2):
                    print(f"{v[i, j, k, m].real:.12g},{v[i, j, k, m].imag:.12g}")
"#;
    prints(
        "fft-every-axis",
        program.trim_start(),
        "-0.573870651438,-0.807364328001\n\
         1.68192488812,0.205619312362\n\
         1.77374081254,-0.140732583705\n\
         1.29674544111,-0.866887038589\n\
         -0.821655885301,-0.45442333257\n\
         -0.492159591883,-1.27143019047\n\
         2.08237293288,-1.23097986414\n\
         -1.63000460465,-0.977319575672\n\
         -0.336292576596,-0.498036943318\n\
         -2.6009152906,0.358820003044\n\
         2.19786550116,-0.749752862886\n\
         -0.664431736267,0.00551478389094\n\
         -1.27760244704,0.632933834177\n\
         -0.669753893313,0.790709634749\n\
         -1.86184714417,2.77628023093\n\
         1.69554656444,2.26630500483\n\
         -2.59556385635,0.689841443707\n\
         -0.845175389763,1.60100371403\n\
         0.323518754122,-2.46672622991\n\
         1.83987969003,-0.940522187609\n\
         1.80091566304,-1.43774857596\n\
         -1.54732344017,-1.623156907\n\
         0.728294527705,0.69889427752\n\
         1.66703284906,2.18417404875\n\
         0.0898457602774,-0.0447736725648\n\
         0.0626824253501,-0.0125221734033\n\
         0.0241125514366,-0.0505569143212\n\
         -0.00542753959487,0.0510080518356\n\
         0.107483136104,0.0151689269253\n\
         -0.111677787141,0.048987941865\n\
         -0.0522208555782,0.0267819441686\n\
         0.0576658891504,-0.0610837445118\n\
         0.0267280243172,-0.147875929959\n\
         0.00268617236668,-0.0568459961531\n\
         0.0547409695749,-0.0657021079736\n\
         -0.00362594721301,0.0809237921022\n\
         -0.0240488448321,-0.079648992207\n\
         0.0441978314006,-0.0668127713597\n\
         -0.0139934293974,-0.00986890715597\n\
         -0.0207989612621,-0.0506749460692\n\
         -0.0247324863194,0.0125910500159\n\
         -0.118737464178,-0.0267244661001\n\
         0.0454750343956,-0.0491931225084\n\
         -0.0354574419435,-0.055979753413\n\
         -0.044006199091,0.00148773105354\n\
         -0.095368271164,0.0886876057318\n\
         0.050022647529,0.0098873323221\n\
         0.0155361787432,-0.046105815102\n",
    )
    .unwrap();
}

/// `fft2` and `ifft2` of a 4 × 8 array, all powers of two, of a 3 × 5 array through the mixed-radix
/// transform, and of a 1 × 1 array; `rfft2` of a 3 × 6 real array and `irfft2` back; and
/// `irfft2` of a 2 × 5 array, an odd number of columns, with the shape `s` given, then with
/// `s=(3, 4)`, which pads the rows and cuts the columns. `NumPy` prints the same lines for
///
/// ```python
/// g = numpy.random.Generator(numpy.random.Philox(key=11))
/// for shape in [(4, 8), (3, 5), (1, 1)]:
///     r = g.random(2 * shape[0] * shape[1]).reshape(*shape, 2) - 0.5
///     z = r[..., 0] + 1j * r[..., 1]
/// image = g.random(18).reshape(3, 6)
/// odd = g.random(10).reshape(2, 5)
/// ```
#[test]
fn two_dimensional_transforms_match_numpy() {
    let program = r#"
from fft import fft2, ifft2, irfft2, rfft2
from random import Philox


def show(x: Array[complex128, 2]):
    for i in range(x.shape[0]):
        for j in range(x.shape[1]):
            print(f"{x[i, j].real:.12g},{x[i, j].imag:.12g}", end=" ")
        print()


def main():
    generator = Philox(11)
    for shape in [(4, 8), (3, 5), (1, 1)]:
        rows, columns = shape
        z = Array.zeros((rows, columns), complex128)
        for i in range(rows):
            for j in range(columns):
                z[i, j] = complex(generator.uniform() - 0.5, generator.uniform() - 0.5)
        show(fft2(z))
        show(ifft2(z))
    image = Array.zeros((3, 6))
    for i in range(3):
        for j in range(6):
            image[i, j] = generator.uniform()
    spectrum = rfft2(image)
    show(spectrum)
    print(irfft2(spectrum))
    odd = Array.zeros((2, 5))
    for i in range(2):
        for j in range(5):
            odd[i, j] = generator.uniform()
    print(irfft2(rfft2(odd), (2, 5)))
    print(irfft2(rfft2(odd), s=(3, 4)))
"#;
    prints("fft-two-dimensional", program.trim_start(), "-1.88165196849,0.0318715395787 -1.20969243951,1.02843046161 0.436953288163,-0.840587540199 -0.785998645853,0.848626029537 1.30581033996,-1.15095985177 -0.0244262145824,-0.492588098182 -2.3672858969,2.45199867094 0.412669801643,2.17720873184 \n\
         -1.0109879839,-0.744877573873 -1.52526157184,-2.21586646582 -2.04835254647,-0.745604770495 0.109513626998,-0.357032710629 -1.94000943478,1.1837605562 -0.336287215838,-2.00391567523 0.429188018697,-0.851154760284 -1.04503338338,1.43112582876 \n\
         -2.92006563259,-1.66920523773 2.48066815157,1.22930747343 -1.11650734645,1.20996181267 1.88980007785,1.99329587539 -1.49407626654,-0.503008885065 2.86011064093,0.0639594527976 -0.259107911373,-1.21354129075 1.36375965077,3.96106719213 \n\
         0.884967892782,-0.907605011901 0.0517303215696,-0.857643717656 0.662621407313,2.25766680972 0.939463053386,-1.4079448643 -2.19678328991,-2.39876920252 -3.30063329126,3.39701523251 -0.183954321794,2.10788777785 -0.116579864595,-1.10476215784 \n\
         -0.0588016240153,0.000995985611836 0.0128959313014,0.06803777287 -0.0739776842781,0.0766249584669 -0.000763319205701,-0.0153933780682 0.0408065731238,-0.0359674953679 -0.0245624576829,0.026519563423 0.0136547902551,-0.0262683606312 -0.0378028887346,0.0321384519253 \n\
         0.0276552466494,-0.0283626566219 -0.0036431207686,-0.0345238174326 -0.00574857255606,0.0658714930579 -0.103144790352,0.106156726016 -0.0686494778098,-0.0749615375788 0.0293582204183,-0.0439982770094 0.0207069189785,0.0705520878038 0.00161657254905,-0.0268013661767 \n\
         -0.0912520510185,-0.0521626636791 0.0426174890867,0.123783349754 -0.00809712223041,-0.0379231653359 0.089378457529,0.00199873289992 -0.0466898833293,-0.0157190276583 0.0590562524329,0.0622904961059 -0.0348908545766,0.0378113066459 0.0775208797367,0.0384158585448 \n\
         -0.0315933744969,-0.0232774241835 -0.0326572932308,0.0447226821487 0.0134121255843,-0.0265985862589 -0.0105089754949,-0.062622364851 -0.0606252948368,0.0369925173811 0.00342230084368,-0.0111572722072 -0.0640110170773,-0.023300149078 -0.04766442412,-0.0692458270569 \n\
         -2.08624016254,1.24956689233 2.86562553848,-1.04161377023 -0.588689614274,-2.41472001746 -1.43485907106,0.210325393797 -1.14082054977,-0.5469193552 \n\
         1.19005419605,-0.0476257827219 -0.0100346385252,2.04667353135 -1.11281611859,1.02661127566 -0.0406274322013,-0.349885832365 2.10526267191,-0.0589169362983 \n\
         0.727525549332,0.0472321428892 -0.00456312750084,1.82969939177 -0.854844512212,-1.30176570765 -0.210387884118,-1.8430988106 -0.0943241973835,-0.216812055776 \n\
         -0.139082677503,0.0833044594885 -0.0760547033179,-0.0364612903466 -0.0956572714041,0.0140216929198 -0.0392459742849,-0.160981334497 0.191041702565,-0.0694409180157 \n\
         0.0485017032888,0.00314880952594 -0.00628827982557,-0.0144541370517 -0.0140258589412,-0.12287325404 -0.0569896341475,-0.0867843805101 -0.000304208500056,0.121979959451 \n\
         0.0793369464031,-0.00317505218146 0.140350844794,-0.00392779575322 -0.00270849548009,-0.0233257221576 -0.0741877412396,0.0684407517107 -0.000668975901682,0.13644490209 \n\
         0.366275454937,0.000151174481429 \n\
         0.366275454937,0.000151174481429 \n\
         9.23468365863,0 -0.111416251242,-0.441524972062 -0.993504192425,0.289625284636 -1.32145346454,0 \n\
         -1.17604282653,0.363906009186 -0.948935383081,1.09947524914 -0.521679999369,0.855457468035 0.480237340394,-0.0697470190244 \n\
         -1.17604282653,-0.363906009186 -0.239841731525,-1.37878402538 -0.00805694358767,1.9116215234 0.480237340394,0.0697470190244 \n\
         [[0.04859723 0.19004323 0.88266342 0.37763785 0.15567589 0.63958172]\n\
         \u{20}[0.28583719 0.77020339 0.47211764 0.84221627 0.59196807 0.29779837]\n\
         \u{20}[0.61613046 0.98997388 0.35930895 0.24547275 0.54431625 0.92514109]]\n\
         [[0.55900552 0.33677131 0.87270777 0.86101086 0.66833005]\n\
         \u{20}[0.0369576  0.52285086 0.7634266  0.20574513 0.86014111]]\n\
         [[0.41890294 0.39988398 0.77424221 0.6055212 ]\n\
         \u{20}[0.21780959 0.49123037 0.55758835 0.47756992]\n\
         \u{20}[0.23344284 0.50510334 0.39108451 0.61456754]]\n").unwrap();
}

/// The worked example of the `fft` section in the reference's Linear algebra and FFT chapter,
/// read from the chapter itself, prints what the chapter says it prints.
#[test]
fn the_reference_example_of_rfft_runs() {
    let chapter = include_str!("../../../../docs/reference/linear-algebra.md");
    let section = &chapter[chapter.find("## `fft`").unwrap()..];
    let program = section
        .split("```python\n")
        .nth(2)
        .and_then(|block| block.split("```").next())
        .unwrap();
    let printed = section
        .split("```text\n")
        .nth(1)
        .and_then(|block| block.split("```").next())
        .unwrap();
    prints("fft-reference-rfft", program, printed).unwrap();
}

/// The worked example of `rfft2` in the reference's Linear algebra and FFT chapter, read from the
/// chapter itself, prints what the chapter says it prints.
#[test]
fn the_reference_example_of_rfft2_runs() {
    let chapter = include_str!("../../../../docs/reference/linear-algebra.md");
    let section = &chapter[chapter.find("## `fft.fft2`").unwrap()..];
    let program = section
        .split("```python\n")
        .nth(2)
        .and_then(|block| block.split("```").next())
        .unwrap();
    let printed = section
        .split("```text\n")
        .nth(1)
        .and_then(|block| block.split("```").next())
        .unwrap();
    prints("fft-reference-rfft2", program, printed).unwrap();
}

/// `rfft` of 97 and of 4099 points, both through Bluestein's algorithm, with one sample at
/// 1e308 (issue #852): the chirp convolution's products overflowed and every
/// entry was NaN. Entries 0, 1, 2 and n/2, which `NumPy` prints the same for
///
/// ```python
/// for n in (97, 4099):
///     x = np.zeros(n); x[5] = 1e308; x[7] = -2.5
///     r = np.fft.rfft(x)
///     for k in (0, 1, 2, n // 2): print(f"{r[k].real:.12g},{r[k].imag:.12g}")
/// ```
#[test]
fn a_bluestein_transform_of_huge_values_stays_finite() {
    let program = r#"
from fft import rfft


def main():
    for n in [97, 4099]:
        x = Array.zeros(n)
        x[5] = 1e308
        x[7] = -2.5
        r = rfft(x)
        for k in [0, 1, 2, n // 2]:
            print(f"{r[k].real:.12g},{r[k].imag:.12g}")
"#;
    prints(
        "fft-bluestein-huge",
        program.trim_start(),
        "1e+308,0\n9.48009179956e+307,-3.18242980627e+307\n\
         7.97442810563e+307,-6.03394534183e+307\n-9.86916708734e+307,-1.6123092142e+307\n\
         1e+308,0\n9.9997062947e+307,-7.66421541054e+305\n\
         9.99882519604e+307,-1.53279806169e+306\n-9.9999265734e+307,-3.83213584334e+305\n",
    )
    .unwrap();
}

/// `fftfreq` and `rfftfreq` of a length below 1 or a spacing of 0 panic (roadmap 1.9.1082,
/// Neon's issue #1485), where `NumPy` raises: they gave `[nan]`, `[nan inf inf]`, or a panic
/// on an array of length -1.
#[test]
fn frequencies_of_no_samples_or_no_spacing_panic() {
    let calls = [
        (
            "fftfreq(0)",
            "n >= 1, \"fftfreq needs a length of at least 1\"",
            96,
        ),
        (
            "rfftfreq(0)",
            "n >= 1, \"rfftfreq needs a length of at least 1\"",
            113,
        ),
        (
            "rfftfreq(-3)",
            "n >= 1, \"rfftfreq needs a length of at least 1\"",
            113,
        ),
        (
            "rfftfreq(4, 0.0)",
            "d != 0.0, \"rfftfreq needs a sample spacing that is not 0\"",
            114,
        ),
    ];
    for (index, (call, assertion, line)) in calls.into_iter().enumerate() {
        let program =
            format!("from fft import fftfreq, rfftfreq\n\n\ndef main():\n    print({call})\n");
        let directory = package(
            &format!("fft-frequencies-panic-{index}"),
            &[("main.byn", &program)],
        )
        .unwrap();
        let (output, executable) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let run = Command::new(&executable).output().unwrap();
        assert_eq!(run.status.code(), Some(101), "{call}");
        assert_eq!(
            panic_report(&run),
            format!("panic: assertion failed: {assertion}\n  --> <std>/fft.byn:{line}:5\n"),
            "{call}"
        );
    }
}
