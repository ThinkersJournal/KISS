// SPDX-License-Identifier: MIT OR Apache-2.0
//! The per-cell reference value of a float `sum` reduction (KISS-OPS §6.17-0009): ascending index,
//! each input rounded to the compute dtype `S`, each accumulate atom rounded to the accumulator
//! dtype `A`, the result rounded to `S`.

use crate::fp::{bf16_to_f32, f32_to_bf16};

/// The float dtypes this reference covers, narrowest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FloatWidth {
    Bf16,
    F32,
    F64,
}

/// Narrow `x` to `f32` rounding to odd, so that a following round to `bf16` rounds once.
fn f32_round_to_odd(x: f64) -> f32 {
    let y = x as f32;
    if !y.is_finite() || f64::from(y) == x {
        return y;
    }
    let toward_zero =
        if f64::from(y).abs() > x.abs() { f32::from_bits(y.to_bits() - 1) } else { y };
    f32::from_bits(toward_zero.to_bits() | 1)
}

fn round_to(width: FloatWidth, x: f64) -> f64 {
    match width {
        FloatWidth::Bf16 => f64::from(bf16_to_f32(f32_to_bf16(f32_round_to_odd(x)))),
        FloatWidth::F32 => f64::from(x as f32),
        FloatWidth::F64 => x,
    }
}

/// One accumulate atom, rounded once to `a`. Both operands are already values of `a`, so for the
/// narrow widths the addition is done in `f32` (24 bits, enough that rounding on to `bf16` is exact).
fn accumulate(a: FloatWidth, p: f64, x: f64) -> f64 {
    match a {
        FloatWidth::Bf16 | FloatWidth::F32 => round_to(a, f64::from(p as f32 + x as f32)),
        FloatWidth::F64 => p + x,
    }
}

/// The §6.17-0009 reference value of the (compute `s`, accumulator `a`) `sum` cell, starting from the
/// `+0.0` identity. `None` when `s` is `f64` (the inputs here are `f32`) or `a` is narrower than `s`
/// (§6.17-0008 forbids that cell).
pub fn sum_reference(s: FloatWidth, a: FloatWidth, inputs: &[f32]) -> Option<f64> {
    if s == FloatWidth::F64 || a < s {
        return None;
    }
    let total = inputs
        .iter()
        .fold(0.0, |p, &x| accumulate(a, p, round_to(s, f64::from(x))));
    Some(round_to(s, total))
}
