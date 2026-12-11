// SPDX-License-Identifier: MIT OR Apache-2.0
//! KISS-Ops clauses whose UNBACKED notes said conformance/ had no subject, after one had been added:
//! the `Source` const codec (§6.12-0002), the reference mantissa rounding (§6.17-0006), the
//! `gather` OpAttrs reader (§6.11-0009) and the reference constant table (§6.12-0003).

use kiss_conformance::fidelity::round_mantissa_rne;
use kiss_conformance::grammar::{decode, encode, Node, ParsedNode, Region, SourceLeaf};
use kiss_conformance::hp::{consts, round_to_f32, round_to_f64, BigFloat, Evaluated};
use kiss_conformance::opattrs::{decode_gather, Decline, IndexDtype};

/// Encode `add(Bind(0), const)` and return the const the reader hands back.
fn read_back(dtype: &str, bits: &[u8]) -> SourceLeaf {
    let leaf = SourceLeaf::Const { dtype: dtype.into(), bits: bits.to_vec() };
    let region = Region::new(1, "1", "1", Node::op("add", vec![Node::Bind(0), Node::Source(leaf)]));
    let parsed = decode(&encode(&region).unwrap()).unwrap();
    parsed
        .nodes
        .iter()
        .find_map(|n| match n {
            ParsedNode::Source(s) => Some(s.clone()),
            _ => None,
        })
        .expect("the region carries a Source node")
}

/// KISS-OPS-6.12-0002: a reader returns a const's dtype and bits unchanged. Catches a codec that
/// quiets a signaling NaN, drops a NaN payload, flushes a subnormal or loses the sign of a zero.
// Backs[enforced]: KISS-OPS-6.12-0002 [exact-bits, reader-returns-dtype]
#[test]
fn test_ops_const_leaf_bits() {
    // f32: quiet NaN with payload, signaling NaN, both infinities, both zeros, both subnormal ends.
    let f32_bits: [u32; 8] = [
        0x7FC0_0001, 0x7F80_0001, 0x7F80_0000, 0xFF80_0000, 0x0000_0000, 0x8000_0000, 0x0000_0001, 0x807F_FFFF,
    ];
    for bits in f32_bits {
        let b = bits.to_le_bytes();
        let want = SourceLeaf::Const { dtype: "f32".into(), bits: b.to_vec() };
        assert_eq!(read_back("f32", &b), want, "KISS-OPS-6.12-0002: f32 {bits:#010x}");
    }
    // bf16 and f64 signaling NaNs: the rule is per dtype, not an f32 special case.
    for (dtype, b) in [
        ("bf16", 0x7F81u16.to_le_bytes().to_vec()),
        ("f64", 0x7FF0_0000_0000_0001u64.to_le_bytes().to_vec()),
    ] {
        let want = SourceLeaf::Const { dtype: dtype.into(), bits: b.clone() };
        assert_eq!(read_back(dtype, &b), want, "KISS-OPS-6.12-0002: {dtype}");
    }
}

/// KISS-OPS-6.17-0006: the reference rounding is a true round to nearest, ties to even, that carries
/// into the exponent. Catches a reference that truncates or rounds ties away from zero.
// Backs[enforced]: KISS-OPS-6.17-0006 [bit-stable-unrounded, rne, carry]
#[test]
fn test_ops_math_precision_input_rounding() {
    let round = |bits: u32, n: u32| round_mantissa_rne(f32::from_bits(bits), n).to_bits();
    // TF32 keeps 10 mantissa bits, so 13 are dropped: bit 13 is the last kept, bit 12 is the half.
    for (input, want) in [
        (0x3F80_0FFF, 0x3F80_0000), // below half: down
        (0x3F80_1001, 0x3F80_2000), // above half: up (truncation gives 0x3F80_0000)
        (0x3F80_1000, 0x3F80_0000), // tie, even below: down
        (0x3F80_3000, 0x3F80_4000), // tie, odd below: up
        (0x3FFF_FFFF, 0x4000_0000), // all ones: carry into the exponent
        (0xBFFF_FFFF, 0xC000_0000), // the same, negative
    ] {
        assert_eq!(round(input, 10), want, "KISS-OPS-6.17-0006: {input:#010x}");
    }
    // bit-stable: the full 23-bit storage mantissa is not rounded.
    for bits in [0x3F80_0001, 0x3FFF_FFFF, 0x0000_0001] {
        assert_eq!(round(bits, 23), bits, "KISS-OPS-6.17-0006: bit-stable {bits:#010x}");
    }
}

/// KISS-OPS-6.11-0009, `gather` only: the reader admits exactly the three index dtype ordinals and
/// declines every other byte with a typed decline. The other four index ops have no reader here.
// Backs[enforced]: KISS-OPS-6.11-0009 [gather-set]
#[test]
fn test_ops_index_dtype_set() {
    for ordinal in 0..=u8::MAX {
        let got = decode_gather(&[0, 1, 1, ordinal]).map(|(_, _, _, dtype)| dtype);
        let want = match ordinal {
            1 => Ok(IndexDtype::U32),
            2 => Ok(IndexDtype::I32),
            3 => Ok(IndexDtype::I64),
            _ => Err(Decline::ReservedZeroOrdinal { field: "index_dtype" }),
        };
        assert_eq!(got, want, "KISS-OPS-6.11-0009: index_dtype byte {ordinal}");
    }
}

/// KISS-OPS-6.12-0003, the three names the reference constant table carries: each rounds to the
/// nearest f32 and f64. `ln2` and `pi/2` round UP in f32, so a truncating reference fails.
/// `ln10`, `sqrt(2/pi)` and `0.044715` have no table entry here.
// Backs[enforced]: KISS-OPS-6.12-0003 [ln2-sqrt2-pi-over-2]
#[test]
fn test_ops_named_constant_bits() {
    let check = |name: &str, (val, err_ulps): (BigFloat<8>, u128), f32_bits: u64, f64_value: f64| {
        let ev = Evaluated { val, err_ulps };
        let (single, double) = (round_to_f32(&ev), round_to_f64(&ev));
        assert!(single.decided && double.decided, "KISS-OPS-6.12-0003: {name} rounding undecided");
        assert_eq!(single.bits, f32_bits, "KISS-OPS-6.12-0003: {name} f32");
        assert_eq!(double.bits, f64_value.to_bits(), "KISS-OPS-6.12-0003: {name} f64");
    };
    check("ln2", consts::ln2(), 0x3F31_7218, std::f64::consts::LN_2);
    check("sqrt2", consts::sqrt2(), 0x3FB5_04F3, std::f64::consts::SQRT_2);
    check("pi/2", consts::pi_over_2(), 0x3FC9_0FDB, std::f64::consts::FRAC_PI_2);
}
