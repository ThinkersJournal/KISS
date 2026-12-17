// SPDX-License-Identifier: MIT OR Apache-2.0
//! KISS-CLASSIFY-6.3-0004, -0009, -0010: the operand's `extents` are capacities in 64-bit element units, the
//! `quant` record carries `family`, `sub_byte_bits` and `scale_placement` for binding without keying them, and the
//! `symbolic_extent` record flags a dynamic live length without touching what the key spells.
//!
//! Every assertion is made on a DERIVED token (`derive_structure_key`), so a deriver that let a record reach the
//! key, or keyed a live length, would fail here; the expected tokens are compared against each other, never
//! against a string the deriver produced for the same input.

use kiss_conformance::derive::{
    derive_structure_key, AxisRef, CellOperand, ContractionRoles, DerivationCell, QuantCarried, SymbolicExtent, SymbolicKind,
};
use kiss_conformance::structure_key::{
    DequantForm, MathFidelity, OperandUse::{Input, Output},
};

fn dense(usage: kiss_conformance::structure_key::OperandUse, dtype: &'static str, extents: &[i64]) -> CellOperand {
    let mut strides = vec![1i64; extents.len()];
    for i in (0..extents.len().saturating_sub(1)).rev() {
        strides[i] = strides[i + 1] * extents[i + 1].max(1);
    }
    CellOperand {
        usage,
        dtype,
        extents: extents.to_vec(),
        strides,
        alignment: 256,
        dequant: None,
        block_shape: vec![],
        quant_carried: None,
        symbolic_extent: None,
    }
}

fn token(c: &DerivationCell) -> String {
    derive_structure_key(c).expect("derives").to_token()
}

fn pointwise(extent: i64, mark: impl FnOnce(&mut CellOperand)) -> DerivationCell {
    let mut a = dense(Input, "f32", &[extent]);
    mark(&mut a);
    DerivationCell {
        target: "cuda:sm89",
        operands: vec![a, dense(Output, "f32", &[extent])],
        index_operand: None,
        reduced_axes: vec![],
        accumulator: None,
        math_fidelity: MathFidelity::Stable,
        contraction: None,
        vec_cap_bytes: None,
    }
}

/// `[bf16 activation, i4 weight (+ quant record), f8e8m0 scale] -> bf16`, the weight's scale designated.
fn quantized(mark: impl FnOnce(&mut CellOperand)) -> DerivationCell {
    let mut w = dense(Input, "i4", &[4096, 4096]);
    w.dequant = Some(DequantForm::Linear);
    w.block_shape = vec![1, 32];
    w.quant_carried = Some(QuantCarried { family: "mx".into(), sub_byte_bits: 4, scale_placement: "adjacent".into() });
    mark(&mut w);
    DerivationCell {
        target: "cuda:sm89",
        operands: vec![dense(Input, "bf16", &[8, 4096]), w, dense(Input, "f8e8m0", &[4096, 128]), dense(Output, "bf16", &[8, 4096])],
        index_operand: None,
        reduced_axes: vec![],
        accumulator: None,
        math_fidelity: MathFidelity::Stable,
        contraction: Some(ContractionRoles {
            m: AxisRef { operand: 0, axis: 0 },
            n: AxisRef { operand: 1, axis: 1 },
            k: AxisRef { operand: 0, axis: 1 },
            k_more: vec![],
            batch: vec![],
            weight: 1,
            scale: Some(2),
        }),
        vec_cap_bytes: None,
    }
}

// Backs[enforced]: KISS-CLASSIFY-6.3-0004 — `extents` are 64-bit element counts and the stored value of a symbolic
// axis is its CAPACITY: a capacity of 2^31 + 1 or more spells `ix64`, one of 2^31 or less spells `ix32`, with or without the
// symbolic record, so the key follows the capacity and never a live length (which the cell cannot even express).
#[test]
fn test_classify_extent_is_capacity() {
    let ix = |t: &str| t.split('|').nth(4).expect("index_width field").to_string();
    // the index width keys the maximum touched offset, `capacity - 1` for a unit-stride axis (§6.5-0011), and the
    // boundary is exclusive: an offset of exactly 2^31 is ix64.
    let below = 1i64 << 31; // max offset 2^31 - 1: ix32
    let at = (1i64 << 31) + 1; // max offset 2^31: ix64
    let sym = |cap: i64| pointwise(cap, |o| o.symbolic_extent = SymbolicExtent::new(0, SymbolicKind::Range, 1));
    assert_eq!(ix(&token(&sym(below))), "ix32");
    assert_eq!(ix(&token(&sym(at))), "ix64", "the capacity keys the index width");
    // the symbolic record changes nothing about a capacity above 2^32 either: extents are 64-bit values.
    let huge = 1i64 << 40;
    assert_eq!(token(&sym(huge)), token(&pointwise(huge, |_| {})));
    assert_eq!(ix(&token(&sym(huge))), "ix64");
    // positive control: a different capacity is a different key, so the comparison above can fail.
    assert_ne!(token(&sym(below)), token(&sym(at)));
}

