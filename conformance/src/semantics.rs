// SPDX-License-Identifier: MIT OR Apache-2.0
//! From-scratch CPU oracle for the pinned floating-point primitive semantics
//! (KISS-Ops §2.3 and the §6.15 reference decompositions).
//!
//! This is a Conform §6.5 differential oracle: each function is the op's *reference
//! decomposition transcribed directly*, sharing no lowering code with any generator.
//! Its purpose is to make the load-bearing numeric distinctions the spec pins in
//! prose — NaN-propagating vs NaN-suppressing min/max, and `relu` ≠ `max(x,0)` —
//! executable, so an implementation under test can be differenced against them.
//!
//! Each `!= a` test below is exactly `cmp_ne(a, a)` (true iff `a` is NaN), and each
//! `>=` / `<=` is `cmp_ge` / `cmp_le`; the branch structure mirrors the §6.15
//! `select(...)` decomposition one-for-one.

use crate::hp::{
    round_atom_to_f32, round_atom_to_f64, Atan, Cos, Erf, Exp, Lgamma, Log, Sin, ERF_MAX_ARG, LGAMMA_MAX_ARG, LGAMMA_MIN_ARG,
    lgamma_in_domain,
};

/// `max_prop` — NaN-**propagating** maximum (`torch.maximum`). §6.15:
/// `select(cmp_ne(a,a), a, select(cmp_ne(b,b), b, select(cmp_ge(a,b), a, b)))`.
#[allow(clippy::eq_op)] // `a != a` renders §6.15's cmp_ne(a,a) is-NaN primitive verbatim, not a typo
pub fn max_prop(a: f32, b: f32) -> f32 {
    if a != a { a } else if b != b { b } else if a >= b { a } else { b }
}

/// `min_prop` — NaN-**propagating** minimum (`torch.minimum`). §6.15:
/// `select(cmp_ne(a,a), a, select(cmp_ne(b,b), b, select(cmp_le(a,b), a, b)))`.
#[allow(clippy::eq_op)] // `a != a` renders §6.15's cmp_ne(a,a) is-NaN primitive verbatim, not a typo
pub fn min_prop(a: f32, b: f32) -> f32 {
    if a != a { a } else if b != b { b } else if a <= b { a } else { b }
}

/// `fmax_ieee` — NaN-**suppressing** maximum (IEEE-754 maxNum). §6.15:
/// `select(cmp_ne(a,a), b, select(cmp_ne(b,b), a, select(cmp_ge(a,b), a, b)))`.
#[allow(clippy::eq_op)] // `a != a` renders §6.15's cmp_ne(a,a) is-NaN primitive verbatim, not a typo
pub fn fmax_ieee(a: f32, b: f32) -> f32 {
    if a != a { b } else if b != b { a } else if a >= b { a } else { b }
}

/// `fmin_ieee` — NaN-**suppressing** minimum (IEEE-754 minNum). §6.15:
/// `select(cmp_ne(a,a), b, select(cmp_ne(b,b), a, select(cmp_le(a,b), a, b)))`.
#[allow(clippy::eq_op)] // `a != a` renders §6.15's cmp_ne(a,a) is-NaN primitive verbatim, not a typo
pub fn fmin_ieee(a: f32, b: f32) -> f32 {
    if a != a { b } else if b != b { a } else if a <= b { a } else { b }
}

// The same four minmax decompositions at the `f64` compute dtype. The §6.13
// signed-zero tie vectors are pinned per-dtype (f32 / f64 / bf16), so the oracle
// carries each compute width explicitly rather than assuming the f32 path
// generalizes. Branch structure is identical to the f32 forms above.

/// `max_prop` at `f64` — the §6.13 decomposition, `f64` compute dtype.
#[allow(clippy::eq_op)] // `a != a` renders §6.15's cmp_ne(a,a) is-NaN primitive verbatim, not a typo
pub fn max_prop_f64(a: f64, b: f64) -> f64 {
    if a != a { a } else if b != b { b } else if a >= b { a } else { b }
}

/// `min_prop` at `f64` — the §6.13 decomposition, `f64` compute dtype.
#[allow(clippy::eq_op)] // `a != a` renders §6.15's cmp_ne(a,a) is-NaN primitive verbatim, not a typo
pub fn min_prop_f64(a: f64, b: f64) -> f64 {
    if a != a { a } else if b != b { b } else if a <= b { a } else { b }
}

/// `fmax_ieee` at `f64` — the §6.13 decomposition, `f64` compute dtype.
#[allow(clippy::eq_op)] // `a != a` renders §6.15's cmp_ne(a,a) is-NaN primitive verbatim, not a typo
pub fn fmax_ieee_f64(a: f64, b: f64) -> f64 {
    if a != a { b } else if b != b { a } else if a >= b { a } else { b }
}

