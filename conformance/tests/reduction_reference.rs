// SPDX-License-Identifier: MIT OR Apache-2.0
use kiss_conformance::reduction_reference::{sum_reference, FloatWidth};
use FloatWidth::{Bf16, F32, F64};

// Backs[enforced]: KISS-OPS-6.17-0009 [reference-value] — ascending index, inputs rounded to S, each accumulate rounded to A, result rounded to S
#[test]
fn test_ops_accumulator_reference_value() {
    // Ascending order: 1e8 + 1 -> 1e8 in f32, -1e8 -> 0, + 1 -> 1. In f64 nothing is lost.
    let cancel = [1.0e8f32, 1.0, -1.0e8, 1.0];
    assert_eq!(sum_reference(F32, F32, &cancel), Some(1.0));
    assert_eq!(sum_reference(F32, F64, &cancel), Some(2.0));
    // Each accumulate is rounded to A: 256 + 1 is a bf16 tie that stays 256, twice.
    assert_eq!(sum_reference(Bf16, Bf16, &[256.0, 1.0, 1.0]), Some(256.0));
    assert_eq!(sum_reference(Bf16, F32, &[256.0, 1.0, 1.0]), Some(258.0));
    // Each input is rounded to S: 1 + 3 * 2^-9 rounds up to 1 + 2^-7 before it is accumulated.
    let x = 1.005_859_4f32;
    assert_eq!(sum_reference(Bf16, F32, &[x, x]), Some(2.015625));
    // The result is rounded to S: the f32 accumulator holds 257.
    assert_eq!(sum_reference(Bf16, F32, &[256.0, 1.0]), Some(256.0));
    // ... and rounded once from A: 1 + 2^-8 + 2^-40 is above the bf16 tie.
    let above_tie = [1.0f32, 2.0f32.powi(-8), 2.0f32.powi(-40)];
    assert_eq!(sum_reference(Bf16, F64, &above_tie), Some(1.0078125));
    // An accumulator narrower than the compute dtype is not a cell.
    assert_eq!(sum_reference(F32, Bf16, &[1.0]), None);
}
