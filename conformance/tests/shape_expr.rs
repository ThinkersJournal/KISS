// SPDX-License-Identifier: MIT OR Apache-2.0
//! KISS-Conform suite for the KISS-Ops **shape-expression vocabulary** and the
//! shape-side oracle (Ops §6.20), plus the KISS-Contract shape-consistency tie
//! (Contract §6.4-0011). Exercises three KISS-Conform modalities over the
//! exact-byte tier: golden byte-vectors (§6.4), typed-decline vectors (§6.7),
//! and reference-evaluator behaviour. Each test cites its pinning clause.

use kiss_conformance::assert_golden;
use kiss_conformance::shape_expr::*;

// ---- §6.20-0005 canonical serialization (golden byte-vectors) ----------------

// Proven: KISS-OPS-6.20-0005 (subject: impl; ref: PROVEN_BATCH2.md)
#[test]
fn test_shape_expr_serialization_golden() {
    // KISS-OPS-6.20-0005: one-byte tag (0 reserved), fixed-width LE fields,
    // u16-LE length-prefixed children — the §6.19 canonical discipline.
    // SameAs(operand=0): tag 0x01, operand 0x00.
    assert_golden("KISS-OPS-6.20-0005", "same_as_0",
        &ShapeExpr::SameAs { operand: 0 }.encode(), "01 00");
    // Extent(operand=0, axis=last): tag 0x02, operand 0x00, axis 0xFF (the `last`
    // sentinel; concrete axes are 0..MAX_RANK-1, so 0xFF is unambiguously last).
    assert_golden("KISS-OPS-6.20-0005", "extent_0_last",
        &Dim::Extent { operand: 0, axis: LAST }.encode(), "02 00 FF");
    // Const(2): tag 0x03, i64 LE.
    assert_golden("KISS-OPS-6.20-0005", "const_2",
        &Dim::Const(2).encode(), "03 02 00 00 00 00 00 00 00");
    // Param(field=0): tag 0x04, field 0x00.
    assert_golden("KISS-OPS-6.20-0005", "param_0",
        &Dim::Param(0).encode(), "04 00");
    // Div(Extent(0,last), Const(2)) — the rope-half dim: tag 0x08, then each child
    // as u16-LE byte-length + child blob. child1 = 02 00 FF (len 3), child2 =
    // 03 02.. (len 9).
    let half = Dim::Div(
        Box::new(Dim::Extent { operand: 0, axis: LAST }),
        Box::new(Dim::Const(2)),
    );
    assert_golden("KISS-OPS-6.20-0005", "rope_half_div",
        &half.encode(),
        "08 03 00 02 00 FF 09 00 03 02 00 00 00 00 00 00 00");

    // The remaining ARITHMETIC tags. Div above already demonstrates the nested
    // u16-LE length-prefix discipline, so Add/Sub/Mul add no new SHAPE -- what they
    // add is their TAG BYTE, which nothing pinned (#422): all three could be changed
    // to any other value with zero tests red anywhere in the repository. On a
    // byte-deterministic freeze surface that is silent wire divergence, not a red
    // anyone interprets -- a producer and a consumer either side of the change
    // disagree about what an `Add` node is and both stay internally consistent.
    //
    // ⚠️ THESE BYTES ARE DERIVED FROM THE CLAUSE, NOT PASTED FROM THE ENCODER.
    // §6.20-0005 pins `Add=0x05`, `Sub=0x06`, `Mul=0x07`, and the body is the same
    // (child-len, child) pair sequence as Div: 03 00 | 02 00 FF | 09 00 | 03 <i64 LE 2>.
    // A golden copied from the implementation's own output asserts only that it still
    // does what it did; one derived from the specified grammar asserts the grammar.
    for (tag, name, mk) in [
        (0x05u8, "add_extent_const", Dim::Add as fn(Box<Dim>, Box<Dim>) -> Dim),
        (0x06u8, "sub_extent_const", Dim::Sub as fn(Box<Dim>, Box<Dim>) -> Dim),
        (0x07u8, "mul_extent_const", Dim::Mul as fn(Box<Dim>, Box<Dim>) -> Dim),
    ] {
        let e = mk(
            Box::new(Dim::Extent { operand: 0, axis: LAST }),
            Box::new(Dim::Const(2)),
        );
        let expected = format!(
            "{tag:02X} 03 00 02 00 FF 09 00 03 02 00 00 00 00 00 00 00"
        );
        assert_golden("KISS-OPS-6.20-0005", name, &e.encode(), &expected);
    }
}

// ---- §6.20-0012 Max, the zero clamp (board 358 "A") --------------------------