/// `fmin_ieee` at `f64` — the §6.13 decomposition, `f64` compute dtype.
#[allow(clippy::eq_op)] // `a != a` renders §6.15's cmp_ne(a,a) is-NaN primitive verbatim, not a typo
pub fn fmin_ieee_f64(a: f64, b: f64) -> f64 {
    if a != a { b } else if b != b { a } else if a <= b { a } else { b }
}

/// `relu` — `x < 0 ? 0 : x`. NaN-**propagating** and `-0.0`-preserving (§2.3).
/// It is **not** `max(x, 0)`, which would scrub NaN and normalize `-0.0`.
pub fn relu(x: f32) -> f32 {
    if x < 0.0 {
        0.0
    } else {
        x
    }
}

/// The wrong-but-common `max(x, 0)` that §2.3 warns `relu` is **not** — provided
/// so the divergence is a test rather than a footnote. (Its sign of zero is
/// platform-unspecified; only its NaN-scrubbing is asserted.)
pub fn naive_max_x_zero(x: f32) -> f32 {
    x.max(0.0)
}

// ---- scalar arithmetic atoms (IEEE-754) -------------------------------------

pub fn add(a: f32, b: f32) -> f32 { a + b }
pub fn sub(a: f32, b: f32) -> f32 { a - b }
pub fn mul(a: f32, b: f32) -> f32 { a * b }
pub fn div(a: f32, b: f32) -> f32 { a / b }

// ---- sign-bit atoms: raw-bit manipulation (the "select moves raw bits" rule) -

/// `neg` — flip the sign bit (so `neg(NaN)` keeps the payload, flips the sign;
/// `neg(+0.0) = -0.0`).
pub fn neg(x: f32) -> f32 {
    f32::from_bits(x.to_bits() ^ 0x8000_0000)
}

/// `abs` — clear the sign bit (`abs(-0.0) = +0.0`; `abs(NaN)` keeps the payload).
pub fn abs(x: f32) -> f32 {
    f32::from_bits(x.to_bits() & 0x7FFF_FFFF)
}

/// `copysign(x, y)` — magnitude of `x` with the sign bit of `y`.
pub fn copysign(x: f32, y: f32) -> f32 {
    f32::from_bits((x.to_bits() & 0x7FFF_FFFF) | (y.to_bits() & 0x8000_0000))
}

// ---- sign / step (§6.15 decompositions) -------------------------------------

/// `sign` — §6.15 `select(cmp_gt(x,0),1,select(cmp_lt(x,0),-1,0))`; `sign(NaN)=0`,
/// `sign(±0)=0`.
pub fn sign(x: f32) -> f32 {
    if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { 0.0 }
}

/// `step` — §6.15 `select(cmp_gt(x,0),1,0)`; `step(NaN)=0`, `step(0)=0`.
pub fn step(x: f32) -> f32 {
    if x > 0.0 { 1.0 } else { 0.0 }
}

// ---- rounding atoms ----------------------------------------------------------

pub fn floor(x: f32) -> f32 { x.floor() }
pub fn ceil(x: f32) -> f32 { x.ceil() }
pub fn trunc(x: f32) -> f32 { x.trunc() }

/// `round_even` — round-half-to-even (banker's rounding): `0.5 -> 0`, `1.5 -> 2`,
/// `2.5 -> 2` — distinct from round-half-away-from-zero.
pub fn round_even(x: f32) -> f32 {
    x.round_ties_even()
}

/// `rem_floor` — floored remainder, taking the sign of the **divisor** (§6.15-0003).
/// `a - b * floor(a / b)`. Distinct from `rem_trunc`; MUST NOT be substituted.
pub fn rem_floor(a: f32, b: f32) -> f32 {
    sub(a, mul(b, floor(div(a, b))))
}

/// `rem_trunc` — truncated remainder / `fmod`, taking the sign of the **dividend**
/// (§6.15-0003). `a - b * trunc(a / b)`. Distinct from `rem_floor`.
pub fn rem_trunc(a: f32, b: f32) -> f32 {
    sub(a, mul(b, trunc(div(a, b))))
}

/// `hypot(a, b)` (§6.13-0007). Yields `+∞` whenever **either** operand is infinite,
/// even if the other is NaN (the IEEE-754 hypot infinity rule), overriding the
/// naive `sqrt(a² + b²)` — which yields NaN for `(±∞, NaN)`. For finite inputs a
/// NaN operand propagates NaN.
pub fn hypot(a: f32, b: f32) -> f32 {
    if a.is_infinite() || b.is_infinite() {
        return f32::INFINITY;
    }
    (a * a + b * b).sqrt()
}

// ---- oracle boundary rounding (Conform §6.5-0006) ---------------------------

