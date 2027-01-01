//! Every kernel this processor has gives the bits of three loops, for every remainder a tile or a
//! block can leave, on contiguous, transposed and strided operands, and on NaN and infinity.

use super::*;

/// The three loops: each entry adds its products from the first.
fn textbook<T: Element + std::ops::Mul<Output = T> + std::ops::AddAssign>(
    left: impl Fn(usize, usize) -> T,
    right: impl Fn(usize, usize) -> T,
    [rows, inner, columns]: [usize; 3],
) -> Vec<T> {
    let mut result = vec![T::default(); rows * columns];
    for row in 0..rows {
        for column in 0..columns {
            for step in 0..inner {
                result[row * columns + column] += left(row, step) * right(step, column);
            }
        }
    }
    result
}

/// `count` numbers of many sizes and both signs, the same for the same `seed`.
fn numbers(count: usize, seed: u32) -> Vec<f64> {
    let mut state = seed;
    (0..count)
        .map(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (f64::from(state) - 2e9) * f64::from(state >> 7 & 0xff).exp2().sqrt().sqrt()
        })
        .collect()
}

/// `left @ right` with the widest registers of at most `most` bytes, in rows of `columns + 3`.
#[allow(unsafe_code, reason = "calls the product as compiled code does")]
fn multiply<T: Element + From<f32>>(
    most: usize,
    left: Matrix<T>,
    right: Matrix<T>,
    shape: [usize; 3],
) -> Vec<T> {
    let [rows, _, columns] = shape;
    let stride = columns + 3;
    let mut result = vec![T::from(-7.0); rows * stride];
    let to = result.as_mut_ptr();
    // SAFETY: the tests' operands hold their shape's elements and the result its rows.
    unsafe { product_with(T::kernel(most), left, right, to, stride, shape) };
    result
        .chunks_exact(stride)
        .flat_map(|row| row[..columns].iter().copied())
        .collect()
}

/// Every shape around the tiles, and some past a block and a pass, large enough to be shared.
#[test]
fn every_kernel_gives_the_bits_of_three_loops() {
    let mut shapes = vec![
        [97, 257, 49],
        [131, 300, 121],
        [200, 513, 40],
        [25, 100, 900],
    ];
    for rows in [1, 2, 5, 6, 7, 8, 9, 13] {
        for columns in [1, 2, 3, 4, 7, 8, 9, 15, 16, 17, 23, 24, 25, 47, 49] {
            shapes.push([rows, 1 + (rows * columns) % 11, columns]);
        }
    }
    for shape in shapes {
        let [rows, inner, columns] = shape;
        let (left, right) = (numbers(rows * inner, 1), numbers(inner * columns, 2));
        let bits = |values: Vec<f64>| values.into_iter().map(f64::to_bits).collect::<Vec<_>>();
        let expected = bits(textbook(
            |row, step| left[row * inner + step],
            |step, column| right[step * columns + column],
            shape,
        ));
        for most in [16, 32, 64] {
            let product = multiply(
                most,
                Matrix {
                    data: left.as_ptr(),
                    row_stride: inner.cast_signed(),
                    column_stride: 1,
                },
                Matrix {
                    data: right.as_ptr(),
                    row_stride: columns.cast_signed(),
                    column_stride: 1,
                },
                shape,
            );
            assert_eq!(bits(product), expected, "{shape:?} in {most} bytes");
        }
    }
}

/// A matrix times its own transpose, of which one half is computed: on either side, for remainders
/// of every tile, more than one pass deep, more than one block of rows, and shared among the cores.
#[test]
fn a_matrix_times_its_transpose_gives_the_bits_of_three_loops() {
    for [rows, columns] in [[5, 7], [40, 31], [33, 32], [300, 97], [530, 130], [97, 300]] {
        let values = numbers(rows * columns, 7);
        let matrix = Matrix {
            data: values.as_ptr(),
            row_stride: columns.cast_signed(),
            column_stride: 1,
        };
        let bits = |values: Vec<f64>| values.into_iter().map(f64::to_bits).collect::<Vec<_>>();
        let at = |row: usize, column: usize| values[row * columns + column];
        let down = [columns, rows, columns];
        let across = [rows, columns, rows];
        let of_columns = bits(textbook(|i, step| at(step, i), at, down));
        let of_rows = bits(textbook(at, |step, j| at(j, step), across));
        for most in [16, 32, 64] {
            let product = multiply(most, matrix.transposed(), matrix, down);
            assert_eq!(bits(product), of_columns, "{down:?} in {most} bytes");
            let product = multiply(most, matrix, matrix.transposed(), across);
            assert_eq!(bits(product), of_rows, "{across:?} in {most} bytes");
        }
    }
}