// Backs[enforced]: KISS-OPS-6.20-0012 — Max is the larger of two sizes (tag 0x0C, children length-prefixed like Add); a gap in either operand is a gap; Max(e, 0) clamps a negative size to 0; truncated and trailing blobs are typed declines
// TEETH: a Max that returns the smaller, ignores a gap, or shares Add's tag byte.
#[test]
fn test_shape_expr_max_clamp() {
    let ext = |a: u8| Box::new(Dim::Extent { operand: 0, axis: a });
    let c = |v: i64| Box::new(Dim::Const(v));
    // the bytes, derived from the clause: 0C, child1 = 02 00 00 (len 3), child2 = 03 <i64 LE 0> (len 9)
    let clamp = Dim::Max(ext(0), c(0));
    assert_golden("KISS-OPS-6.20-0012", "max_extent_zero", &clamp.encode(), "0C 03 00 02 00 00 09 00 03 00 00 00 00 00 00 00 00");
    assert_eq!(decode_dim(&clamp.encode()), Ok(clamp.clone()), "round trip");
    // semantics: the larger; equal gives that value; a negative size clamps to 0
    let ev = |d: &Dim, shape: Vec<i64>| eval_dim(d, &[shape], &[]);
    assert_eq!(ev(&Dim::Max(c(3), c(5)), vec![1]), Ok(DimValue::Concrete(5)));
    assert_eq!(ev(&Dim::Max(c(5), c(3)), vec![1]), Ok(DimValue::Concrete(5)));
    assert_eq!(ev(&Dim::Max(c(4), c(4)), vec![1]), Ok(DimValue::Concrete(4)));
    let neg = Dim::Max(Box::new(Dim::Sub(ext(0), c(8))), c(0)); // extent - 8
    assert_eq!(ev(&neg, vec![2]), Ok(DimValue::Concrete(0)), "input 2, window 8: 0, not -6");
    assert_eq!(ev(&Dim::Sub(ext(0), c(8)), vec![2]), Ok(DimValue::Concrete(-6)), "the unclamped size is negative");
    assert_eq!(ev(&neg, vec![20]), Ok(DimValue::Concrete(12)));
    // a symbolic extent stays a gap through Max
    assert_eq!(ev(&clamp, vec![SYMBOLIC]), Ok(DimValue::Gap));
    // the tag byte is its own
    assert_ne!(Dim::Max(ext(0), c(0)).encode()[0], Dim::Add(ext(0), c(0)).encode()[0]);
    // declines: truncated child, trailing bytes after the second child
    let good = clamp.encode();
    assert!(decode_dim(&good[..good.len() - 1]).is_err());
    let mut trailing = good.clone();
    trailing.push(0);
    assert_eq!(decode_dim(&trailing), Err(ShapeExprError::TrailingBytes { extra: 1 }));
}

// ---- §6.20-0009 WithDim — experimental extension (umbrella §6.4, issue #80) ---

#[test]
fn test_shape_expr_withdim_extension() {
    // KISS-OPS-6.20-0009: `with_dim(operand, axis, dim)` = the operand's shape with
    // the resolved axis replaced by `dim`. Wire: tag 0x0A, u8 operand, u8 axis
    // (0xFF = last), one u16-LE length-prefixed child DimExpr blob. Experimental
    // extension tag activated via the umbrella §6.4 registry — NOT core.

    // Golden — with_dim(operand=0, axis=1, Const(7)): tag 0x0A, operand 0x00,
    // axis 0x01, child Const(7) = 03 07.. (len 9 -> prefix 09 00).
    let wd = ShapeExpr::WithDim { operand: 0, axis: 1, dim: Box::new(Dim::Const(7)) };
    assert_golden("KISS-OPS-6.20-0009", "with_dim_0_1_const7",
        &wd.encode(), "0A 00 01 09 00 03 07 00 00 00 00 00 00 00");

    // Golden — with_dim(operand=1, axis=last, Param(0)): axis is the 0xFF `last`
    // sentinel, child Param(0) = 04 00 (len 2 -> prefix 02 00).
    let wd_last = ShapeExpr::WithDim { operand: 1, axis: LAST, dim: Box::new(Dim::Param(0)) };
    assert_golden("KISS-OPS-6.20-0009", "with_dim_1_last_param0",
        &wd_last.encode(), "0A 01 FF 02 00 04 00");

    // Round-trip: a well-formed WithDim blob decodes back to its AST.
    assert_eq!(decode_shape(&wd.encode()).unwrap(), wd);
    assert_eq!(decode_shape(&wd_last.encode()).unwrap(), wd_last);

    // Typed decline, never a panic (§6.20-0006): a blob truncated before the
    // axis byte, and a blob whose child-length prefix over-runs the buffer.
    assert_eq!(decode_shape(&[0x0A, 0x00]),
               Err(ShapeExprError::TruncatedBlob { need: 3, got: 2 }));
    assert_eq!(decode_shape(&[0x0A, 0x00, 0x01, 0x09, 0x00]),
               Err(ShapeExprError::TruncatedBlob { need: 9, got: 0 }));

    // Eval — axis-replacement (§6.20-0003 resolution). Operand [2,3,5]:
    let ops = vec![vec![2i64, 3, 5]];
    assert_eq!(eval_shape(&ShapeExpr::WithDim { operand: 0, axis: 1, dim: Box::new(Dim::Const(9)) },
               &ops, &[]).unwrap(), ShapeValue::Concrete(vec![2, 9, 5]));
    // `last` resolves to the trailing axis.
    assert_eq!(eval_shape(&ShapeExpr::WithDim { operand: 0, axis: LAST, dim: Box::new(Dim::Const(9)) },
               &ops, &[]).unwrap(), ShapeValue::Concrete(vec![2, 3, 9]));
    // Gap propagation (§6.20-0004): a symbolic extent in a KEPT axis surfaces the
    // whole shape as a Gap; but REPLACING the symbolic axis clears it.
    let sym = vec![vec![4i64, SYMBOLIC]];
    assert_eq!(eval_shape(&ShapeExpr::WithDim { operand: 0, axis: 0, dim: Box::new(Dim::Const(7)) },
               &sym, &[]).unwrap(), ShapeValue::Gap);
    assert_eq!(eval_shape(&ShapeExpr::WithDim { operand: 0, axis: LAST, dim: Box::new(Dim::Const(7)) },
               &sym, &[]).unwrap(), ShapeValue::Concrete(vec![4, 7]));
    // A Gap replacement expression also surfaces a Gap.
    assert_eq!(eval_shape(&ShapeExpr::WithDim { operand: 0, axis: 0,
               dim: Box::new(Dim::Extent { operand: 0, axis: LAST }) }, &sym, &[]).unwrap(),
               ShapeValue::Gap);
    // An out-of-range axis is a typed decline, never a panic (§6.20-0003).
    assert_eq!(eval_shape(&ShapeExpr::WithDim { operand: 0, axis: 5, dim: Box::new(Dim::Const(1)) },
               &vec![vec![2i64, 3]], &[]),
               Err(ShapeExprError::AxisOutOfRange { axis: 5, rank: 2 }));
}