/// Narrow an f64 differential value to an f32 compute dtype and back
/// (KISS-Conform §6.5-0006). A discontinuous op (`cmp_*`, a `select` condition,
/// `sign`, `step`) resolves its boundary in the op's compute dtype, so the oracle
/// MUST round each operand to that dtype BEFORE the comparison — a single
/// round-to-nearest, mirroring the kernel's own store/compute rounding. This is
/// the reference oracle's `round_to_compute` discipline (Baracuda
/// `oracle.rs:507`): deciding on the un-narrowed f64 value flips spuriously when
/// two operands are distinct in wide precision but equal after rounding to f32.
pub fn round_to_compute_f32(x: f64) -> f64 {
    x as f32 as f64
}

// ---- ordered comparisons (IEEE; a NaN operand => all false except `cmp_ne`) ---

pub fn cmp_eq(a: f32, b: f32) -> bool { a == b }
pub fn cmp_ne(a: f32, b: f32) -> bool { a != b }
pub fn cmp_lt(a: f32, b: f32) -> bool { a < b }
pub fn cmp_le(a: f32, b: f32) -> bool { a <= b }
pub fn cmp_gt(a: f32, b: f32) -> bool { a > b }
pub fn cmp_ge(a: f32, b: f32) -> bool { a >= b }

/// `isnan(x)` is exactly `cmp_ne(x, x)` (the Ops primitive-floor identity).
pub fn isnan(x: f32) -> bool {
    cmp_ne(x, x)
}

// ============================================================================
// select condition semantics (§6.5-0003) and the complex/pow/refine oracles
// (§6.18-0004, §6.18-0006, §6.13-0005, §6.13-0003). Appended to semantics.rs.
// ============================================================================

/// `select(cond, a, b)` — §6.5-0001: yields `a` when `cond != 0` and `b` when
/// `cond == 0`, moving the chosen arm as a raw-bit copy (§6.5-0002). The `cond`
/// test is the IEEE compare `cond != 0` (§6.5-0003): `-0.0` compares **equal** to
/// zero (false, takes `b`) and any NaN is non-zero (true, takes `a`). A bit-nonzero
/// test (`cond.to_bits() != 0`) would wrongly treat `-0.0` (bits 0x8000_0000) as
/// true, and a `cond > 0` test would wrongly treat NaN as false.
pub fn select(cond: f32, a: f32, b: f32) -> f32 {
    if cond != 0.0 { a } else { b }
}

/// An interleaved (re, im) `c64` value (a pair of `f32`; the sk3 spelling was `c32`): `[real, imaginary]` (§6.1-0012 layout).
pub type C32 = [f32; 2];

/// `cadd` — componentwise `add` per lane (§6.18-0004).
pub fn cadd(z: C32, w: C32) -> C32 { [add(z[0], w[0]), add(z[1], w[1])] }

/// `csub` — componentwise `sub` per lane (§6.18-0004).
pub fn csub(z: C32, w: C32) -> C32 { [sub(z[0], w[0]), sub(z[1], w[1])] }

/// `cneg` — negate (flip the sign bit of) **both** lanes (§6.18-0004). `neg`
/// flips the sign bit, so `+0.0 -> -0.0` on each lane (not `0 - x`).
pub fn cneg(z: C32) -> C32 { [neg(z[0]), neg(z[1])] }

/// `cconj` — raw-copy the real lane, flip the **sign bit** of the imaginary lane
/// (§6.18-0004): `+0.0 -> -0.0`. This uses `neg` (a bit flip), NOT `sub(0.0, b)`
/// — the latter yields `+0.0` for `b = +0.0` under round-to-nearest.
pub fn cconj(z: C32) -> C32 { [z[0], neg(z[1])] }

fn is_zero_c(z: C32) -> bool { z[0] == 0.0 && z[1] == 0.0 }
fn is_finite_c(z: C32) -> bool { z[0].is_finite() && z[1].is_finite() }
fn has_inf_lane(z: C32) -> bool { z[0].is_infinite() || z[1].is_infinite() }

