//! A float sum along one axis in `NumPy`'s order for the array's layout in memory (issue #853):
//! pairwise along a transposed array's first axis, which is contiguous, and along the one column
//! of an `n × 1` array; one element at a time along a transposed array's last axis.

use super::run;

/// Sums along both axes of a transposed array, directly, through a function's parameter and
/// in `mean`, and along the first axis of a `200 × 1` array, printed in full so a different
/// order of the additions would show. `NumPy` 2.5 prints the same lines for
///
/// ```python
/// g = numpy.random.Generator(numpy.random.Philox(key=21))
/// m = g.random(600).reshape(3, 200)
/// q = g.random(600).reshape(20, 30)
/// c = numpy.zeros((200, 1)); c[:, 0] = m[0]
/// for x in [m.T.sum(axis=0), m.T.sum(axis=0), m.T.mean(axis=0), c.sum(axis=0),
///           q.T.sum(axis=1)]:
///     for v in x: print(repr(float(v)))
/// ```
#[test]
fn sums_follow_the_layout_in_memory() {
    let program = "\
from random import Philox


def total(a: Array[f64, 2]) -> Array[f64, 1]:
    return a.sum(axis=0)


def show(x: Array[f64, 1]):
    for v in x:
        print(v)


def main():
    generator = Philox(21)
    m = Array.zeros((3, 200))
    for i in range(3):
        for j in range(200):
            m[i, j] = generator.uniform()
    q = Array.zeros((20, 30))
    for i in range(20):
        for j in range(30):
            q[i, j] = generator.uniform()
    c = Array.zeros((200, 1))
    for i in range(200):
        c[i, 0] = m[0, i]
    show(m.T.sum(axis=0))
    show(total(m.T))
    show(m.T.mean(axis=0))
    show(c.sum(axis=0))
    show(q.T.sum(axis=1))
";
    let (code, printed, report) = run("axes-layout", program).unwrap();
    assert_eq!(code, Some(0), "{report}");
    assert_eq!(
        printed,
        "102.5912057583285\n99.82801944153364\n99.47486908254895\n102.5912057583285\n\
         99.82801944153364\n99.47486908254895\n0.5129560287916425\n0.4991400972076682\n\
         0.4973743454127447\n102.5912057583285\n10.95231057789546\n12.234188082525831\n\
         8.977546232905333\n13.10779461797674\n9.337061789602302\n12.273521030197301\n\
         12.888415707459432\n7.101478827183582\n10.524003918413644\n13.283781483869689\n\
         10.23063805149995\n10.34359217814381\n8.013350465480142\n10.844579383195112\n\
         9.301361743762994\n11.396140775246236\n11.160809333007624\n11.588581862652328\n\
         10.034485782132524\n10.776293483951724\n9.005294348160845\n9.153051666438783\n\
         9.332648725496444\n11.769655578381665\n12.566555580804671\n9.553300210239776\n\
         11.650067102806062\n10.46259640738018\n9.854753104224368\n7.957962889700944\n",
    );
}
