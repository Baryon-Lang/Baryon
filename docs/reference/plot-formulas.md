# Formulas in labels

A formula between dollar signs in a plot's label, as matplotlib's `mathtext` draws it: the same
TeX, in titles, axis labels, legends, tick names, colorbars, `ax.text` and `ax.annotate`. This page
continues [Plotting](plotting.md), which covers the `byplot` module that draws the plots
([decision 0046](../decisions/0046-plotting.md)).

```python
import byplot as plt
from math import exp


def main() -> Raises[None, OSError | ValueError]:
    wave = Array.linspace(0.3, 3.0, 200)
    flux = 5.0e4 / wave ** 5 / (exp(2.48 / wave) - 1.0)
    ax = plt.axes()
    ax.plot(wave, flux, label=r"$T_{\rm eff} = 5800\,$K")
    ax.set_xlabel(r"$\lambda$ [$\mu$m]")
    ax.set_ylabel(r"$F_\lambda$ [erg s$^{-1}$ cm$^{-2}$ $\mathrm{\AA}^{-1}$]")
    ax.set_title(r"$B_\lambda \propto \lambda^{-5}\,(e^{hc/\lambda kT} - 1)^{-1}$")
    ax.legend()
    ax.savefig("planck.svg")
```

Write such a label as a raw string, `r"..."`, so that `\n` in `\nu` and `\t` in `\theta` stay as
they are. Outside the dollar signs the label is plain text. A label with a single `$`, or with `\$`
for a dollar sign, holds no formula: `r"\$5 to \$6"`. As in matplotlib, `"$5 to $6"` does hold one.

## What a formula may hold

Letters are slanted, digits and signs upright, and spaces do not count.

| Write | For |
| --- | --- |
| `x^2`, `x_i`, `x_i^2`, `10^{-17}` | A superscript, a subscript, both, and one of several characters |
| `\frac{a}{b}`, `\dfrac{a}{b}` | A fraction, in smaller letters or in full size |
| `\binom{n}{k}` | A binomial coefficient |
| `\sqrt{x}`, `\sqrt[3]{x}` | A root |
| `\mathrm{km}`, `{\rm eff}`, `\text{for all }` | Upright letters; `\text` keeps its spaces |
| `\mathit`, `\mathnormal`, `\mathregular`, `\mathdefault`, `\mathsf` | matplotlib's other styles, all drawn slanted or upright in DejaVu Sans |
| `\alpha` to `\omega`, `\Gamma` to `\Omega`, `\varphi`, `\varepsilon`, `\vartheta`, `\varrho`, `\varsigma`, `\varpi` | Greek letters |
| `\times`, `\cdot`, `\pm`, `\mp`, `\div`, `\ast`, `\star`, `\circ`, `\bullet`, `\cap`, `\cup`, `\wedge`, `\vee`, `\dagger` | Operators |
| `\odot`, `\oplus`, `\otimes`, `\ominus` | `M_\odot` and `M_\oplus`, the masses of the Sun and the Earth |
| `\leq`, `\geq`, `\neq`, `\ll`, `\gg`, `\approx`, `\sim`, `\simeq`, `\cong`, `\equiv`, `\propto`, `\lesssim`, `\gtrsim`, `\in`, `\notin`, `\subset`, `\supset`, `\subseteq`, `\supseteq`, `\perp`, `\parallel` | Relations |
| `\to`, `\rightarrow`, `\leftarrow`, `\uparrow`, `\downarrow`, `\leftrightarrow`, `\Rightarrow`, `\Leftarrow`, `\Leftrightarrow`, `\mapsto` | Arrows |
| `\sum`, `\prod`, `\int`, `\oint` | Large signs: a sum's and a product's limits stand below and above |
| `\sin`, `\log`, `\exp`, `\max`, ..., `\operatorname{sinc}` | Functions, upright; `\lim`, `\max`, `\min` and `\sup` have what follows `_` below them |
| `\hat{x}`, `\bar{x}`, `\tilde{x}`, `\dot{x}`, `\ddot{x}`, `\vec{x}`, `\acute{x}`, `\grave{x}`, `\breve{x}`; `\^`, `\~`, `\.`, `\"`, `\'` and `` \` `` for short | Accents |
| `\left( ... \right)`, also with `[ ]`, `\{ \}`, `\|`, `\langle \rangle`, `\lfloor \rfloor`, `\lceil \rceil`, `/` and `.` for none | Brackets as tall as what they hold |
| `\AA`, `\degree`, `\hbar`, `\ell`, `\partial`, `\nabla`, `\infty`, `\prime`, `x'`, `\forall`, `\exists`, `\emptyset`, `\dots`, `\cdots` | Units and symbols |
| `\,`, `\:`, `\;`, `\ `, `\quad`, `\qquad`, `\!` | Spaces, from thin to two letters wide, and a thin one taken away |

Any character may also stand for itself: `$α ≤ 2$` is `$\alpha \leq 2$`.

## Errors

`savefig` raises `ValueError` for a formula it cannot read, as matplotlib does, and writes no file.
The message names the label and what is wrong:

```text
cannot draw the label `$\alhpa$`: `\alhpa` is not a command Baryon draws
```

## Differences from matplotlib

- Bold and other alphabets, `\mathbf`, `\mathcal`, `\mathbb`, `\mathfrak`, `\mathscr` and
  `\mathtt`, are not drawn: each raises. So do the other commands that are not in the table, such as
  `\genfrac`, `\overline`, `\substack` and `\overset`.
- Brackets and roots are DejaVu Sans's own, stretched to the height they need, where matplotlib
  takes taller ones from the STIX fonts. A tall root or bracket is up to a fifth of the font size
  wider or narrower.
- matplotlib rounds where it centres a fraction's halves, kerns a pair and gives a line its height,
  to a point or a pixel. Baryon does not, so a letter may stand up to half a point from matplotlib's
  at any size.
- An SVG file holds a formula as text that can be searched and selected, with matplotlib's
  `svg.fonttype` set to `"none"`; by default matplotlib writes outlines there. Large signs and
  stretched brackets are outlines in both. A PDF file holds text too.
- `$ $`, `\sqrt{}` and the like, with nothing in them, draw nothing, where matplotlib raises.

A letter of a formula costs what a letter of a label does. The first formula drawn also reads the
slanted letters, about a millisecond.