/// `cdiv` — `((ac + bd) + (bc − ad)i) / (c² + d²)` for finite operands with a
/// nonzero denominator, plus the ISO C99/C11 **Annex G** recovery (§6.18-0006).
/// The zero-denominator and complex-infinity-denominator results are pinned, with the
/// sign of a zero in the denominator counting (the Annex G sample method):
///   * `(a,b)` with a non-NaN lane over `(±0,±0)` -> `copysign(∞,c)·a + i·copysign(∞,c)·b`,
///     NOT `0/0 = NaN`; a zero numerator lane gives NaN in that lane;
///   * complex-infinity denominator, finite numerator -> a complex **zero**,
///     `(+0)·(a·c₁ + b·d₁) + i·(+0)·(b·c₁ − a·d₁)` with `c₁`, `d₁` the infinite lanes
///     reduced to `±1` and the others to `±0`;
///   * complex-infinity numerator, finite nonzero denominator -> a complex **infinity**.
pub fn cdiv(z: C32, w: C32) -> C32 {
    let (a, b) = (z[0], z[1]);
    let (c, d) = (w[0], w[1]);
    // A numerator with a non-NaN lane over a complex ZERO denominator.
    if is_zero_c(w) && !(a.is_nan() && b.is_nan()) {
        let inf = copysign(f32::INFINITY, c);
        return [mul(inf, a), mul(inf, b)];
    }
    // Complex-infinity denominator, finite numerator -> complex zero.
    if has_inf_lane(w) && is_finite_c(z) {
        let (c1, d1) = (inf_to_one(c), inf_to_one(d));
        return [
            mul(0.0, add(mul(a, c1), mul(b, d1))),
            mul(0.0, sub(mul(b, c1), mul(a, d1))),
        ];
    }
    // Finite nonzero denominator (also inf-numerator / finite-denominator, which
    // has no div-by-zero): the real decomposition of the §6.18 table.
    let t = add(mul(c, c), mul(d, d));
    let q = [
        div(add(mul(a, c), mul(b, d)), t),
        div(sub(mul(b, c), mul(a, d)), t),
    ];
    if q[0].is_nan() && q[1].is_nan() && has_inf_lane(z) && is_finite_c(w) && !is_zero_c(w) {
        return recover_infinite_quotient(z, w);
    }
    q
}

/// Annex G G.5.1: an infinite numerator over a finite nonzero denominator whose real
/// decomposition came out NaN in both lanes.
fn recover_infinite_quotient(z: C32, w: C32) -> C32 {
    let (a, b) = (inf_to_one(z[0]), inf_to_one(z[1]));
    let (c, d) = (w[0], w[1]);
    let inf = f32::INFINITY;
    [mul(inf, add(mul(a, c), mul(b, d))), mul(inf, sub(mul(b, c), mul(a, d)))]
}

/// The WRONG `cdiv` the clause forbids: it always routes through the real `div`
/// atom, so a complex zero denominator gives `0/0 = NaN` (and an infinite
/// denominator gives `inf/inf = NaN`) where Annex G pins a complex infinity /
/// complex zero. Provided so the divergence is a test, not a footnote.
pub fn cdiv_via_real_div(z: C32, w: C32) -> C32 {
    let (a, b) = (z[0], z[1]);
    let (c, d) = (w[0], w[1]);
    let t = add(mul(c, c), mul(d, d));
    [
        div(add(mul(a, c), mul(b, d)), t),
        div(sub(mul(b, c), mul(a, d)), t),
    ]
}

fn is_integer(b: f32) -> bool { b.is_finite() && b == trunc(b) }
fn is_odd_integer(b: f32) -> bool { is_integer(b) && rem_trunc(abs(b), 2.0) == 1.0 }

/// `a^b` for `a > 0` — the reference `exp(b·log(a))` at an accuracy the refinement
/// clause (§6.13-0003) permits (computed in f64, rounded once).
fn f32_pow_pos(a: f32, b: f32) -> f32 {
    (a as f64).powf(b as f64) as f32
}

/// `pow` pinned over its full domain (§6.13-0005): the IEEE 754-2019 9.2.1 special-value
/// table as nine ORDERED rules (first match wins; `±inf` is a non-integer, never an odd
/// integer, exponent). Only finite `a>0`, `a!=1`, finite nonzero `b` reaches the
/// `exp(b·log a)` reference (rule 9). A naive `exp(b·log(a))` (see [`pow_via_exp_log`]) gets
/// the negative-base, `0^0`, `1^NaN` and `1^±inf` cases wrong (NaN).
pub fn pow(a: f32, b: f32) -> f32 {
    // (1) pow(a, ±0) = 1 for every a, NaN included.
    if b == 0.0 {
        return 1.0;
    }
    // (2) pow(+1, b) = 1 for every b, NaN and ±inf included.
    if a == 1.0 {
        return 1.0;
    }
    // (3) otherwise a NaN operand gives NaN.
    if a.is_nan() || b.is_nan() {
        return f32::NAN;
    }
    // (4) pow(-1, ±inf) = 1.
    if a == -1.0 && b.is_infinite() {
        return 1.0;
    }
    // (5) b = ±inf: |a|<1 -> +0 / +inf ; |a|>1 (a = ±inf included) -> +inf / +0.
    if b.is_infinite() {
        let small = abs(a) < 1.0;
        return if (b > 0.0) == small { 0.0 } else { f32::INFINITY };
    }
    // From here `b` is finite and nonzero, and `a` is not NaN, not +1.
    // (6) ±0 base: magnitude +0 for b>0, +inf for b<0; sign flips only for a negative-zero
    // base with an odd-integer exponent.
    if a == 0.0 {
        let mag = if b > 0.0 { 0.0f32 } else { f32::INFINITY };
        if a.is_sign_negative() && is_odd_integer(b) {
            return copysign(mag, -1.0); // -0.0 or -inf
        }
        return mag;
    }
    // (7) ±inf base, finite b.
    if a.is_infinite() {
        let mag = if b > 0.0 { f32::INFINITY } else { 0.0f32 };
        if a < 0.0 && is_odd_integer(b) {
            return copysign(mag, -1.0);
        }
        return mag;
    }
    // (8) finite a<0, finite b: NaN unless b is an exact integer.
    if a < 0.0 {
        if is_integer(b) {
            let m = f32_pow_pos(abs(a), b); // |a|^b
            return if is_odd_integer(b) { neg(m) } else { m };
        }
        return f32::NAN;
    }
    // (9) finite a>0, a!=1, finite nonzero b: the reference at a refinement-permitted accuracy.
    f32_pow_pos(a, b)
}

