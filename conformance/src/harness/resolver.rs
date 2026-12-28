// SPDX-License-Identifier: MIT OR Apache-2.0
//! Decomposition-resolver: evaluates a non-primitive op's KISS-Ops reference
//! decomposition down to the primitive floor (KISS-CONFORM-6.5-0004). Increment 2
//! is focused on `reduce_mean = div(reduce(sum, x), reduced_count)` (ops.md §6.13).

use crate::structural::{reassoc_bound_f32, reduce_axis2_f32, reduce_f32, Monoid};

/// The `reduce_mean` oracle as its reference decomposition, evaluated at the floor:
/// `div(reduce(sum, x), count)`. It composes the floor `reduce_f32(_, Sum)` (a fold
/// of the `add` primitive) with a divide — it never terminates above the floor and
/// is not a monolithic mean.
pub fn reduce_mean_oracle(xs: &[f32]) -> f32 {
    assert!(!xs.is_empty(), "reduce_mean_oracle: empty slice has no defined mean");
    reduce_f32(xs, Monoid::Sum) / xs.len() as f32
}

/// The absolute tolerance for comparing a candidate `reduce_mean` against the oracle:
/// **2×** the reassociation band of the interior sum (`reassoc_bound_f32(n, Σ|x|)`),
/// divided by `count` since the mean divides the sum by `n`. The 2× factor is load-
/// bearing, not headroom: the differential compares a CANDIDATE summation order
/// against the SEQUENTIAL-oracle order — two *different*, independently-rounded
/// orders, each individually within one `reassoc_bound_f32` of the true (real-number)
/// sum, so they can differ from EACH OTHER by up to the sum of their two bounds, i.e.
/// 2× the single-order bound (see `reassoc_bound_f32`'s own doc in `structural.rs`,
/// which states a caller comparing two orders MAY declare exactly this). Using the
/// 1× (single-order-vs-exact) band here would be unsound for this comparison and
/// could reject a legitimately-reassociated candidate. An absolute band (§6.8-0004 /
/// the #92 accumulator-tolerance model), not a ULP count.
pub fn reduce_mean_abs_tol(xs: &[f32]) -> f32 {
    assert!(!xs.is_empty(), "reduce_mean_abs_tol: empty slice has no defined mean");
    let sum_abs = xs.iter().map(|x| x.abs()).sum::<f32>();
    2.0 * reassoc_bound_f32(xs.len(), sum_abs) / xs.len() as f32
}

/// The `reduce(monoid, axis)` oracle for a rank-2 tensor — the §6.11-0002
/// primitive, evaluated by the floor `reduce_axis2_f32`.
pub fn reduce_axis_oracle(data: &[f32], extents: [usize; 2], axis: usize, monoid: Monoid) -> Vec<f32> {
    reduce_axis2_f32(data, extents, axis, monoid)
}

/// Per-output-cell absolute tolerance for a Sum-monoid axis reduction: `2 ×`
/// the reassociation band of THAT cell's own reduced slice (its own length +
/// abs-sum bound its own reassociation, not the whole tensor's). The 2× is the
/// two-order rule (candidate order vs oracle order — see reduce_mean_abs_tol).
/// (Max/Min are exact-byte; this band is ignored on the exact-byte path.)
pub fn reduce_axis_abs_tol(data: &[f32], extents: [usize; 2], axis: usize) -> Vec<f32> {
    let [rows, cols] = extents;
    let band = |slice_abs_sum: f32, len: usize| 2.0 * reassoc_bound_f32(len, slice_abs_sum);
    match axis {
        1 => (0..rows)
            .map(|r| band(data[r * cols..(r + 1) * cols].iter().map(|x| x.abs()).sum(), cols))
            .collect(),
        0 => (0..cols)
            .map(|c| band((0..rows).map(|r| data[r * cols + c].abs()).sum(), rows))
            .collect(),
        _ => panic!("rank-2 axis must be 0 or 1"),
    }
}

/// `reduce_mean` over one axis of a rank-2 tensor, as its reference decomposition
/// `div(reduce(sum, x, axis), extents[axis])`. The divisor is the reduced axis's
/// extent, never the total element count.
pub fn reduce_mean_axis_oracle(data: &[f32], extents: [usize; 2], axis: usize) -> Vec<f32> {
    let count = extents[axis];
    assert!(count > 0, "reduce_mean_axis_oracle: an empty axis has no defined mean");
    let sums = reduce_axis_oracle(data, extents, axis, Monoid::Sum);
    sums.into_iter().map(|s| s / count as f32).collect()
}