// ---- §6.20-0010 Dims — experimental extension (umbrella §6.4, issue #80) ------

#[test]
fn test_shape_expr_dims_extension() {
    // KISS-OPS-6.20-0010: `dims([dim, …])` = the whole shape built from N>=0 ordered
    // DimExprs (N=0 = rank-0 scalar). Wire: tag 0x0B, u8 count, then count × u16-LE
    // length-prefixed child DimExpr blobs. Experimental extension — NOT core.

    // Golden — dims([Extent(0,0), Const(2)]): tag 0x0B, count 0x02, child1
    // Extent(0,0) = 02 00 00 (len 3 -> 03 00), child2 Const(2) = 03 02.. (len 9 ->
    // 09 00).
    let dims = ShapeExpr::Dims(vec![
        Dim::Extent { operand: 0, axis: 0 },
        Dim::Const(2),
    ]);
    assert_golden("KISS-OPS-6.20-0010", "dims_extent_const",
        &dims.encode(),
        "0B 02 03 00 02 00 00 09 00 03 02 00 00 00 00 00 00 00");

    // Golden — the empty Dims (N=0): tag 0x0B, count 0x00, no children -> the
    // rank-0 scalar shape.
    let scalar = ShapeExpr::Dims(vec![]);
    assert_golden("KISS-OPS-6.20-0010", "dims_empty_scalar",
        &scalar.encode(), "0B 00");

    // Round-trip.
    assert_eq!(decode_shape(&dims.encode()).unwrap(), dims);
    assert_eq!(decode_shape(&scalar.encode()).unwrap(), scalar);

    // Typed decline, never a panic (§6.20-0006): a count that promises children the
    // blob does not contain; the still-reserved Reduce tag (0x09, no consumer);
    // and trailing bytes after a complete expression.
    assert_eq!(decode_shape(&[0x0B, 0x02]),
               Err(ShapeExprError::TruncatedBlob { need: 2, got: 0 }));
    assert_eq!(decode_shape(&[0x09, 0x00]),
               Err(ShapeExprError::ReservedTag { tag: 0x09 }));
    assert_eq!(decode_shape(&[0x0B, 0x00, 0xAB]),
               Err(ShapeExprError::TrailingBytes { extra: 1 }));

    // Eval — whole-shape construction. A qmatmul/scan-style reweave across two
    // operands: dims([Extent(0,0), Extent(0,2), Extent(0,3), Extent(1,3)]).
    let ops = vec![vec![8i64, 16, 32, 64], vec![1i64, 1, 1, 128]];
    assert_eq!(eval_shape(&ShapeExpr::Dims(vec![
        Dim::Extent { operand: 0, axis: 0 },
        Dim::Extent { operand: 0, axis: 2 },
        Dim::Extent { operand: 0, axis: 3 },
        Dim::Extent { operand: 1, axis: 3 },
    ]), &ops, &[]).unwrap(), ShapeValue::Concrete(vec![8, 32, 64, 128]));
    // The empty Dims evaluates to the rank-0 scalar shape.
    assert_eq!(eval_shape(&ShapeExpr::Dims(vec![]), &ops, &[]).unwrap(),
               ShapeValue::Concrete(vec![]));
    // Gap propagation (§6.20-0004): a symbolic extent in any element surfaces the
    // whole shape as a Gap.
    let sym = vec![vec![4i64, SYMBOLIC]];
    assert_eq!(eval_shape(&ShapeExpr::Dims(vec![
        Dim::Extent { operand: 0, axis: 0 },
        Dim::Extent { operand: 0, axis: LAST },
    ]), &sym, &[]).unwrap(), ShapeValue::Gap);
}

// ---- §6.20-0013 Tuple — experimental extension (umbrella §6.4, board 740) -----

