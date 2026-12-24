//! `Figure.tight_layout` (roadmap 3.15.12), built and run: the edges and gaps it chooses against
//! matplotlib 3.11.2's for the same figures, and its warning when the labels leave no room.

use super::examples::prints;
use super::library_warnings::prints_and_warns;

/// A 2 by 2 grid with a title over it and labels on every axes, one small plot with less padding,
/// and an image with a colorbar beside a logarithmic plot: every edge within 0.4% of the figure of
/// matplotlib's, a pixel or two, since matplotlib measures the ink of a tick label and `byplot` its
/// line box; and every gap within 2% of a cell. A figure without the call keeps the default edges.
#[test]
fn tight_layout_puts_the_axes_where_matplotlib_does() {
    let program = "\
import byplot as plt


def show(fig: plt.Figure, known: tuple[f64, f64, f64, f64, f64, f64]):
    p = fig.subplotpars
    edges = max(abs(p.left - known[0]), abs(p.right - known[1]))
    edges = max(edges, abs(p.bottom - known[2]), abs(p.top - known[3]))
    gaps = max(abs(p.wspace - known[4]), abs(p.hspace - known[5]))
    print(edges < 0.004, gaps < 0.02)


def main() -> Raises[None, ValueError]:
    t = Array.linspace(0.0, 5.0, 50)
    fig = plt.subplots(2, 2, figsize=(5.0, 4.0))
    fig.suptitle(\"Constant acceleration\")
    for k in range(4):
        fig.axes[k].plot(t, 1000.0 * t * t)
        fig.axes[k].set_xlabel(\"time (s)\")
        fig.axes[k].set_ylabel(\"position (m)\")
        fig.axes[k].set_title(f\"run {k}\")
    show(fig, (0.125, 0.9, 0.11, 0.88, 0.2, 0.2))
    fig.tight_layout()
    show(fig, (0.1792, 0.97, 0.1463, 0.83, 0.5862, 0.8196))
    one = plt.subplots(figsize=(3.0, 2.0))
    one.axes[0].plot(t, t)
    one.axes[0].set_xlabel(\"time (s)\")
    one.tight_layout(pad=0.5)
    show(one, (0.0856, 0.9769, 0.2522, 0.9653, 0.2, 0.2))
    image = Array.zeros((10, 20))
    image[3, 4] = 1.0
    pair = plt.subplots(1, 2, figsize=(6.0, 3.0))
    pair.axes[0].imshow(image)
    pair.axes[0].colorbar(label=\"counts\")
    pair.axes[1].semilogy(t, 10.0 ** t)
    pair.axes[1].set_ylabel(\"flux\")
    pair.tight_layout(w_pad=3.0)
    show(pair, (0.0562, 0.975, 0.1287, 0.9324, 0.6005, 0.2))
";
    prints(
        "plotting-tight",
        program,
        "True True\nTrue True\nTrue True\nTrue True\n",
    )
    .unwrap();
}

/// Nine axes in one square inch have no room for their tick labels: the grid stays where it was,
/// and the warning is matplotlib's.
#[test]
fn a_figure_too_small_keeps_its_layout_and_warns() {
    let program = "\
import byplot as plt


def main():
    fig = plt.subplots(3, 3, figsize=(1.0, 1.0))
    fig.tight_layout()
    print(fig.subplotpars.left, fig.subplotpars.wspace)
";
    prints_and_warns(
        "plotting-tight-small",
        program,
        "0.125 0.2\n",
        "UserWarning: Tight layout not applied. tight_layout cannot make Axes width small enough \
         to accommodate all Axes decorations\n",
    )
    .unwrap();
}
