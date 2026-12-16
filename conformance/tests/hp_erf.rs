// SPDX-License-Identifier: MIT OR Apache-2.0
//! R3.5a — the `erf` atom's `err_ulps` is SOUND, and its value matches an independent reference.
//!
//! Same shape as `hp_err_ulps_soundness.rs` (a bound check, not a tightness claim), with its own
//! sanity ceiling: the Maclaurin sum cancels by about `e^(x^2)` (2^52 near `|x| = 6`), so the bound is
//! legitimately larger than the other atoms' 2^16, and that is the point of charging each term at its
//! own size. A saturated bound is still caught (it is `u128::MAX`, far above the ceiling).
//!
//! The references are 256-bit RNE roundings of erf computed in 140-digit decimal by a DIFFERENT
//! method from the atom (Kummer's transform `erf(x) = 2/sqrt(pi) e^(-x^2) sum 2^n x^(2n+1)/(2n+1)!!`,
//! every term positive, with pi from Machin's formula, not `math::PI`), the same approach the `atan`
//! references already use. Control: the generator asserts `erf(0.5) = 0.52049987781304653768274665389...`
//! before it emits anything. The lineage is ONE author, two methods (series cancelling vs positive).

use kiss_conformance::hp::{Atom, BigFloat, Erf, FpClass};

type Ref = (f64, bool, i32, [u64; 4]); // (x, sign, ebin, 256-bit RNE mantissa MSW-first)

/// A bound at or above this is a saturated/overflowed bound (vacuously true), not a real one.
const SANITY_CEILING: u128 = 1 << 80;

const ERF_CASES: &[Ref] = &[
    (0.1, false, -4, [0xE652F5127D99A088, 0x9647D66E0CDCD3CD, 0x8340267A92E849E7, 0xEA95DAFED4A57E06]),
    (0.5, false, -1, [0x853F7AE0C76E915E, 0x809F1A31A27A94C2, 0x0856DEC4EE57393C, 0x37D35784C6D9AE18]),
    (1.0, false, -1, [0xD7BB3D3A08445636, 0x80887EDD869379D3, 0x218C3E945E08F53A, 0xD5BABD0702C11A75]),
    (2.0, false, -1, [0xFECD70A13CAF1997, 0x2801904B9A33EEF4, 0x0BEE157743721D8B, 0x8D46BF9B6F150D2F]),
    (3.0, false, -1, [0xFFFE8D6209AFCBDD, 0x5F43D9AD9DEB2F5B, 0xB9367A084AA6E811, 0x2DA9882EAB017CF2]),
    (5.0, false, -1, [0xFFFFFFFFFE4F3E58, 0xA6088C76CA15A215, 0x71E855BFE5F8081F, 0x0B1431F4931F9C2C]),
    (5.9, false, -1, [0xFFFFFFFFFFFFFAD1, 0x9A7F972F109E1F0D, 0xFCD84491F85E303F, 0x7BF72998A6344304]),
    (5.99, false, -1, [0xFFFFFFFFFFFFFE3F, 0xBC585E41FF0DFFB8, 0x349C8DE70D4E173B, 0x6ACAB9663494A455]),
    (-0.75, true, -1, [0xB60E4BACE872FB62, 0x865E59788AA6CEE2, 0x9A94F91421FC61AF, 0x831A815181C2344A]),
    (1e-09, false, -30, [0x9B154FFE3086E75F, 0x1189CCC3A437C635, 0xF8986D151234BEBB, 0xDA8B8314DB8182DA]),
    (1e-300, false, -997, [0xC1736CC388E9CF47, 0x39147768254CF9DF, 0x9533AE3B318A2E4B, 0x6BA7ABD774EBDFAC]),
    (0.0625, false, -4, [0x903EA4074832C298, 0x6B8866C540FEB590, 0x1D2980A93EDDB9D3, 0x27A89668303AF20B]),
];

fn low_u128(d: &[u64; 4]) -> u128 {
    assert!(d[0] == 0 && d[1] == 0, "distance exceeds 2^128 ULPs: bound grossly violated");
    ((d[2] as u128) << 64) | (d[3] as u128)
}

fn check(r: &Ref, val: &BigFloat<4>, err_ulps: u128) {
    let (x, sign, ebin, refm) = *r;
    assert_eq!(val.sign, sign, "erf({x}): sign");
    assert_eq!(val.ebin(), ebin, "erf({x}): ebin (value or reference on the wrong side of a power of 2)");
    let reference = BigFloat::<4>::from_limbs_ebin(sign, ebin, refm, FpClass::Normal);
    let d = val.abs_diff_limbs(&reference);
    let du = low_u128(&d);
    assert!(
        du <= err_ulps.saturating_add(1),
        "erf({x}): UNSOUND, d={du} > err_ulps={err_ulps}+1 (the bound under-states the true error)"
    );
    assert!(err_ulps < SANITY_CEILING, "erf({x}): err_ulps={err_ulps} is vacuously large");
    if du > 0 {
        assert!(BigFloat::<4>::dist_gt_err(&d, du - 1), "erf({x}): comparator control failed");
    }
    eprintln!("erf({x}): d={du} err_ulps={err_ulps}");
}

// harness-internal: unit test of the hp high-precision float library the oracle is built on; verifies no clause
#[test]
fn erf_err_ulps_is_sound_and_the_value_matches_the_decimal_reference() {
    for r in ERF_CASES {
        let ev = Erf { x: r.0 }.eval::<4>();
        check(r, &ev.val, ev.err_ulps);
    }
}

/// The bound must GROW with the cancellation: erf(5.9) sums terms near 2^52 times the result, so its
/// bound at 256 bits must exceed erf(0.5)'s by many orders. A flat bound would mean the term
/// errors are not being charged at the term's size.
// harness-internal: unit test of the hp high-precision float library the oracle is built on; verifies no clause
#[test]
fn erf_bound_charges_cancellation() {
    let small = Erf { x: 0.5 }.eval::<4>().err_ulps;
    let large = Erf { x: 5.9 }.eval::<4>().err_ulps;
    assert!(large > small.saturating_mul(1 << 20), "bound did not grow with cancellation: {small} vs {large}");
}

/// Width consistency: the 256-bit and 1024-bit evaluations agree within the 256-bit bound.
// harness-internal: unit test of the hp high-precision float library the oracle is built on; verifies no clause
#[test]
fn erf_widths_agree_within_the_bound() {
    for r in ERF_CASES {
        let a = Erf { x: r.0 }.eval::<4>();
        let b = Erf { x: r.0 }.eval::<16>();
        let (narrow, _) = b.val.narrow::<4>();
        let d = low_u128(&a.val.abs_diff_limbs(&narrow));
        assert!(d <= a.err_ulps.saturating_add(b.err_ulps).saturating_add(2), "erf({}): widths disagree, d={d}", r.0);
    }
}

// harness-internal: unit test of the hp high-precision float library the oracle is built on; verifies no clause
#[test]
#[should_panic(expected = "Erf atom domain")]
fn erf_atom_refuses_the_saturated_range() {
    let _ = Erf { x: 6.0 }.eval::<4>();
}