// Backs[enforced]: KISS-OPS-6.20-0013 — `tuple([shape, …])` is tag 0x0D, a u8 count, then count × u16-LE length-prefixed child ShapeExprs; it nests to at most 8 Tuple/Select levels (a ninth is a typed decline); a gap anywhere inside makes the whole value a gap; a short count, trailing bytes and a bad child are typed declines
// TEETH: a count that ignores a short blob, a depth cap that is off by one, or a gap that leaves a half-built tuple.
#[test]
fn test_shape_expr_tuple_extension() {
    // Goldens: the empty tuple, a flat two-shape tuple, and a nested one.
    let empty = ShapeExpr::Tuple(vec![]);
    assert_golden("KISS-OPS-6.20-0013", "tuple_empty", &empty.encode(), "0D 00");
    let flat = ShapeExpr::Tuple(vec![ShapeExpr::SameAs { operand: 0 }, ShapeExpr::SameAs { operand: 1 }]);
    assert_golden("KISS-OPS-6.20-0013", "tuple_two_same_as", &flat.encode(), "0D 02 02 00 01 00 02 00 01 01");
    let nested = ShapeExpr::Tuple(vec![
        ShapeExpr::Dims(vec![Dim::Const(2)]),
        ShapeExpr::Tuple(vec![ShapeExpr::SameAs { operand: 0 }]),
    ]);
    assert_golden("KISS-OPS-6.20-0013", "tuple_nested",
        &nested.encode(),
        "0D 02 0D 00 0B 01 09 00 03 02 00 00 00 00 00 00 00 06 00 0D 01 02 00 01 00");
    for t in [&empty, &flat, &nested] {
        assert_eq!(&decode_shape(&t.encode()).unwrap(), t);
    }

    // Eval: a tuple of shapes, a nested one, and the empty tuple (distinct from the rank-0 scalar).
    let ops = vec![vec![4i64, 8], vec![3i64]];
    assert_eq!(eval_shape(&flat, &ops, &[]).unwrap(),
               ShapeValue::Tuple(vec![ShapeValue::Concrete(vec![4, 8]), ShapeValue::Concrete(vec![3])]));
    assert_eq!(eval_shape(&nested, &ops, &[]).unwrap(),
               ShapeValue::Tuple(vec![
                   ShapeValue::Concrete(vec![2]),
                   ShapeValue::Tuple(vec![ShapeValue::Concrete(vec![4, 8])]),
               ]));
    assert_eq!(eval_shape(&empty, &ops, &[]).unwrap(), ShapeValue::Tuple(vec![]));
    assert_ne!(eval_shape(&empty, &ops, &[]).unwrap(), eval_shape(&ShapeExpr::Dims(vec![]), &ops, &[]).unwrap());
    // A tuple is not a single declared shape.
    assert_eq!(shape_verdict(&[4, 8], &eval_shape(&flat, &ops, &[]).unwrap()), ShapeVerdict::Inconsistent);

    // Gap: a symbolic extent in any element, however deep, is a gap for the whole value.
    let sym = vec![vec![4i64, SYMBOLIC], vec![3i64]];
    assert_eq!(eval_shape(&flat, &sym, &[]).unwrap(), ShapeValue::Gap);
    assert_eq!(eval_shape(&nested, &sym, &[]).unwrap(), ShapeValue::Gap);

    // Declines, never a panic: a count promising more children than the blob has, a child cut
    // short, trailing bytes, and a bad child.
    assert_eq!(decode_shape(&[0x0D, 0x02, 0x02, 0x00, 0x01, 0x00]),
               Err(ShapeExprError::TruncatedBlob { need: 2, got: 0 }));
    assert_eq!(decode_shape(&[0x0D, 0x01, 0x02, 0x00, 0x01]),
               Err(ShapeExprError::TruncatedBlob { need: 2, got: 1 }));
    assert_eq!(decode_shape(&[0x0D, 0x01, 0x02, 0x00, 0x01, 0x00, 0x00]),
               Err(ShapeExprError::TrailingBytes { extra: 1 }));
    assert_eq!(decode_shape(&[0x0D, 0x01, 0x02, 0x00, 0x00, 0x00]), Err(ShapeExprError::ZeroTag));
    assert_eq!(decode_shape(&[0x0D, 0x01, 0x01, 0x00, 0x01]),
               Err(ShapeExprError::TruncatedBlob { need: 2, got: 1 }));
    // A child that is not a ShapeExpr (a DimExpr-only tag, the reserved Reduce) declines.
    assert_eq!(decode_shape(&[0x0D, 0x01, 0x03, 0x00, 0x03, 0x00, 0x00]),
               Err(ShapeExprError::ReservedTag { tag: 0x03 }));
    assert_eq!(decode_shape(&[0x0D, 0x01, 0x02, 0x00, 0x09, 0x00]),
               Err(ShapeExprError::ReservedTag { tag: 0x09 }));

    // Depth cap: eight nested Tuple levels decode; a ninth declines.
    let mut t = ShapeExpr::SameAs { operand: 0 };
    for _ in 0..MAX_NEST {
        t = ShapeExpr::Tuple(vec![t]);
    }
    assert_eq!(decode_shape(&t.encode()).unwrap(), t, "depth 8 decodes");
    let too_deep = ShapeExpr::Tuple(vec![t]);
    assert_eq!(decode_shape(&too_deep.encode()), Err(ShapeExprError::TooDeep), "depth 9 declines");
}

// ---- §6.20-0014 Select — experimental extension (umbrella §6.4, board 740) ----

// Backs[enforced]: KISS-OPS-6.20-0014 — `select` is tag 0x0E, a u8 op byte (0 eq, 1 ne, 2 lt, 3 le, 4 gt, 5 ge; any other is a typed decline), the compared DimExpr u16-LE length-prefixed, an inline 8-byte i64 LE constant, then the then-shape and the else-shape each u16-LE length-prefixed; it yields the first shape when `value <op> constant` holds (signed i64) and the second otherwise, evaluating only the chosen branch; a gap in the compared expression is a gap for the whole value
// TEETH: an op that swaps lt and gt, a constant read unsigned, a branch evaluated that was not chosen, or a gap that picks a branch.
#[test]
fn test_shape_expr_select_extension() {
    let (gt1, eq0) = select_goldens();
    select_eval(&gt1, &eq0);
    select_declines(&gt1);
}

fn sel_ext0() -> Box<Dim> {
    Box::new(Dim::Extent { operand: 0, axis: 0 })
}
fn sel_same0() -> Box<ShapeExpr> {
    Box::new(ShapeExpr::SameAs { operand: 0 })
}
fn sel_one() -> Box<ShapeExpr> {
    Box::new(ShapeExpr::Dims(vec![Dim::Const(1)]))
}