/// The WRONG `pow` that computes only the `a>0` reference `exp(b·log(a))` for every
/// input: `log(a)` is NaN for `a<0` (so `pow(-2,3)` is NaN, not `-8`) and
/// `0·log(0) = 0·(-inf) = NaN` (so `pow(0,0)` is NaN, not `1`).
pub fn pow_via_exp_log(a: f32, b: f32) -> f32 {
    mul(b, a.ln()).exp()
}

/// `tanh` — the literal §6.13 reference decomposition
/// `(exp(x)-exp(-x)) / (exp(x)+exp(-x))`. For large `|x|` `exp(x)` overflows to
/// `+inf`, so `inf/inf = NaN` — the exact failure §6.13-0003 requires a conforming
/// kernel to avoid where the true function is finite.
pub fn tanh_literal_ref(x: f32) -> f32 {
    let ex = x.exp();
    let enx = neg(x).exp();
    div(sub(ex, enx), add(ex, enx))
}

/// `tanh` — the overflow-safe **refined** form §6.13-0003 REQUIRES for the
/// exp-of-large-argument family: finite where the literal reference overflows
/// (`tanh(100)=1`, `tanh(-100)=-1`), and equal to the reference's pinned meaning
/// within the op's declared ULP elsewhere.
pub fn tanh_refined(x: f32) -> f32 {
    x.tanh()
}

// ---------------------------------------------------------------------------
// Transcendental FRONT DOOR (Plan-B T5/T6). The wide-precision correctly-rounded
// atoms (`hp::Exp/Log/Sin`) assume a finite in-range argument. These entry points
// are where a transcendental's NaN is DECIDED (minted vs propagated) and where the
// domain / over-underflow extremes route to `±Inf`/`±0`/`NaN` before the atom sees
// them; every other finite input delegates to the atom, whose Ziv round already
// maps value overflow → Inf and underflow → subnormal/0. These are the correctly-
// rounded references, distinct from the libm-backed `pow`/`tanh` above.
// ---------------------------------------------------------------------------

/// `exp(x)` at f64, correctly rounded. `NaN → NaN`, `+Inf → +Inf`, `-Inf → +0`;
/// `x ≥ 710` overflows to `+Inf` and `x ≤ -746` underflows to `+0` (both extremes
/// also keep `reduce_exp`'s `|k|` in range). Every finite x in between delegates to
/// the atom, whose round resolves the true over/underflow boundary itself.
pub fn exp_f64(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    if x == f64::INFINITY {
        return f64::INFINITY;
    }
    if x == f64::NEG_INFINITY || x <= -746.0 {
        return 0.0;
    }
    if x >= 710.0 {
        return f64::INFINITY;
    }
    f64::from_bits(round_atom_to_f64(&Exp { x }).bits)
}

/// `exp(x)` at f32 — as [`exp_f64`] with the f32 over/underflow clamps.
pub fn exp(x: f32) -> f32 {
    if x.is_nan() {
        return f32::NAN;
    }
    if x == f32::INFINITY {
        return f32::INFINITY;
    }
    if x == f32::NEG_INFINITY || x <= -105.0 {
        return 0.0;
    }
    if x >= 89.0 {
        return f32::INFINITY;
    }
    f32::from_bits(round_atom_to_f32(&Exp { x: x as f64 }).bits as u32)
}

/// `log(x)` (natural log) at f64, correctly rounded. `NaN → NaN`, `x < 0 → NaN`,
/// `-Inf → NaN`, `±0 → -Inf`, `+Inf → +Inf`; positive finite delegates to the atom.
pub fn log_f64(x: f64) -> f64 {
    if x.is_nan() || x < 0.0 {
        return f64::NAN;
    }
    if x == 0.0 {
        return f64::NEG_INFINITY;
    }
    if x == f64::INFINITY {
        return f64::INFINITY;
    }
    f64::from_bits(round_atom_to_f64(&Log { x }).bits)
}

