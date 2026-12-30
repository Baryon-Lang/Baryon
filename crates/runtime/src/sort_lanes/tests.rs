//! The sort over registers against the standard library's, with each kind of register this
//! processor has.

#[cfg(target_arch = "x86_64")]
use super::{avx2, avx512};

/// A sort that takes the number of splits after which it gives up on them, and a split.
type Steps = (
    &'static str,
    fn(&mut [f64], u32),
    fn(&mut [f64], f64) -> usize,
);

/// The functions of each module whose instructions this processor has.
#[allow(
    unsafe_code,
    reason = "calls code for processor features it checked for"
)]
#[cfg_attr(
    not(target_arch = "x86_64"),
    expect(unused_mut, reason = "other processors add nothing")
)]
fn steps() -> Vec<Steps> {
    let mut steps: Vec<Steps> = Vec::new();
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx2") {
            steps.push((
                "AVX2",
                // SAFETY: the processor has AVX2, all the functions need.
                |values, splits| unsafe { avx2::sort(values, splits) },
                // SAFETY: as above.
                |values, bound| unsafe { avx2::split_any(values, bound) },
            ));
        }
        if std::arch::is_x86_feature_detected!("avx512f") {
            steps.push((
                "AVX-512",
                // SAFETY: the processor has AVX-512's foundation, all the functions need.
                |values, splits| unsafe { avx512::sort(values, splits) },
                // SAFETY: as above.
                |values, bound| unsafe { avx512::split_any(values, bound) },
            ));
        }
    }
    steps
}

/// `count` whole numbers in no order, `different` ones at most and half of them negative.
fn numbers(count: usize, different: u32) -> Vec<f64> {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    std::iter::repeat_with(|| {
        state = state.wrapping_mul(0xD134_2543_DE82_EF95).wrapping_add(1);
        let number = u32::try_from(state >> 32).unwrap_or(0) % different;
        f64::from(number) - f64::from(different / 2)
    })
    .take(count)
    .collect()
}

/// `values` as the standard library sorts them.
fn compared(values: &[f64]) -> Vec<f64> {
    let mut values = values.to_vec();
    values.sort_by(f64::total_cmp);
    values
}

#[test]
fn every_count_sorts_as_by_comparisons() {
    for (name, sort, _) in steps() {
        // The lengths up to four blocks of the wider registers, and some that take long samples.
        for count in (0..520).chain([1023, 5000, 8192, 8193, 70_001]) {
            for different in [1, 2, 7, 1000, u32::MAX] {
                let values = numbers(count, different);
                let mut sorted = values.clone();
                sort(&mut sorted, 40);
                assert_eq!(sorted, compared(&values), "{name}, {count} of {different}");
            }
        }
    }
}

#[test]
fn numbers_in_some_order_sort_too() {
    let steps_up: Vec<f64> = (0..3000).map(f64::from).collect();
    let falling: Vec<f64> = steps_up.iter().rev().copied().collect();
    let saw: Vec<f64> = (0..3000).map(|at| f64::from(at % 50)).collect();
    let mut far = numbers(3000, 100);
    far.extend([f64::INFINITY, f64::NEG_INFINITY, f64::MAX, 5e-324, -5e-324]);
    for (name, sort, _) in steps() {
        for values in [&steps_up, &falling, &saw, &far] {
            let mut sorted = values.clone();
            sort(&mut sorted, 30);
            assert_eq!(sorted, compared(values), "{name}");
        }
    }
}

#[test]
fn another_sort_finishes_after_too_many_splits() {
    let values = numbers(5000, u32::MAX);
    for (name, sort, _) in steps() {
        for splits in 0..4 {
            let mut sorted = values.clone();
            sort(&mut sorted, splits);
            assert_eq!(sorted, compared(&values), "{name}, {splits} splits");
        }
    }
}

#[test]
fn a_split_puts_the_numbers_below_first() {
    for (name, _, split) in steps() {
        for count in (0..300).chain([1000, 4097]) {
            let values = numbers(count, 100);
            for bound in [-51.0, -50.0, 0.0, 0.5, 49.0, 50.0] {
                let mut parts = values.clone();
                let below = split(&mut parts, bound);
                assert!(parts[..below].iter().all(|&value| value < bound), "{name}");
                assert!(parts[below..].iter().all(|&value| value >= bound), "{name}");
                assert_eq!(compared(&parts), compared(&values), "{name}, {count}");
            }
        }
    }
}