fn select_goldens() -> (ShapeExpr, ShapeExpr) {
    let (ext0, same0, one) = (sel_ext0, sel_same0, sel_one);
    // Goldens.
    let gt1 = ShapeExpr::Select { op: CmpOp::Gt, value: ext0(), constant: 1, then: same0(), els: one() };
    assert_golden("KISS-OPS-6.20-0014", "select_gt_1", &gt1.encode(),
        "0E 04 03 00 02 00 00 01 00 00 00 00 00 00 00 02 00 01 00 0D 00 0B 01 09 00 03 01 00 00 00 00 00 00 00");
    let eq0 = ShapeExpr::Select { op: CmpOp::Eq, value: ext0(), constant: 0, then: one(), els: same0() };
    assert_golden("KISS-OPS-6.20-0014", "select_eq_0", &eq0.encode(),
        "0E 00 03 00 02 00 00 00 00 00 00 00 00 00 00 0D 00 0B 01 09 00 03 01 00 00 00 00 00 00 00 02 00 01 00");
    let neg = ShapeExpr::Select {
        op: CmpOp::Ge, value: ext0(), constant: -1,
        then: same0(), els: Box::new(ShapeExpr::SameAs { operand: 1 }),
    };
    assert_golden("KISS-OPS-6.20-0014", "select_ge_minus_1", &neg.encode(),
        "0E 05 03 00 02 00 00 FF FF FF FF FF FF FF FF 02 00 01 00 02 00 01 01");
    for t in [&gt1, &eq0, &neg] {
        assert_eq!(&decode_shape(&t.encode()).unwrap(), t);
    }
    (gt1, eq0)
}

fn select_eval(gt1: &ShapeExpr, eq0: &ShapeExpr) {
    let (ext0, same0) = (sel_ext0, sel_same0);
    // All six operators at the boundary (value 3 against constant 3, 2 and 4).
    let ops = vec![vec![3i64, 9], vec![7i64]];
    let pick = |op: CmpOp, c: i64| {
        let s = ShapeExpr::Select {
            op, value: ext0(), constant: c,
            then: Box::new(ShapeExpr::SameAs { operand: 0 }), els: Box::new(ShapeExpr::SameAs { operand: 1 }),
        };
        eval_shape(&s, &ops, &[]).unwrap() == ShapeValue::Concrete(vec![3, 9])
    };
    for (op, c, want) in [
        (CmpOp::Eq, 3, true), (CmpOp::Eq, 2, false),
        (CmpOp::Ne, 3, false), (CmpOp::Ne, 2, true),
        (CmpOp::Lt, 4, true), (CmpOp::Lt, 3, false), (CmpOp::Lt, 2, false),
        (CmpOp::Le, 3, true), (CmpOp::Le, 2, false), (CmpOp::Le, 4, true),
        (CmpOp::Gt, 2, true), (CmpOp::Gt, 3, false), (CmpOp::Gt, 4, false),
        (CmpOp::Ge, 3, true), (CmpOp::Ge, 4, false), (CmpOp::Ge, 2, true),
    ] {
        assert_eq!(pick(op, c), want, "{op:?} {c}");
    }
    // The value is compared signed: -2 is less than 1.
    let neg_val = ShapeExpr::Select {
        op: CmpOp::Lt, value: Box::new(Dim::Const(-2)), constant: 1,
        then: same0(), els: Box::new(ShapeExpr::SameAs { operand: 1 }),
    };
    assert_eq!(eval_shape(&neg_val, &ops, &[]).unwrap(), ShapeValue::Concrete(vec![3, 9]));
    // The common case: "extent is zero" picks the first shape.
    assert_eq!(eval_shape(eq0, &[vec![0i64, 5]], &[]).unwrap(), ShapeValue::Concrete(vec![1]));
    assert_eq!(eval_shape(eq0, &[vec![2i64, 5]], &[]).unwrap(), ShapeValue::Concrete(vec![2, 5]));

    select_branches(gt1);
}

fn select_branches(gt1: &ShapeExpr) {
    let (ext0, same0) = (sel_ext0, sel_same0);
    // Gap in the compared expression: a gap, neither branch chosen.
    assert_eq!(eval_shape(gt1, &[vec![SYMBOLIC, 5]], &[]).unwrap(), ShapeValue::Gap);
    // Only the chosen branch is evaluated: a decline or gap in the other is not reached.
    let lazy = ShapeExpr::Select {
        op: CmpOp::Gt, value: ext0(), constant: 1,
        then: same0(), els: Box::new(ShapeExpr::SameAs { operand: 9 }),
    };
    assert_eq!(eval_shape(&lazy, &[vec![4i64, 5]], &[]).unwrap(), ShapeValue::Concrete(vec![4, 5]));
    assert_eq!(eval_shape(&lazy, &[vec![0i64, 5]], &[]),
               Err(ShapeExprError::OperandOutOfRange { operand: 9, operands: 1 }));
    // The branches may be different kinds and ranks (a tuple against a plain shape).
    let mixed = ShapeExpr::Select {
        op: CmpOp::Eq, value: ext0(), constant: 1,
        then: Box::new(ShapeExpr::Tuple(vec![ShapeExpr::SameAs { operand: 0 }])), els: same0(),
    };
    assert_eq!(eval_shape(&mixed, &[vec![1i64]], &[]).unwrap(),
               ShapeValue::Tuple(vec![ShapeValue::Concrete(vec![1])]));
    assert_eq!(eval_shape(&mixed, &[vec![2i64]], &[]).unwrap(), ShapeValue::Concrete(vec![2]));
}