/// `log(x)` at f32.
pub fn log(x: f32) -> f32 {
    if x.is_nan() || x < 0.0 {
        return f32::NAN;
    }
    if x == 0.0 {
        return f32::NEG_INFINITY;
    }
    if x == f32::INFINITY {
        return f32::INFINITY;
    }
    f32::from_bits(round_atom_to_f32(&Log { x: x as f64 }).bits as u32)
}

/// `sin(x)` at f64, correctly rounded. `NaN → NaN`, `±Inf → NaN` (both MINT a NaN —
/// sin has no limit at infinity); every finite x delegates to the atom (Payne–Hanek
/// covers the whole finite f64 range).
pub fn sin_f64(x: f64) -> f64 {
    if x.is_nan() || x.is_infinite() {
        return f64::NAN;
    }
    f64::from_bits(round_atom_to_f64(&Sin { x }).bits)
}

/// `sin(x)` at f32.
pub fn sin(x: f32) -> f32 {
    if x.is_nan() || x.is_infinite() {
        return f32::NAN;
    }
    f32::from_bits(round_atom_to_f32(&Sin { x: x as f64 }).bits as u32)
}

/// `cos(x)` at f64, correctly rounded. `NaN → NaN`, `±Inf → NaN` (minted, as for `sin`).
pub fn cos_f64(x: f64) -> f64 {
    if x.is_nan() || x.is_infinite() {
        return f64::NAN;
    }
    f64::from_bits(round_atom_to_f64(&Cos { x }).bits)
}

/// `cos(x)` at f32.
pub fn cos(x: f32) -> f32 {
    if x.is_nan() || x.is_infinite() {
        return f32::NAN;
    }
    f32::from_bits(round_atom_to_f32(&Cos { x: x as f64 }).bits as u32)
}

/// `erf(x)` at f64, correctly rounded. `NaN → NaN`, `±0 → ±0`, `±Inf → ±1`, and `|x| ≥ 6` is `±1`
/// (`erfc(6) < 2^-55`, under half the spacing below 1, so the correctly rounded value is exactly 1).
pub fn erf_f64(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    if x == 0.0 {
        return x;
    }
    if x.abs() >= ERF_MAX_ARG {
        return 1.0f64.copysign(x);
    }
    f64::from_bits(round_atom_to_f64(&Erf { x }).bits)
}

/// `erf(x)` at f32.
pub fn erf(x: f32) -> f32 {
    if x.is_nan() {
        return f32::NAN;
    }
    if x == 0.0 {
        return x;
    }
    if (x as f64).abs() >= ERF_MAX_ARG {
        return 1.0f32.copysign(x);
    }
    f32::from_bits(round_atom_to_f32(&Erf { x: x as f64 }).bits as u32)
}

/// `lgamma(x)` at f64, correctly rounded, for `x` in `[2^-30, 2^30]` EXCEPT the exact zeros `1` and `2`
/// (which are `+0`); `None` elsewhere (negative arguments are [`lgamma_f64`]'s; the poles, `NaN`, infinities and
/// the huge range have no atom, and are not answered from libm).
pub fn lgamma_pos_f64(x: f64) -> Option<f64> {
    if x == 1.0 || x == 2.0 {
        return Some(0.0);
    }
    if !x.is_finite() || !(LGAMMA_MIN_ARG..=LGAMMA_MAX_ARG).contains(&x) {
        return None;
    }
    Some(f64::from_bits(round_atom_to_f64(&Lgamma { x }).bits))
}

/// `lgamma(x) = ln |Γ(x)|` at f64: [`lgamma_pos_f64`] for `x > 0`, and also the non-integer `x` in
/// `[-1024, -2^-30]`; `None` elsewhere (the negative poles have no atom; they are `+inf` by definition).
pub fn lgamma_f64(x: f64) -> Option<f64> {
    if x > 0.0 {
        return lgamma_pos_f64(x);
    }
    lgamma_in_domain(x).then(|| f64::from_bits(round_atom_to_f64(&Lgamma { x }).bits))
}

/// `lgamma(x)` at f32 (see [`lgamma_f64`] for the domain).
pub fn lgamma(x: f32) -> Option<f32> {
    if x > 0.0 {
        return lgamma_pos(x);
    }
    let xd = f64::from(x);
    lgamma_in_domain(xd).then(|| f32::from_bits(round_atom_to_f32(&Lgamma { x: xd }).bits as u32))
}

/// `lgamma(x)` at f32 (see [`lgamma_pos_f64`] for the domain).
pub fn lgamma_pos(x: f32) -> Option<f32> {
    if x == 1.0 || x == 2.0 {
        return Some(0.0);
    }
    let xd = f64::from(x);
    if !xd.is_finite() || !(LGAMMA_MIN_ARG..=LGAMMA_MAX_ARG).contains(&xd) {
        return None;
    }
    Some(f32::from_bits(round_atom_to_f32(&Lgamma { x: xd }).bits as u32))
}

