// SPDX-License-Identifier: MIT OR Apache-2.0
//! KISS-Ops clauses on parameterized ops that have a reference subject: the explicit attributes and the
//! `reduce_var` value rules (§6.13-0004), and the float accumulator rule of `matmul` (§6.17-0008).

use kiss_conformance::opattrs::encode_reduce_var;
use kiss_conformance::opattrs_value::{base_attrs, encode};
use kiss_conformance::packed_reduce::{welford_fold, welford_variance};
use kiss_conformance::structural::{matmul_attrs_check, MatmulAttrDecline};
use kiss_conformance::structure_key::DTYPES;

const WINDOW: [&str; 5] = ["window_size", "stride", "dilation", "padding_lo", "padding_hi"];

/// Every op here refuses to encode when one of its named attributes is left out.
fn assert_must_declare(op: &str, fields: &[&str]) {
    let full = base_attrs(op).unwrap_or_else(|| panic!("KISS-OPS-6.13-0004: {op} has no attributes"));
    assert!(encode(op, &full).is_ok(), "KISS-OPS-6.13-0004: control, the full {op} record encodes");
    for field in fields {
        let mut partial = full.clone();
        partial.retain(|(name, _)| name != field);
        assert_eq!(partial.len() + 1, full.len(), "KISS-OPS-6.13-0004: {op} carries {field}");
        assert!(encode(op, &partial).is_err(), "KISS-OPS-6.13-0004: {op} without {field} must not encode");
    }
}

/// `reduce_var` over `xs` with and without the Bessel correction, from the reference Welford fold.
fn variance(xs: &[f32], bessel: bool) -> f32 {
    welford_variance(welford_fold(xs).expect("short input"), bessel)
}

/// KISS-OPS-6.13-0004: the semantics-affecting attributes are carried explicitly, the correction
/// selects the `n - 1` divisor, an empty reduction is NaN, and cancellation never makes a variance
/// negative or a standard deviation NaN. Not covered: the `count_include_pad` divisor (no pool
/// evaluator here).
// Backs[enforced]: KISS-OPS-6.13-0004 [declared-attributes, bessel-divisor, empty-nan, non-negative]
#[test]
fn test_ops_parameterized_attributes_explicit() {
    for op in ["reduce_var", "reduce_std"] {
        assert_must_declare(op, &["bessel_correction"]);
    }
    for op in ["softmax", "log_softmax"] {
        assert_must_declare(op, &["norm_axes"]);
    }
    assert_must_declare("max_pool", &WINDOW);
    assert_must_declare("avg_pool", &WINDOW);
    assert_must_declare("avg_pool", &["count_include_pad"]);
    assert_must_declare("im2col", &WINDOW);
    assert_must_declare("im2col", &["output_column_ordering"]);
    // The correction is an attribute on the wire, not a different op: only its byte differs.
    let (plain, corrected) = (encode_reduce_var(&[1], 2, true, false), encode_reduce_var(&[1], 2, true, true));
    assert_ne!(plain, corrected, "KISS-OPS-6.13-0004: bessel_correction reaches the wire");

    let four = [1.0, 2.0, 3.0, 4.0];
    assert_eq!(variance(&four, false), 1.25, "KISS-OPS-6.13-0004: population divisor n");
    assert_eq!(variance(&four, true), 5.0 / 3.0, "KISS-OPS-6.13-0004: Bessel divisor n - 1");
    for bessel in [false, true] {
        assert!(variance(&[], bessel).is_nan(), "KISS-OPS-6.13-0004: empty is NaN, bessel={bessel}");
    }
    // A mean that greatly exceeds the spread (f32 spacing at 1e8 is 8), and a spread of zero.
    for xs in [[1.0e8_f32, 100_000_008.0, 1.0e8], [1.0e8; 3], [-0.0; 3]] {
        let v = variance(&xs, false);
        assert!(v.is_sign_positive() && v >= 0.0, "KISS-OPS-6.13-0004: variance {v} of {xs:?} is >= +0");
        assert!(!v.sqrt().is_nan(), "KISS-OPS-6.13-0004: reduce_std of {xs:?} is not NaN");
    }
}

/// KISS-OPS-6.17-0008, the accumulator rule: for a float compute dtype the accumulator is a float
/// at least as wide, or the diagonal. Not covered: the per-pair determinism class and tolerance.
// Backs[enforced]: KISS-OPS-6.17-0008 [float-accumulator-at-least-as-wide]
#[test]
fn test_ops_accumulator_tolerance_cell_class() {
    let floats = [("f16", 16), ("bf16", 16), ("f32", 32), ("f64", 64)];
    for (compute, width) in floats {
        assert_eq!(matmul_attrs_check(compute, 0), Ok(()), "KISS-OPS-6.17-0008: {compute} diagonal");
        for (index, accumulator) in DTYPES.iter().enumerate() {
            let ordinal = index as u8 + 1;
            let got = matmul_attrs_check(compute, ordinal);
            let wide_float = floats.iter().any(|&(name, w)| name == *accumulator && w >= width);
            if wide_float {
                assert_eq!(got, Ok(()), "KISS-OPS-6.17-0008: {compute} into {accumulator}");
            } else {
                assert!(
                    matches!(got, Err(MatmulAttrDecline::FloatAccumulator | MatmulAttrDecline::AccumulatorOrdinal(_))),
                    "KISS-OPS-6.17-0008: {compute} into {accumulator} must decline, got {got:?}"
                );
            }
        }
    }
}
