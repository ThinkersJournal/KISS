// SPDX-License-Identifier: MIT OR Apache-2.0
//! R3.5b: the `lgamma` atom's `err_ulps` is SOUND for `x > 0` and negative non-integers, and its value matches an independent reference.
//!
//! Same shape as `hp_erf.rs` (a bound check, not a tightness claim). The references are 256-bit RNE
//! roundings of `ln Γ(x)` from SPOUGE's formula (`a = 170`, 420-digit decimal, `π` from Machin), which
//! shares nothing with the atom's method (the Stirling series with Bernoulli coefficients and a recurrence
//! shift). Control: the generator checks that `lgamma(1/2) - ln(π)/2` is below `1e-230` before it emits
//! anything. The lineage is ONE author, two methods.

use kiss_conformance::hp::{Atom, BigFloat, FpClass, Lgamma};

type Ref = (f64, bool, i32, [u64; 4]); // (x, sign, ebin, 256-bit RNE mantissa MSW-first)

/// A bound at or above this is a saturated/overflowed bound (vacuously true), not a real one.
const SANITY_CEILING: u128 = 1 << 100;

const LGAMMA_CASES: &[Ref] = &[
    (0.001, false, 2, [0xDD079C038B0D6280, 0x76040438A42BCBF2, 0x9228F423A14001F3, 0xA4274EF6BF6767BA]),
    (0.25, false, 0, [0xA4DDEC0E0B77D8F1, 0x8B89AD5C80E01646, 0x73F1FCB55E7F0F92, 0xC761C7FAEFFD43D8]),
    (0.5, false, -1, [0x928682473D0DE85E, 0xAFCAB635421FA4CC, 0x2F36EDF9D9F93037, 0x19C0176577D49847]),
    (1.5, true, -4, [0xF75CAD84A60C8A68, 0xD0C7EB160E9A8F18, 0x8DE2A964C4FC2FB3, 0x8267FFB09EB30F26]),
    (2.5, false, -2, [0x91C1F404D33F3CFB, 0x8039B8B47EEA6846, 0xD6C9550D5950A398, 0x867BAF31638FB2F8]),
    (3.0, false, -1, [0xB17217F7D1CF79AB, 0xC9E3B39803F2F6AF, 0x40F343267298B62D, 0x8A0D175B8BAAFA2C]),
    (4.5, false, 1, [0x9D0A051D311E55C7, 0x40986C43D941163F, 0xDFC018D7C33C94DE, 0x18A51592E25F98BF]),
    (10.0, false, 3, [0xCCD4490D3FBE7A58, 0x3EBAC5A615E07C3D, 0xC547A2099472AA10, 0x6F02C0C9405DE2B4]),
    (47.5, false, 7, [0x86DFFF4CB015C9AA, 0xBF9150D83E12FFC0, 0x12DE4DDE0CD63B18, 0xFAC55129A3A989BE]),
    (48.0, false, 7, [0x88CD7F3B13135BED, 0x7E86B4F3968AFAE4, 0x00C724B8E671FF2A, 0xA29BC45956670433]),
    (100.0, false, 8, [0xB3912DA43CA3102D, 0x07BACDCF02233FA6, 0xBD52C1D4A29F939C, 0xD59DD86D5946F111]),
    (1000.0, false, 12, [0xB889C36D3E55B38D, 0x3C7F5C9ED669873A, 0x720CBD569530ACDC, 0xEFEB9490F096BBA1]),
    // x < 0: references by the REFLECTION formula (mpmath, 1500 bits), not the atom's recurrence shift.
    // -2.5 and -2.75 sit near zeros of lgamma (heavy cancellation).
    (-0.001, false, 2, [0xDD1111089303F0C2, 0x3B7EB33586EC6AF6, 0x8190870F6E6EF8C2, 0x536FF291E7326B3A]),
    (-0.5, false, 0, [0xA1FC4D1F876EB105, 0x3CD734E6A3094DBD, 0xB81518902648F332, 0x51E6976081BFC93A]),
    (-1.0009765625, false, 2, [0xDDCB3EBE28751383, 0x8321E6FBECF7AF34, 0xA2F549127BECA778, 0xF9B80B21A01450B2]),
    (-1.5, false, -1, [0xDC2C0A8C107C323F, 0x9F78901044CA1574, 0xF309316D074A0EA1, 0xF04257323DE15712]),
    (-2.5, true, -5, [0xE65FCFAF6878AC47, 0x61B616DBE9C25D01, 0x54FFC2D7CFC693D0, 0xABBF41EB2896A603]),
    (-2.75, false, -8, [0x930F3692867B1A56, 0x11B947F83A51A396, 0xD3467001839D4345, 0x7F73820AA3C0EA4E]),
    (-3.5, true, 0, [0xA78D87F3252EC32F, 0xD1662252706287B3, 0x904943B5AC7FF985, 0x178A13C04CEA9937]),
    (-10.5, true, 3, [0xF25B38682CBB4E36, 0x6D49D0EE55C522F2, 0x5F50EA490BDDF20C, 0x7F1BDE8BE57437E1]),
    (-47.5, true, 7, [0x89974B1069391725, 0x4656A23FBFE43A02, 0x796162AFA36EE5EF, 0x5375B0A26EB21F61]),
    (-100.25, true, 8, [0xB5B35173CBD9A299, 0x9B7D50A4D893A0EB, 0x0E0A1823EFC39C48, 0x7A363DFF85F2C870]),
    (-1000.5, true, 12, [0xB8D3806971726970, 0xB69D7CE06485A25C, 0x4AEFA5E55AAF3D9B, 0xADE541BB9FD92285]),
];