/// `atan(x)` at f64, correctly rounded. `NaN → NaN`, `±0 → ±0`, `±Inf → ±π/2`.
pub fn atan_f64(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    if x == 0.0 {
        return x;
    }
    if x.is_infinite() {
        return std::f64::consts::FRAC_PI_2.copysign(x);
    }
    f64::from_bits(round_atom_to_f64(&Atan { x }).bits)
}

/// `atan(x)` at f32.
pub fn atan(x: f32) -> f32 {
    if x.is_nan() {
        return f32::NAN;
    }
    if x == 0.0 {
        return x;
    }
    if x.is_infinite() {
        return std::f32::consts::FRAC_PI_2.copysign(x);
    }
    f32::from_bits(round_atom_to_f32(&Atan { x: x as f64 }).bits as u32)
}

// ---- §6.18 complex family beyond the algebraic four (c32 / `c64` storage) ----
//
// The reference decompositions of §6.18, transcribed, with the ISO C99/C11 Annex G special-value
// rows that GOVERN over the naive decomposition on an infinite or NaN lane (§6.18-0013). Finite
// transcendental results are computed in f64 and rounded once (the ULP/tolerance class,
// §6.18-0014); every zero sign, branch endpoint and special value is exact (§6.18-0017).
// Rows the spec leaves with unspecified signs (`±0 ± i0`, `±∞ + iNaN`) take the positive sign.

/// `cmake(x, y)` — a raw-lane move (§6.18-0003): no arithmetic, so signed zero and NaN payload
/// of each lane survive.
pub fn cmake(x: f32, y: f32) -> C32 { [x, y] }

/// `cre(z)` — the real lane, offset 0 (§6.18-0003).
pub fn cre(z: C32) -> f32 { z[0] }

/// `cim(z)` — the imaginary lane, offset 1 (§6.18-0003).
pub fn cim(z: C32) -> f32 { z[1] }

/// Annex G recovery helper: `copysign(isinf(x) ? 1 : 0, x)`.
fn inf_to_one(x: f32) -> f32 {
    copysign(if x.is_infinite() { 1.0 } else { 0.0 }, x)
}

/// `cmul` — `(ac − bd) + (ad + bc)i` over the real atoms, plus the Annex G infinity recovery
/// on the trigger condition the spec states (§6.18-0005): recovery applies if and only if BOTH result
/// components are NaN AND at least one operand has an infinite lane. With only one NaN
/// component, or no infinite operand lane, the computed value stands.
pub fn cmul(z: C32, w: C32) -> C32 {
    let (a, b) = (z[0], z[1]);
    let (c, d) = (w[0], w[1]);
    let x = sub(mul(a, c), mul(b, d));
    let y = add(mul(a, d), mul(b, c));
    let z_inf = a.is_infinite() || b.is_infinite();
    let w_inf = c.is_infinite() || d.is_infinite();
    if !(x.is_nan() && y.is_nan()) || !(z_inf || w_inf) {
        return [x, y];
    }
    let (mut a, mut b, mut c, mut d) = (a, b, c, d);
    if z_inf {
        a = inf_to_one(a);
        b = inf_to_one(b);
        if c.is_nan() { c = copysign(0.0, c); }
        if d.is_nan() { d = copysign(0.0, d); }
    }
    if w_inf {
        c = inf_to_one(c);
        d = inf_to_one(d);
        if a.is_nan() { a = copysign(0.0, a); }
        if b.is_nan() { b = copysign(0.0, b); }
    }
    let inf = f32::INFINITY;
    [mul(inf, sub(mul(a, c), mul(b, d))), mul(inf, add(mul(a, d), mul(b, c)))]
}

/// `carg(z)` — `atan2(b, a)`, the principal argument in `[−π, +π]` (§6.18-0008); the IEEE ±0
/// quadrant conventions of `atan2` select the sign of a zero and the ±π endpoint.
pub fn carg(z: C32) -> f32 {
    (z[1] as f64).atan2(z[0] as f64) as f32
}