fn select_declines(gt1: &ShapeExpr) {
    // Declines, never a panic: a bad op byte, a short blob at each field, trailing bytes, a bad
    // child, and a Select nested past the cap.
    let ok = gt1.encode();
    let mut bad_op = ok.clone();
    bad_op[1] = 6;
    assert_eq!(decode_shape(&bad_op), Err(ShapeExprError::BadCompareOp { op: 6 }));
    assert_eq!(decode_shape(&[0x0E]), Err(ShapeExprError::TruncatedBlob { need: 2, got: 1 }));
    for cut in [2usize, 4, 9, 12, 16, 18] {
        assert!(decode_shape(&ok[..cut]).is_err(), "cut at {cut} must decline");
    }
    let mut trailing = ok.clone();
    trailing.push(0);
    assert_eq!(decode_shape(&trailing), Err(ShapeExprError::TrailingBytes { extra: 1 }));
    let mut bad_child = ok.clone();
    bad_child[4] = 0x09; // the compared DimExpr's tag becomes the reserved Reduce
    assert_eq!(decode_shape(&bad_child), Err(ShapeExprError::ReservedTag { tag: 0x09 }));
    let mut t = ShapeExpr::SameAs { operand: 0 };
    for _ in 0..MAX_NEST {
        t = ShapeExpr::Select { op: CmpOp::Eq, value: Box::new(Dim::Const(0)), constant: 0, then: Box::new(t), els: Box::new(ShapeExpr::SameAs { operand: 0 }) };
    }
    assert_eq!(decode_shape(&t.encode()).unwrap(), t, "depth 8 decodes");
    let too_deep = ShapeExpr::Select { op: CmpOp::Eq, value: Box::new(Dim::Const(0)), constant: 0, then: Box::new(t), els: Box::new(ShapeExpr::SameAs { operand: 0 }) };
    assert_eq!(decode_shape(&too_deep.encode()), Err(ShapeExprError::TooDeep), "depth 9 declines");
    // Tuple and Select count together toward the cap.
    let mut mix = ShapeExpr::SameAs { operand: 0 };
    for i in 0..MAX_NEST {
        mix = if i % 2 == 0 {
            ShapeExpr::Tuple(vec![mix])
        } else {
            ShapeExpr::Select { op: CmpOp::Eq, value: Box::new(Dim::Const(0)), constant: 0, then: Box::new(mix), els: Box::new(ShapeExpr::SameAs { operand: 0 }) }
        };
    }
    assert_eq!(decode_shape(&mix.encode()).unwrap(), mix, "eight mixed levels decode");
    assert_eq!(decode_shape(&ShapeExpr::Tuple(vec![mix]).encode()), Err(ShapeExprError::TooDeep));
}

// ---- §6.20-0002 the closed vocabulary, evaluated -----------------------------

// Backs[enforced]: KISS-OPS-6.20-0002 [leaf-constructors]
#[test]
fn test_shape_expr_vocabulary_eval() {
    // KISS-OPS-6.20-0002: SameAs -> the operand's whole shape; Extent/Const/
    // Param/arithmetic -> a single dimension.
    let ops = vec![vec![2i64, 3, 4]];
    let params = vec![7i64];
    assert_eq!(
        eval_shape(&ShapeExpr::SameAs { operand: 0 }, &ops, &params).unwrap(),
        ShapeValue::Concrete(vec![2, 3, 4])
    );
    assert_eq!(
        eval_dim(&Dim::Extent { operand: 0, axis: 1 }, &ops, &params).unwrap(),
        DimValue::Concrete(3)
    );
    assert_eq!(eval_dim(&Dim::Const(5), &ops, &params).unwrap(), DimValue::Concrete(5));
    assert_eq!(eval_dim(&Dim::Param(0), &ops, &params).unwrap(), DimValue::Concrete(7));
    // (extent(op0, axis0=2) * const 3) + param0(7) = 13
    let e = Dim::Add(
        Box::new(Dim::Mul(
            Box::new(Dim::Extent { operand: 0, axis: 0 }),
            Box::new(Dim::Const(3)),
        )),
        Box::new(Dim::Param(0)),
    );
    assert_eq!(eval_dim(&e, &ops, &params).unwrap(), DimValue::Concrete(13));
}

// Backs[enforced]: KISS-OPS-6.20-0002 [binary-operators, positional-operand]
#[test]
fn test_shape_expr_operators_and_operand_positions() {
    // Two operands with different extents, so a swapped or ignored index shows.
    let ops = vec![vec![17i64], vec![5i64]];
    let at = |operand| Box::new(Dim::Extent { operand, axis: 0 });
    let eval = |d: Dim| eval_dim(&d, &ops, &[]);
    for (d, want) in [
        (Dim::Add(at(0), at(1)), 22),
        (Dim::Sub(at(0), at(1)), 12),
        (Dim::Mul(at(0), at(1)), 85),
        (Dim::Div(at(0), at(1)), 3),
        (Dim::Max(at(1), at(0)), 17),
    ] {
        assert_eq!(eval(d.clone()), Ok(DimValue::Concrete(want)), "{d:?}");
    }
    assert_eq!(
        eval_shape(&ShapeExpr::SameAs { operand: 1 }, &ops, &[]),
        Ok(ShapeValue::Concrete(vec![5]))
    );
    assert_eq!(
        eval(Dim::Extent { operand: 2, axis: 0 }),
        Err(ShapeExprError::OperandOutOfRange { operand: 2, operands: 2 })
    );
}

// Backs[enforced]: KISS-OPS-6.20-0002 [closed-tag-set]
#[test]
fn test_shape_expr_no_tag_outside_vocabulary() {
    // A reader refuses a first byte it has no constructor for; a listed tag gets
    // past the tag check (here it then runs out of bytes).
    const DIM_TAGS: [u8; 8] = [0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x0C];
    const SHAPE_TAGS: [u8; 5] = [0x01, 0x0A, 0x0B, 0x0D, 0x0E];
    let refused = |e: Option<ShapeExprError>, tag: u8| match e {
        Some(ShapeExprError::ZeroTag) => tag == 0,
        Some(ShapeExprError::ReservedTag { tag: t }) => t == tag,
        _ => false,
    };
    for tag in 0..=u8::MAX {
        assert_eq!(refused(decode_dim(&[tag]).err(), tag), !DIM_TAGS.contains(&tag), "dim {tag:#04x}");
        assert_eq!(refused(decode_shape(&[tag]).err(), tag), !SHAPE_TAGS.contains(&tag), "shape {tag:#04x}");
    }
}