/// Per-output-cell absolute tolerance for [`reduce_mean_axis_oracle`]: each cell's
/// two-order sum band (see [`reduce_axis_abs_tol`]) divided by the axis extent.
pub fn reduce_mean_axis_abs_tol(data: &[f32], extents: [usize; 2], axis: usize) -> Vec<f32> {
    let count = extents[axis];
    assert!(count > 0, "reduce_mean_axis_abs_tol: an empty axis has no defined mean");
    let bands = reduce_axis_abs_tol(data, extents, axis);
    bands.into_iter().map(|t| t / count as f32).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // KISS-CONFORM-6.5-0004: the oracle for the non-primitive `reduce_mean` MUST be
    // its reference decomposition div(reduce(sum,x), count) evaluated at the floor —
    // NOT a monolithic mean. Teeth: on an input where a running-average mean
    // (m += (x-m)/(i+1)) diverges from sum/n, the resolver matches sum/n, and it is
    // built from the floor `reduce_f32(_, Sum)` + a divide (a wrong monoid or wrong
    // divisor would change the value on the checked input).
    #[test]
    fn test_conform_oracle_resolves_to_floor() {
        let xs = [1.0f32, 2.0, 3.0, 4.0];
        // decomposition value: sum then divide.
        let expected = crate::structural::reduce_f32(&xs, crate::structural::Monoid::Sum) / xs.len() as f32;
        assert_eq!(reduce_mean_oracle(&xs), expected);

        // NOTE(deviation from brief): the brief's literal `[1e7, 1.0, 1.0, 1.0, 1.0]`
        // does NOT actually diverge in f32 (verified: both round to bit-identical
        // 0x49f42406) — the coarse ULP at that magnitude swallows the tiny difference
        // between the two algorithms' rounding paths. Substituted with a
        // brute-force-verified genuinely-divergent input (dec=0x4b3ebc23 vs
        // running=0x4b3ebc22) so this assertion has real teeth.
        let big = [1e8f32, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]; // sum/n and running-avg differ here
        let mut r2 = 0.0f32;
        for (i, &x) in big.iter().enumerate() { r2 += (x - r2) / (i as f32 + 1.0); }
        let dec = crate::structural::reduce_f32(&big, crate::structural::Monoid::Sum) / big.len() as f32;
        assert_eq!(reduce_mean_oracle(&big), dec);
        assert_ne!(reduce_mean_oracle(&big).to_bits(), r2.to_bits(),
            "the resolver must be the sum/n decomposition, distinguishable from a running-average mean");
    }

    // KISS-CONFORM-6.13-0006a / freeze-gate soundness: the tolerance MUST be the
    // 2× reassociation band (comparing two independently-rounded summation orders
    // against each other, not one order against the exact sum — see the doc-comment
    // on `reduce_mean_abs_tol` and on `reassoc_bound_f32` in structural.rs). Pins
    // the 2× decision itself, not just the call chain: recomputing the identical
    // expression as the body would only catch an edit, never a reversion to the
    // (unsound, too-tight) 1× band. So this asserts BOTH the exact 2× value AND
    // that it is strictly greater than the 1× value — a revert to 1× fails here.
    // harness-internal: unit test of the harness tolerance resolver; verifies no clause
    #[test]
    fn abs_tol_is_the_reassociation_band_over_n() {
        let xs = [1.0f32, -2.0, 3.0, -4.0, 5.0];
        let n = xs.len();
        let sum_abs = xs.iter().map(|x| x.abs()).sum::<f32>();
        let one_x = crate::structural::reassoc_bound_f32(n, sum_abs) / n as f32;
        let two_x = 2.0 * crate::structural::reassoc_bound_f32(n, sum_abs) / n as f32;
        assert_eq!(reduce_mean_abs_tol(&xs), two_x);
        assert!(reduce_mean_abs_tol(&xs) > one_x,
            "the tolerance must be the 2x band, not the 1x single-order-vs-exact band");
    }

    // harness-internal: unit test of the harness tolerance resolver; verifies no clause
    #[test]
    fn axis_oracle_and_per_row_band() {
        let d = [1.0f32, -2.0, 3.0, 4.0, 5.0, 6.0]; // [2,3]
        assert_eq!(reduce_axis_oracle(&d, [2, 3], 1, crate::structural::Monoid::Sum), vec![2.0, 15.0]);
        // per-row band: row0 abs-sum=6 over 3 addends, row1 abs-sum=15 over 3.
        let t = reduce_axis_abs_tol(&d, [2, 3], 1);
        assert_eq!(t.len(), 2);
        assert_eq!(t[0], 2.0 * crate::structural::reassoc_bound_f32(3, 6.0));
        assert_eq!(t[1], 2.0 * crate::structural::reassoc_bound_f32(3, 15.0));
    }

    // harness-internal: unit test of the harness tolerance resolver; verifies no clause
    #[test]
    fn mean_axis_divides_by_the_reduced_extent() {
        let d = [1.0f32, -2.0, 4.0, 4.0, 5.0, 6.0]; // [2,3]
        assert_eq!(reduce_mean_axis_oracle(&d, [2, 3], 1), vec![1.0, 5.0]);
        assert_eq!(reduce_mean_axis_oracle(&d, [2, 3], 0), vec![2.5, 1.5, 5.0]);
        let sum_band = reduce_axis_abs_tol(&d, [2, 3], 0);
        let mean_band = reduce_mean_axis_abs_tol(&d, [2, 3], 0);
        assert_eq!(mean_band, sum_band.iter().map(|t| t / 2.0).collect::<Vec<_>>());
    }
}