// Backs[enforced]: KISS-CLASSIFY-6.3-0010 — the record is exactly `{axis < rank, kind}` with `kind` an uninterpreted
// tag drawn from {scalar, range, affine}; it flags the live length as dynamic and MUST NOT change how strides or the
// index width are keyed, so a cell with the record derives byte-for-byte the key of the same cell without it, for
// every kind.
#[test]
fn test_classify_symbolic_extent_flags_live_length() {
    // the three tags and nothing else; an unknown spelling is not a kind.
    for (t, k) in [("scalar", SymbolicKind::Scalar), ("range", SymbolicKind::Range), ("affine", SymbolicKind::Affine)] {
        assert_eq!(SymbolicKind::from_token(t), Some(k));
    }
    for bad in ["", "Scalar", "interval", "affine ", "min_max"] {
        assert_eq!(SymbolicKind::from_token(bad), None, "{bad:?}");
    }
    // `axis` must be < rank.
    assert!(SymbolicExtent::new(0, SymbolicKind::Scalar, 1).is_some());
    assert!(SymbolicExtent::new(2, SymbolicKind::Scalar, 3).is_some());
    assert!(SymbolicExtent::new(1, SymbolicKind::Scalar, 1).is_none(), "axis == rank is out of range");
    assert!(SymbolicExtent::new(255, SymbolicKind::Affine, 4).is_none());
    assert!(SymbolicExtent::new(0, SymbolicKind::Range, 0).is_none(), "a rank-0 operand has no axis to flag");

    // the key does not see the record: same capacity, with and without, for every kind.
    let plain = token(&pointwise(4096, |_| {}));
    for k in [SymbolicKind::Scalar, SymbolicKind::Range, SymbolicKind::Affine] {
        let with = token(&pointwise(4096, |o| o.symbolic_extent = SymbolicExtent::new(0, k, 1)));
        assert_eq!(with, plain, "{k:?}: the symbolic fact must not reach the key");
    }
    // ... while the capacity does (positive control, so the equality above is not a constant).
    assert_ne!(token(&pointwise((1 << 31) + 1, |o| o.symbolic_extent = SymbolicExtent::new(0, SymbolicKind::Scalar, 1))), plain);
}

// Backs[enforced]: KISS-CLASSIFY-6.3-0009 — from the Draft prose as amended 2026-12-17: `family`, `sub_byte_bits` and
// `scale_placement` are carried and never keyed; `dequant_form` is keyed; `block_shape` reaches the key only as the
// PRODUCT of its entries (the block length, 6.6-0022a), never as an individual entry.
#[test]
fn test_classify_quant_carried_not_keyed() {
    let base = token(&quantized(|_| {}));
    // carried, not keyed: each opaque field varied alone leaves the key byte-identical.
    let carried = |f: fn(&mut QuantCarried)| {
        token(&quantized(|w| f(w.quant_carried.as_mut().expect("carried"))))
    };
    assert_eq!(carried(|q| q.family = "nf4".into()), base, "family");
    assert_eq!(carried(|q| q.sub_byte_bits = 2), base, "sub_byte_bits");
    assert_eq!(carried(|q| q.scale_placement = "interleaved".into()), base, "scale_placement");
    // keyed: dequant_form is the one field the key reads (positive control for the three equalities above).
    assert_ne!(token(&quantized(|w| w.dequant = Some(DequantForm::Codebook))), base, "dequant_form");
    // block_shape: the product is keyed ...
    assert_ne!(token(&quantized(|w| w.block_shape = vec![1, 16])), base, "product 16 vs 32");
    // ... and no individual entry is: [1, 32], [32, 1] and [2, 16] are all a 32-element block.
    assert_eq!(token(&quantized(|w| w.block_shape = vec![32, 1])), base, "entry order is not keyed");
    assert_eq!(token(&quantized(|w| w.block_shape = vec![2, 16])), base, "individual entries are not keyed");
}