// ---- §6.20-0003 evaluator contract: axis resolution, floor div, declines -----

// Backs[enforced]: KISS-OPS-6.20-0003 [last-resolves, axis-declined]
// Backs[enforced]: KISS-OPS-6.20-0003 [floor-division, zero-divisor-declined]
#[test]
fn test_shape_expr_axis_and_floordiv() {
    // KISS-OPS-6.20-0003: `last`-sentinel resolution, concrete axis, out-of-range
    // decline, floor division, and divide-by-zero decline. Axes are non-negative
    // (KISS §6.19 convention) with `last` a reserved sentinel — no signed axis.
    let ops = vec![vec![2i64, 3, 5]]; // rank 3

    // `last` resolves to rank-1 (the trailing axis, 5); a concrete axis indexes
    // directly (axis 0 -> 2, axis 2 -> 5).
    assert_eq!(eval_dim(&Dim::Extent { operand: 0, axis: LAST }, &ops, &[]).unwrap(),
               DimValue::Concrete(5));
    assert_eq!(eval_dim(&Dim::Extent { operand: 0, axis: 0 }, &ops, &[]).unwrap(),
               DimValue::Concrete(2));
    assert_eq!(eval_dim(&Dim::Extent { operand: 0, axis: 2 }, &ops, &[]).unwrap(),
               DimValue::Concrete(5));

    // A concrete axis >= rank is a typed decline (not a resolved value).
    assert_eq!(eval_dim(&Dim::Extent { operand: 0, axis: 3 }, &ops, &[]),
               Err(ShapeExprError::AxisOutOfRange { axis: 3, rank: 3 }));
    // `last` on a rank-0 operand has no trailing axis to name.
    assert_eq!(eval_dim(&Dim::Extent { operand: 0, axis: LAST }, &[vec![]], &[]),
               Err(ShapeExprError::AxisOutOfRange { axis: LAST, rank: 0 }));

    // ÷ is floor division (rounds toward −∞), including for negatives.
    let fd = |a: i64, b: i64| {
        eval_dim(&Dim::Div(Box::new(Dim::Const(a)), Box::new(Dim::Const(b))), &ops, &[])
    };
    assert_eq!(fd(7, 2).unwrap(), DimValue::Concrete(3));
    assert_eq!(fd(-7, 2).unwrap(), DimValue::Concrete(-4)); // floor(−3.5) = −4, not −3
    assert_eq!(fd(1, 0), Err(ShapeExprError::DivideByZero));
}

// ---- §6.20-0004 symbolic extent -> surfaced gap, never a decline/panic -------

// Backs[enforced]: KISS-OPS-6.20-0004 [gap-not-decline, gap-through-arithmetic, gap-through-same-as]
#[test]
fn test_shape_expr_symbolic_gap() {
    // A data-dependent/symbolic extent is the SYMBOLIC sentinel. An expression
    // over it resolves to a surfaced Gap — never a typed decline, never a panic.
    // KISS-OPS-6.20-0004.
    let ops = vec![vec![4i64, SYMBOLIC]]; // last axis is data-dependent
    assert_eq!(eval_dim(&Dim::Extent { operand: 0, axis: LAST }, &ops, &[]).unwrap(),
               DimValue::Gap);
    // Arithmetic that touches a Gap is a Gap (propagates, does not crash).
    let half = Dim::Div(Box::new(Dim::Extent { operand: 0, axis: LAST }), Box::new(Dim::Const(2)));
    assert_eq!(eval_dim(&half, &ops, &[]).unwrap(), DimValue::Gap);
    // A whole-shape SameAs over a partially-symbolic operand surfaces a Gap.
    assert_eq!(eval_shape(&ShapeExpr::SameAs { operand: 0 }, &ops, &[]).unwrap(),
               ShapeValue::Gap);
    // A concrete axis of the same operand still resolves.
    assert_eq!(eval_dim(&Dim::Extent { operand: 0, axis: 0 }, &ops, &[]).unwrap(),
               DimValue::Concrete(4));
}

// ---- §6.20-0006 reader declines a malformed blob, never a panic --------------

// Backs[enforced]: KISS-OPS-6.20-0006 [zero-tag, reserved-tag, short-blob]
// Backs[enforced]: KISS-OPS-6.20-0006 [trailing-bytes, round-trip]
#[test]
fn test_shape_expr_decode_declines() {
    // Round-trip: a well-formed blob decodes back to its AST (KISS-OPS-6.20-0005).
    let half = Dim::Div(
        Box::new(Dim::Extent { operand: 0, axis: LAST }),
        Box::new(Dim::Const(2)),
    );
    assert_eq!(decode_dim(&half.encode()).unwrap(), half);

    // KISS-OPS-6.20-0006: reserved 0 tag, a reserved-but-unregistered tag, a
    // truncated blob, and trailing bytes each raise a typed decline.
    assert_eq!(decode_dim(&[0x00]), Err(ShapeExprError::ZeroTag));
    assert_eq!(decode_dim(&[0x09, 0x00]), Err(ShapeExprError::ReservedTag { tag: 0x09 }));
    assert_eq!(decode_dim(&[0x03, 0x02, 0x00]),
               Err(ShapeExprError::TruncatedBlob { need: 9, got: 3 }));
    assert_eq!(decode_dim(&[0x04, 0x00, 0xAB]),
               Err(ShapeExprError::TrailingBytes { extra: 1 }));
}

// ---- §6.20-0007 primitive-floor shape rules ---------------------------------