/// `cexp` — `exp(a)·(cos b + i·sin b)` for finite arguments; for an infinite or NaN lane the
/// Annex G `cexp` rows govern (§6.18-0009).
pub fn cexp(z: C32) -> C32 {
    let (a, b) = (z[0], z[1]);
    let nan = f32::NAN;
    let inf = f32::INFINITY;
    if a.is_finite() && b.is_finite() {
        let ea = exp(a);
        return [mul(ea, (b as f64).cos() as f32), mul(ea, (b as f64).sin() as f32)];
    }
    if b.is_infinite() {
        // cexp(x + i∞) = NaN + iNaN (finite x); cexp(+∞ + i∞) = ±∞ + iNaN;
        // cexp(−∞ + i∞) = ±0 ± i0; cexp(NaN + i∞) = NaN + iNaN.
        return if a.is_finite() { [nan, nan] } else if a == inf { [inf, nan] } else if a == -inf { [0.0, 0.0] } else { [nan, nan] };
    }
    if b.is_nan() {
        // cexp(x + iNaN) = NaN + iNaN (finite x); cexp(+∞ + iNaN) = ±∞ + iNaN;
        // cexp(−∞ + iNaN) = ±0 ± i0; cexp(NaN + iNaN) = NaN + iNaN.
        return if a == inf { [inf, nan] } else if a == -inf { [0.0, 0.0] } else { [nan, nan] };
    }
    // b is finite here and a is infinite or NaN.
    if a.is_nan() {
        // cexp(NaN + i0) = NaN + i0; cexp(NaN + iy) = NaN + iNaN (nonzero y).
        return if b == 0.0 { [nan, b] } else { [nan, nan] };
    }
    if a == inf {
        // cexp(+∞ + i0) = +∞ + i0; cexp(+∞ + iy) = +∞·(cos y + i·sin y).
        return if b == 0.0 {
            [inf, b]
        } else {
            [copysign(inf, (b as f64).cos() as f32), copysign(inf, (b as f64).sin() as f32)]
        };
    }
    // a == −∞: cexp(−∞ + iy) = +0·(cos y + i·sin y), the signs coming from cos y / sin y.
    [copysign(0.0, (b as f64).cos() as f32), copysign(0.0, (b as f64).sin() as f32)]
}

/// `clog` — `cmake(log(cabs z), carg z)`, the principal logarithm (§6.18-0010), with the Annex G
/// rows governing on an infinite or NaN lane and at the origin.
pub fn clog(z: C32) -> C32 {
    let (a, b) = (z[0], z[1]);
    let nan = f32::NAN;
    if a.is_infinite() || b.is_infinite() {
        // +∞ real part; the imaginary part is atan2 (π/2, π, 0, 3π/4, π/4 by the IEEE table)
        // unless a lane is NaN, which makes it NaN.
        let im = if a.is_nan() || b.is_nan() { nan } else { carg(z) };
        return [f32::INFINITY, im];
    }
    if a.is_nan() || b.is_nan() {
        return [nan, nan];
    }
    if a == 0.0 && b == 0.0 {
        // clog(−0 + i0) = −∞ + iπ; clog(+0 + i0) = −∞ + i0 (and ±π / ±0 by the sign of b).
        return [f32::NEG_INFINITY, carg(z)];
    }
    [(((a as f64).hypot(b as f64)).ln()) as f32, carg(z)]
}

/// `csqrt` — the principal square root (§6.18-0011): `m = cabs z`,
/// `cmake(sqrt((m + a)/2), copysign(1, b)·sqrt((m − a)/2))` for finite arguments, with the
/// Annex G rows governing on an infinite or NaN lane and at ±0 + i0.
pub fn csqrt(z: C32) -> C32 {
    let (a, b) = (z[0], z[1]);
    let nan = f32::NAN;
    let inf = f32::INFINITY;
    if b.is_infinite() {
        return [inf, b]; // csqrt(x + i∞) = +∞ + i∞, any x including ±∞ and NaN
    }
    if b.is_nan() {
        return if a == inf { [inf, nan] } else if a == -inf { [nan, inf] } else { [nan, nan] };
    }
    if a.is_nan() {
        return [nan, nan];
    }
    if a.is_infinite() {
        return if a < 0.0 { [0.0, copysign(inf, b)] } else { [inf, copysign(0.0, b)] };
    }
    if a == 0.0 && b == 0.0 {
        return [0.0, b];
    }
    let m = (a as f64).hypot(b as f64);
    let re = ((m + a as f64) / 2.0).sqrt() as f32;
    let im = copysign(1.0, b) * (((m - a as f64) / 2.0).sqrt() as f32);
    [re, im]
}

/// `cpow(z, w)` — the principal `cexp(cmul(w, clog z))` (§6.18-0012), composed from the GOVERNED
/// `clog`, `cmul` and `cexp` so non-finite and zero inputs are fully determined; `cpow(z, 0)` is
/// `1 + 0i` for every `z`, NaN included.
pub fn cpow(z: C32, w: C32) -> C32 {
    if w[0] == 0.0 && w[1] == 0.0 {
        return [1.0, 0.0];
    }
    cexp(cmul(w, clog(z)))
}

/// The closed KISS-Ops operand-role set (KISS-OPS-6.11-0030), spelled as Ops spells it.
pub const OPERAND_ROLES: [&str; 4] = ["data", "cond", "index", "address"];