/// A result of few columns, for which the kernel reads `left` where it lies: rows with room between
/// them, enough of them to be shared, and more than one pass deep. The last row of `left` ends
/// with its list, so a memory checker sees a read past it.
#[test]
fn a_narrow_result_reads_left_where_it_lies() {
    let gap = 3;
    for [rows, inner, columns] in [[1003, 517, 5], [997, 300, 8], [7, 3, 1], [101, 1, 24]] {
        let shape = [rows, inner, columns];
        let left = numbers(rows * (inner + gap) - gap, 4);
        let right = numbers(inner * columns, 5);
        let expected = textbook(
            |row, step| left[row * (inner + gap) + step],
            |step, column| right[step * columns + column],
            shape,
        );
        for most in [16, 32, 64] {
            let product = multiply(
                most,
                Matrix {
                    data: left.as_ptr(),
                    row_stride: (inner + gap).cast_signed(),
                    column_stride: 1,
                },
                Matrix {
                    data: right.as_ptr(),
                    row_stride: columns.cast_signed(),
                    column_stride: 1,
                },
                shape,
            );
            assert_eq!(product, expected, "{shape:?} in {most} bytes");
        }
    }
}

/// `f32` operands read backwards, with a step, and as a transpose.
#[test]
fn strided_operands_of_single_precision_multiply_as_they_read() {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "rounds to `f32` on purpose"
    )]
    let values: Vec<f32> = numbers(9000, 3)
        .into_iter()
        .map(|x| (x / 1e30) as f32)
        .collect();
    let shape = [30, 41, 50];
    // Rows run backwards and columns take every other element.
    let left = |row: usize, step: usize| values[(29 - row) * 90 + step * 2];
    // A transpose: columns are contiguous.
    let right = |step: usize, column: usize| values[column * 41 + step];
    let expected = textbook(left, right, shape);
    for most in [16, 32, 64] {
        let product = multiply(
            most,
            Matrix {
                data: values[29 * 90..].as_ptr(),
                row_stride: -90,
                column_stride: 2,
            },
            Matrix {
                data: values.as_ptr(),
                row_stride: 1,
                column_stride: 41,
            },
            shape,
        );
        assert_eq!(product, expected, "in {most} bytes");
    }
}

/// A NaN or an infinity reaches only the entries it belongs to, also where a zero multiplies it,
/// and never through the zeros that fill a panel. No inner length gives zeros.
#[test]
fn values_that_are_not_finite_stay_in_their_entries() {
    let shape = [9, 3, 10];
    let mut left = vec![0.0; 27];
    let mut right = vec![1.0; 30];
    left[3 * 8 + 1] = f64::INFINITY;
    right[10 * 2 + 9] = f64::NAN;
    let of = |data: &[f64], columns: isize| Matrix {
        data: data.as_ptr(),
        row_stride: columns,
        column_stride: 1,
    };
    let product = multiply(64, of(&left, 3), of(&right, 10), shape);
    for (place, value) in product.iter().enumerate() {
        let (row, column) = (place / 10, place % 10);
        assert_eq!(value.is_nan(), column == 9, "{place}");
        assert_eq!(value.is_infinite(), row == 8 && column < 9, "{place}");
    }
    let empty = multiply(64, of(&left, 0), of(&right, 10), [2, 0, 2]);
    assert_eq!(empty, [0.0; 4]);
    assert!(multiply(64, of(&left, 3), of(&right, 0), [2, 3, 0]).is_empty());
}