#[test]
fn test_shape_expr_primitive_floor_rules() {
    // KISS-OPS-6.20-0007. Elementwise: output = SameAs(the broadcast operand).
    let ew = vec![vec![2i64, 3], vec![2i64, 3]];
    assert_eq!(eval_shape(&ShapeExpr::SameAs { operand: 0 }, &ew, &[]).unwrap(),
               ShapeValue::Concrete(vec![2, 3]));

    // Reduce: output = input shape with reduce_axes removed (keepdim=false) or
    // set to 1 (keepdim=true) — derived from op semantics, not a ShapeExpr attr.
    assert_eq!(reduce_shape(&[2, 3, 5], &[2], false), vec![2, 3]);       // drop last
    assert_eq!(reduce_shape(&[2, 3, 5], &[2], true), vec![2, 3, 1]);     // keepdim
    assert_eq!(reduce_shape(&[2, 3, 5], &[0, 2], false), vec![3]);       // multi-axis

    // The irreducible slice/iota offset case rides a DimExpr: rope half of the
    // last axis is Extent(x, last) ÷ 2.
    let half = Dim::Div(Box::new(Dim::Extent { operand: 0, axis: LAST }), Box::new(Dim::Const(2)));
    assert_eq!(eval_dim(&half, &[vec![4, 8]], &[]).unwrap(), DimValue::Concrete(4));
}

// ---- §6.20-0001 shape rule exists per op; companion to §6.4-0006 value oracle -

#[test]
fn test_shape_rule_exists_and_matches() {
    // KISS-OPS-6.20-0001: an op's shape rule is a total function from operand
    // shapes (+ attrs) to the output shape — the shape-side companion to the
    // §6.4-0006 value oracle. For a matmul cell [M,K]·[K,N] -> [M,N] the rule is
    // SameAs on neither operand but WithDim over both; here we check the derived
    // shape for the two representative primitives that need no free parameter.
    // elementwise add [2,3],[2,3] -> [2,3]
    assert_eq!(
        eval_shape(&ShapeExpr::SameAs { operand: 0 }, &[vec![2, 3], vec![2, 3]], &[]).unwrap(),
        ShapeValue::Concrete(vec![2, 3])
    );
    // reduce(sum, axis=last, nokd) [8,4096] -> [8]
    assert_eq!(reduce_shape(&[8, 4096], &[1], false), vec![8]);
}

// ---- KISS-CONTRACT-6.4-0011 Interface output shape ⟷ op shape rule -----------

#[test]
fn test_contract_output_shape_consistency() {
    // KISS-CONTRACT-6.4-0011: the Interface (§6.5) declared output shape MUST
    // equal the op's KISS-Ops shape rule (§6.20) over the operand shapes; a
    // disagreement is a typed decline. This is the shape-side companion to the
    // §6.4-0006 value oracle.

    // Consistent: a non-keepdim reduce over the last axis of [8,4096] yields [8],
    // and the contract declares output shape [8].
    let computed = ShapeValue::Concrete(reduce_shape(&[8, 4096], &[1], false));
    assert!(shape_consistent(&[8], &computed));

    // Inconsistent: the contract declares rank-2 [8,4096] for the same non-keepdim
    // reduce — the exact class of error no KISS clause caught before this tie.
    assert!(!shape_consistent(&[8, 4096], &computed));

    // A Gap (symbolic/data-dependent output) is UNDETERMINED: not an inconsistency
    // (nothing to compare), and not verified. The declared shape is never read on this
    // arm, so ANY declared shape must give the same verdict, and none may read as verified.
    for declared in [&[8][..], &[8, 4096], &[999, 1, 7], &[]] {
        assert_eq!(shape_verdict(declared, &ShapeValue::Gap), ShapeVerdict::Undetermined);
        assert!(!shape_consistent(declared, &ShapeValue::Gap));
    }
    // The three outcomes are distinct values.
    assert_eq!(shape_verdict(&[8], &computed), ShapeVerdict::Consistent);
    assert_eq!(shape_verdict(&[8, 4096], &computed), ShapeVerdict::Inconsistent);
}

// ---- §6.20-0008 the output-shape ≠ operand-shape class (gather, contraction) --

#[test]
fn test_shape_expr_out_differs_from_operands() {
    // KISS-OPS-6.20-0008: the class the shape oracle most exists to catch — the
    // output shape equals NO operand's shape, so a `same_as(operand)` claim is a
    // real bug (the u32-gather-declaring-same_as(data) class).

    // gather / index_select / embedding: out = data shape with the gathered axis
    // replaced by the index shape. data [8,4096], axis 0, 1-D index [16] -> [16,4096].
    let g = gather_shape(&[8, 4096], &[16], 0);
    assert_eq!(g, vec![16, 4096]);
    // embedding: table [1000,64], axis 0, 2-D index [2,5] -> [2,5,64].
    assert_eq!(gather_shape(&[1000, 64], &[2, 5], 0), vec![2, 5, 64]);
    // The bug: advertising same_as(data) when the output differs from data — the
    // oracle rejects it (same_as(data) = [8,4096] ≠ the gather output [16,4096]).
    assert!(!shape_consistent(&[8, 4096], &ShapeValue::Concrete(g)));

    // matmul (contraction): role-vector-derived shape. lhs [8,4096]·rhs [4096,1024]
    // -> [8,1024]; batched [4,8,16]·[4,16,32] -> [4,8,32].
    let m = matmul_shape(&[8, 4096], &[4096, 1024]);
    assert_eq!(m, vec![8, 1024]);
    assert_eq!(matmul_shape(&[4, 8, 16], &[4, 16, 32]), vec![4, 8, 32]);
    // The output equals neither operand -> a same_as claim on either is caught.
    assert!(!shape_consistent(&[8, 4096], &ShapeValue::Concrete(m.clone())));
    assert!(!shape_consistent(&[4096, 1024], &ShapeValue::Concrete(m)));
}