fn low_u128(d: &[u64; 4]) -> u128 {
    assert!(d[0] == 0 && d[1] == 0, "distance exceeds 2^128 ULPs: bound grossly violated");
    ((d[2] as u128) << 64) | (d[3] as u128)
}

// harness-internal: unit test of the hp high-precision float library the oracle is built on; verifies no clause
#[test]
fn lgamma_err_ulps_is_sound_and_the_value_matches_the_spouge_reference() {
    for &(x, sign, ebin, refm) in LGAMMA_CASES {
        let ev = Lgamma { x }.eval::<4>();
        assert_eq!(ev.val.sign, sign, "lgamma({x}): sign");
        assert_eq!(ev.val.ebin(), ebin, "lgamma({x}): ebin");
        let reference = BigFloat::<4>::from_limbs_ebin(sign, ebin, refm, FpClass::Normal);
        let d = ev.val.abs_diff_limbs(&reference);
        let du = low_u128(&d);
        assert!(
            du <= ev.err_ulps.saturating_add(1),
            "lgamma({x}): UNSOUND, d={du} > err_ulps={}+1 (the bound under-states the true error)",
            ev.err_ulps
        );
        assert!(ev.err_ulps < SANITY_CEILING, "lgamma({x}): err_ulps={} is vacuously large", ev.err_ulps);
        if du > 0 {
            assert!(BigFloat::<4>::dist_gt_err(&d, du - 1), "lgamma({x}): comparator control failed");
        }
        eprintln!("lgamma({x}): d={du} err_ulps={}", ev.err_ulps);
    }
}

/// The first three Stirling coefficients are exactly `1/12`, `-1/360`, `1/1260` (to the 2 ULP of the
/// product's rounding), a check on the table that does not go through any lgamma value.
// harness-internal: unit test of the hp high-precision float library the oracle is built on; verifies no clause
#[test]
fn stirling_coefficient_anchors() {
    use kiss_conformance::hp::consts::STIRLING;
    for (k, den, neg) in [(1usize, 12i64, false), (2, 360, true), (3, 1260, false)] {
        let (n, ebin, limbs) = STIRLING[k - 1];
        assert_eq!(n, neg, "c_{k} sign");
        let c = BigFloat::<4>::from_limbs_ebin(n, ebin, limbs, FpClass::Normal);
        let (prod, _) = c.mul_small_int(den);
        let one = if neg { BigFloat::<4>::one().neg() } else { BigFloat::<4>::one() };
        // The product sits one binade below 1 when the floor-rounded coefficient is a hair under 1/den, so
        // subtract instead of comparing limbs: the difference must be below 2^-240 (relative error 2^-255 times den).
        let (diff, _) = prod.sub(&one);
        assert!(diff.is_zero() || diff.ebin() <= -240, "c_{k}·{den} is not 1: difference has ebin {}", diff.ebin());
    }
}

/// The 256-bit and 512-bit evaluations agree within the sum of their bounds (both sit on the table's
/// accuracy floor, so this checks consistency, not that the wider one is better).
// harness-internal: unit test of the hp high-precision float library the oracle is built on; verifies no clause
#[test]
fn lgamma_widths_agree_within_the_bounds() {
    for &(x, ..) in LGAMMA_CASES {
        let a = Lgamma { x }.eval::<4>();
        let b = Lgamma { x }.eval::<8>();
        let (narrow, _) = b.val.narrow::<4>();
        let d = low_u128(&a.val.abs_diff_limbs(&narrow));
        assert!(d <= a.err_ulps.saturating_add(b.err_ulps).saturating_add(2), "lgamma({x}): widths disagree, d={d}");
    }
}

// harness-internal: unit test of the hp high-precision float library the oracle is built on; verifies no clause
#[test]
#[should_panic(expected = "Lgamma atom domain")]
fn lgamma_atom_refuses_a_negative_integer() {
    let _ = Lgamma { x: -2.0 }.eval::<4>();
}
