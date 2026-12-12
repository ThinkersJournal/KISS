// SPDX-License-Identifier: MIT OR Apache-2.0
//! KISS-Conform golden + decline vectors for the KISS-Classify `structure_key`
//! token codec (Classify §6.7). The golden tokens are transcribed verbatim from
//! Classify Appendix A.1; each is checked in both directions: `to_token` on a
//! constructed key reproduces the token, and `from_token` round-trips it.

use kiss_conformance::structure_key::*;

fn op(contig: Contig, mask: u8, vec: VecWidth, div: DivBucket, flipped: bool) -> OperandSubKey {
    OperandSubKey { contig, bcast_mask: mask, vec, div, flipped, dtype: "", dequant: None }
}

/// sk8 (§6.6-0007): every sub-key carries its operand's dtype. `op()` leaves it unset and `key()` fills the
/// unset ones with the key's primary dtype (a uniform-dtype cell); a mixed cell sets it with `with_dt`.
fn with_dt(mut o: OperandSubKey, dtype: &str) -> OperandSubKey {
    o.dtype = DTYPES.iter().copied().find(|d| *d == dtype).expect("closed dtype set");
    o
}
fn fill_dtypes(mut operands: Vec<OperandSubKey>, primary: &str) -> Vec<OperandSubKey> {
    for o in &mut operands {
        if o.dtype.is_empty() {
            o.dtype = DTYPES.iter().copied().find(|d| *d == primary).expect("closed dtype set");
        }
    }
    operands
}

fn key(
    cell_class: &str,
    dtype: &str,
    target: &str,
    work_class: WorkClass,
    rank: u32,
    operands: Vec<OperandSubKey>,
    reduce: Reduce,
    contraction: Option<Contraction>,
) -> StructureKey {
    StructureKey {
        cell_class: cell_class.to_string(),
        dtype: dtype.to_string(),
        target: target.to_string(),
        index_width: "ix32".to_string(),
        work_class,
        rank,
        operands: fill_dtypes(operands, dtype),
        reduce,
        contraction,
        acc_mp: None,
    }
}

/// Build a non-`gem` key carrying the §6.7-0013 non-contraction `(acc+mp)` field.
fn key_acc_mp(
    cell_class: &str,
    dtype: &str,
    work_class: WorkClass,
    rank: u32,
    operands: Vec<OperandSubKey>,
    reduce: Reduce,
    acc_mp: Option<AccMp>,
) -> StructureKey {
    StructureKey {
        cell_class: cell_class.to_string(),
        dtype: dtype.to_string(),
        target: "cuda:sm89".to_string(),
        index_width: "ix32".to_string(),
        work_class,
        rank,
        operands: fill_dtypes(operands, dtype),
        reduce,
        contraction: None,
        acc_mp,
    }
}

/// Assert both directions of the codec for one Appendix A golden token.
#[track_caller]
fn assert_token(clause: &str, k: &StructureKey, golden: &str) {
    // forward: to_token reproduces the golden token exactly (§6.7).
    assert_eq!(k.to_token(), golden, "[{clause}] to_token mismatch");
    // reverse: from_token parses it, and re-serializing is byte-identical (§6.7-0008).
    let parsed = from_token(golden).unwrap_or_else(|e| panic!("[{clause}] from_token declined a golden token: {e:?}"));
    assert_eq!(&parsed, k, "[{clause}] from_token produced a different key");
    assert_eq!(parsed.to_token(), golden, "[{clause}] round-trip is not byte-identical");
}

// convenient reusable operand sub-keys
fn co4() -> OperandSubKey { op(Contig::Contiguous, 0x00, VecWidth::V4, DivBucket::D16, false) }
fn co8() -> OperandSubKey { op(Contig::Contiguous, 0x00, VecWidth::V8, DivBucket::D16, false) }
fn br1() -> OperandSubKey { op(Contig::Broadcast, 0x01, VecWidth::V1, DivBucket::D16, false) }
fn co1_d8() -> OperandSubKey { op(Contig::Contiguous, 0x00, VecWidth::V1, DivBucket::D8, false) }
fn co1_da() -> OperandSubKey { op(Contig::Contiguous, 0x00, VecWidth::V1, DivBucket::Da, false) }
/// A keepdim reduction OUTPUT: the folded axes are own extent-1 axes under a frame extent > 1,
/// so their mask bits are set (§6.6-0008, #520) — `mask` is `derive_bcast_mask_in_frame` of the
/// output over the frame.
fn red_out(mask: u8) -> OperandSubKey { op(Contig::Contiguous, mask, VecWidth::V1, DivBucket::Da, false) }

// ---- Appendix A.1 golden token vectors --------------------------------------

#[test]
fn a1_elementwise_binary_canonical() {
    let k = key("ew2", "f32", "cuda:sm89", WorkClass::Grid, 2, vec![co4(), co4(), co4()], Reduce::None, None);
    assert_token("KISS-CLASSIFY-6.7-0001", &k, "sk8|ew2|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-");
}

// Proven: KISS-CLASSIFY-6.7-0004 (subject: impl; ref: PROVEN_BATCH2.md)
#[test]
fn a1_elementwise_with_broadcast_operand() {
    let k = key("ew2", "f32", "cuda:sm89", WorkClass::Grid, 2, vec![co4(), br1(), co4()], Reduce::None, None);
    assert_token("KISS-CLASSIFY-6.7-0004", &k, "sk8|ew2|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;br/01/v1/d16/f/f32;co/00/v4/d16/f/f32|-");
}

#[test]
fn a1_unary_f16_v8() {
    let k = key("ew1", "f16", "cuda:sm89", WorkClass::Grid, 2, vec![co8(), co8()], Reduce::None, None);
    assert_token("KISS-CLASSIFY-6.7-0003", &k, "sk8|ew1|f16|cuda:sm89|ix32|grid|r2|co/00/v8/d16/f/f16;co/00/v8/d16/f/f16|-");
}

#[test]
fn a1_reduction_trailing_axis() {
    let k = key("rdc", "f32", "cuda:sm89", WorkClass::Warp, 2, vec![co1_d8(), red_out(0x02)], Reduce::Trailing, None);
    assert_token("KISS-CLASSIFY-6.7-0005", &k, "sk8|rdc|f32|cuda:sm89|ix32|warp|r2|co/00/v1/d8/f/f32;co/02/v1/da/f/f32|rlast");
}

#[test]
fn a1_reduction_all_axes() {
    let k = key("rdc", "f32", "cuda:sm89", WorkClass::Warp, 2, vec![co1_d8(), red_out(0x03)], Reduce::All, None);
    assert_token("KISS-CLASSIFY-6.7-0005", &k, "sk8|rdc|f32|cuda:sm89|ix32|warp|r2|co/00/v1/d8/f/f32;co/03/v1/da/f/f32|rall");
}

#[test]
fn a1_reduction_rank1_all_axes() {
    let k = key("rdc", "f32", "cuda:sm89", WorkClass::Warp, 1, vec![co1_d8(), red_out(0x01)], Reduce::All, None);
    assert_token("KISS-CLASSIFY-6.6-0009", &k, "sk8|rdc|f32|cuda:sm89|ix32|warp|r1|co/00/v1/d8/f/f32;co/01/v1/da/f/f32|rall");
}

#[test]
fn a1_reduction_subset_mask() {
    // rank-4 reduction over a non-trivial subset -> explicit x<hh> keepdim mask 0x0a
    let k = key("rdc", "f32", "cuda:sm89", WorkClass::Block, 4, vec![co1_da(), red_out(0x0a)], Reduce::Subset(0x0a), None);
    assert_token("KISS-CLASSIFY-6.7-0005", &k, "sk8|rdc|f32|cuda:sm89|ix32|block|r4|co/00/v1/da/f/f32;co/0a/v1/da/f/f32|x0a");
}

#[test]
fn a1_binary_two_operands() {
    let k = key("ew2", "f32", "cuda:sm89", WorkClass::Grid, 2, vec![co4(), co4()], Reduce::None, None);
    assert_token("KISS-CLASSIFY-6.7-0001", &k, "sk8|ew2|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-");
}

/// The reference-generator (`baracuda-kernelgen`) `relu_add` cell — the freeze-gate
/// head-to-head token (KISS #60). This `bin` f32 cell is **rank-1**: the generator
/// emits a flat grid-stride kernel over the flattened tensor (three contiguous
/// vectorized operands, no reduce). Its token is pinned in
/// `cuda/generated/PROVENANCE.md` and the emitted `.cu` header comment; this golden
/// makes the match **machine-checked** rather than comment-deep. Independently
/// reproduced by Fuel's Baracuda-free deriver and Baracuda's codec —
/// same-namespace three-way reproduction (records condition-1; NOT the §6.4-0004
/// cross-namespace gate, and NOT a KISS-Classify freeze). The `.cu`/`PROVENANCE`
/// tokens re-prefix to sk4 in the coordinated regen.
#[test]
fn relu_add_generated_r1_cell() {
    let k = key("ew2", "f32", "cuda:sm89", WorkClass::Grid, 1, vec![co4(), co4(), co4()], Reduce::None, None);
    assert_token(
        "KISS-CLASSIFY-6.7-0001",
        &k,
        "sk8|ew2|f32|cuda:sm89|ix32|grid|r1|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-",
    );
}

#[test]
fn a1_dense_contraction_cuda() {
    // sk4: the gem contraction field carries the precision group. This f32 gem is
    // non-batched (no `b<class>`), f32 weight/accumulator/output, bit-stable (`st`).
    let c = Contraction {
        m: SizeClass::Tiny, n: SizeClass::Large, k: SizeClass::Large, k_div: DivBucket::D16,
        batch: None, wdt: "f32".to_string(), acc: "f32".to_string(), out: "f32".to_string(),
        mp: MathFidelity::Stable, sdt: None, block: None };
    let k = key("ctr", "f32", "cuda:sm89", WorkClass::Grid, 2, vec![co4(), co4(), co4()], Reduce::None, Some(c));
    assert_token("KISS-CLASSIFY-6.7-0006", &k, "sk8|ctr|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-|ctll/d16/f32/f32/f32/st");
}

// Backs[enforced]: KISS-CLASSIFY-6.7-0003 — a dotted vulkan target_capability string is emitted verbatim as field 3 of the token.
#[test]
fn a1_dense_contraction_vulkan_target() {
    let c = Contraction {
        m: SizeClass::Tiny, n: SizeClass::Large, k: SizeClass::Large, k_div: DivBucket::D16,
        batch: None, wdt: "f32".to_string(), acc: "f32".to_string(), out: "f32".to_string(),
        mp: MathFidelity::Stable, sdt: None, block: None };
    let k = key("ctr", "f32", "vulkan:sg64.ops-abr.arith-f16.cm-none.cv-none", WorkClass::Grid, 2, vec![co4(), co4(), co4()], Reduce::None, Some(c));
    assert_token("KISS-CLASSIFY-6.8", &k, "sk8|ctr|f32|vulkan:sg64.ops-abr.arith-f16.cm-none.cv-none|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-|ctll/d16/f32/f32/f32/st");
}

// ---- sk4 gem precision-coordinate goldens (D1/D4/D5, sk3-origin) -------------

/// KISS-CLASSIFY-6.7-0006 (sk4): a **batched** gem cell carries the conditionally-
/// present `b<class>` coordinate in the geometry group (right after `<kdiv>`). A
/// non-batched cell of the same shape omits it entirely, so the two are distinct
/// tokens — the batch coordinate is additive over the non-batched form, and `bm`
/// (batch-medium) never collides with the `<mp>` codes `{st,rm}` (which never begin
/// with `b`).
#[test]
fn sk4_gem_batched_cell() {
    let c = Contraction {
        m: SizeClass::Medium, n: SizeClass::Large, k: SizeClass::Large, k_div: DivBucket::D16,
        batch: Some(SizeClass::Medium),
        wdt: "f32".to_string(), acc: "f32".to_string(), out: "f32".to_string(),
        mp: MathFidelity::Stable, sdt: None, block: None };
    let k = key("ctr", "f32", "cuda:sm90", WorkClass::Grid, 2, vec![co4(), co4(), co4()], Reduce::None, Some(c));
    assert_token(
        "KISS-CLASSIFY-6.7-0006",
        &k,
        "sk8|ctr|f32|cuda:sm90|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-|cmll/d16/bm/f32/f32/f32/st",
    );
}

/// KISS-CLASSIFY-6.7-0006 (sk4, D4): SIMT-`f32` (bit-stable, `mp=st`) and TF32
/// (reduced-mantissa, `mp=rm`) are the SAME shape but numerically- and
/// determinism-distinct cells requiring different kernels — so they MUST hold
/// distinct tokens. The `<mp>` coordinate distinguishes them; the spec-forbidden
/// `f32s` dtype hack is retired (§6.1-0005).
#[test]
fn sk4_simt_f32_vs_tf32_distinct_by_mp() {
    let base = |mp| Contraction {
        m: SizeClass::Tiny, n: SizeClass::Large, k: SizeClass::Large, k_div: DivBucket::D16,
        batch: None, wdt: "f32".to_string(), acc: "f32".to_string(), out: "f32".to_string(), mp, sdt: None, block: None };
    let simt = key("ctr", "f32", "cuda:sm90", WorkClass::Grid, 2, vec![co4(), co4(), co4()], Reduce::None, Some(base(MathFidelity::Stable)));
    let tf32 = key("ctr", "f32", "cuda:sm90", WorkClass::Grid, 2, vec![co4(), co4(), co4()], Reduce::None, Some(base(MathFidelity::ReducedMantissa)));
    assert_token(
        "KISS-CLASSIFY-6.7-0006",
        &simt,
        "sk8|ctr|f32|cuda:sm90|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-|ctll/d16/f32/f32/f32/st",
    );
    assert_token(
        "KISS-CLASSIFY-6.7-0006",
        &tf32,
        "sk8|ctr|f32|cuda:sm90|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-|ctll/d16/f32/f32/f32/rm",
    );
    assert_ne!(simt.to_token(), tf32.to_token(), "SIMT-f32 and TF32 must not collide");
}

/// KISS-CLASSIFY-6.6-0018 (sk4, D1): the mixed-precision FP8 collision the precision
/// coordinates exist to resolve. Under sk2 these two GEMMs derived BYTE-IDENTICAL tokens
/// (operand-0 `e4m3`, no dtype in the contraction field), so a provider was forbidden
/// to register both (§6.6-0018). The `<wdt>/<acc>/<out>` coordinates make them
/// distinct — and the FP8 spelling is variant-explicit (`f8e4m3fn`, not bare `e4m3`).
#[test]
fn sk4_mixed_precision_fp8_disambiguated() {
    // E4M3 x E5M2 -> F32, f32 acc, bit-stable.
    let e4m3_f8e5m2_f32 = Contraction {
        m: SizeClass::Tiny, n: SizeClass::Large, k: SizeClass::Large, k_div: DivBucket::D16,
        batch: None, wdt: "f8e5m2".to_string(), acc: "f32".to_string(), out: "f32".to_string(),
        mp: MathFidelity::Stable, sdt: None, block: None };
    // E4M3 x E4M3 -> F16, f32 acc, bit-stable.
    let e4m3_e4m3_f16 = Contraction {
        m: SizeClass::Tiny, n: SizeClass::Large, k: SizeClass::Large, k_div: DivBucket::D16,
        batch: None, wdt: "f8e4m3fn".to_string(), acc: "f32".to_string(), out: "f16".to_string(),
        mp: MathFidelity::Stable, sdt: None, block: None };
    let a = key("ctr", "f8e4m3fn", "cuda:sm90", WorkClass::Grid, 2, vec![co4(), with_dt(co4(), "f8e5m2"), with_dt(co4(), "f32")], Reduce::None, Some(e4m3_f8e5m2_f32));
    let b = key("ctr", "f8e4m3fn", "cuda:sm90", WorkClass::Grid, 2, vec![co4(), co4(), with_dt(co4(), "f16")], Reduce::None, Some(e4m3_e4m3_f16));
    assert_token(
        "KISS-CLASSIFY-6.6-0018",
        &a,
        "sk8|ctr|f8e4m3fn|cuda:sm90|ix32|grid|r2|co/00/v4/d16/f/f8e4m3fn;co/00/v4/d16/f/f8e5m2;co/00/v4/d16/f/f32|-|ctll/d16/f8e5m2/f32/f32/st",
    );
    assert_token(
        "KISS-CLASSIFY-6.6-0018",
        &b,
        "sk8|ctr|f8e4m3fn|cuda:sm90|ix32|grid|r2|co/00/v4/d16/f/f8e4m3fn;co/00/v4/d16/f/f8e4m3fn;co/00/v4/d16/f/f16|-|ctll/d16/f8e4m3fn/f32/f16/st",
    );
    assert_ne!(a.to_token(), b.to_token(), "mixed-precision FP8 cells must not collide under sk4");
}

/// KISS-CLASSIFY-6.7-0009 (sk4): the grown contraction field declines malformed
/// precision groups with a typed decline — a dtype outside the closed set, a bad
/// `<mp>` code, and a wrong part-count (5 or 8 parts) are all rejected.
// Backs[enforced]: KISS-CLASSIFY-6.7-0006 — an unknown dtype, a bad or b-prefixed <mp>, a wrong part-count and a bad batch class in the precision group each decline.
#[test]
fn sk4_contraction_precision_group_declines() {
    // valid sk4 gem stem for mutation.
    let ok = "sk8|ctr|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-|ctll/d16/f32/f32/f32/st";
    assert!(from_token(ok).is_ok());
    // unknown dtype in the precision group (`f99` weight).
    assert_eq!(
        from_token(&ok.replace("/f32/f32/f32/st", "/f99/f32/f32/st")),
        Err(KeyDecline::UnknownDtype)
    );
    // bad `<mp>` code (`zz` — not st/rm).
    assert_eq!(
        from_token(&ok.replace("/f32/f32/f32/st", "/f32/f32/f32/zz")),
        Err(KeyDecline::BadContractionField)
    );
    // `<mp>` beginning with `b` is refused (reserved for the batch coordinate).
    assert_eq!(
        from_token(&ok.replace("/f32/f32/f32/st", "/f32/f32/f32/bs")),
        Err(KeyDecline::BadContractionField)
    );
    // wrong part-count: 5 parts (missing `<mp>`).
    assert_eq!(
        from_token(&ok.replace("/f32/f32/f32/st", "/f32/f32/f32")),
        Err(KeyDecline::BadContractionField)
    );
    // batched form parses (7 parts); a bad batch class `bx` is refused.
    assert!(from_token(&ok.replace("ctll/d16/", "ctll/d16/bm/")).is_ok());
    assert_eq!(
        from_token(&ok.replace("ctll/d16/", "ctll/d16/bx/")),
        Err(KeyDecline::BadContractionField)
    );
}

// ---- sk4 §6.7-0013 non-contraction (acc+mp) precision-field goldens ----------

/// KISS-CLASSIFY-6.7-0013 rule (a)/(b): a non-`gem` reduction whose accumulator
/// (`f32`) deviates from its compute dtype (`f16`) emits the optional-trailing
/// `<acc>/<mp>` field in the same slot the gem contraction group would occupy. The
/// math-precision here is the default `st`, but the field is still emitted because
/// the accumulator deviates — and rule (b) spells BOTH slots (`f32/st`), including
/// the default-valued mp slot. This is the non-contraction analogue of the gem
/// `<acc>`, realizing the §6.7-0012 forward requirement on the wire.
#[test]
fn test_classify_noncontraction_acc_mp_field() {
    let k = key_acc_mp(
        "rdc", "f16", WorkClass::Warp, 2, vec![co1_d8(), red_out(0x02)], Reduce::Trailing,
        Some(AccMp { acc: "f32".to_string(), mp: MathFidelity::Stable }),
    );
    assert_token(
        "KISS-CLASSIFY-6.7-0013",
        &k,
        "sk8|rdc|f16|cuda:sm89|ix32|warp|r2|co/00/v1/d8/f/f16;co/02/v1/da/f/f16|rlast|f32/st",
    );
}

/// KISS-CLASSIFY-6.7-0013 rule (a)/(b): the accumulator equals the compute dtype
/// (`f32`) but the math-precision deviates (`rm`, reduced-mantissa), so the field is
/// still emitted — extending the strict-vs-TF32 axis (§6.7-0006) to the
/// non-contraction key. Rule (b) spells both slots (`f32/rm`), including the
/// accumulator slot equal to its default. A `scn` (scan) cell carries `-` in the
/// reduce field (non-`-` is gated to `red`, §6.6-0017); the precision field is the
/// separate optional-trailing slot.
#[test]
fn sk4_noncontraction_acc_mp_deviating_precision_only() {
    let k = key_acc_mp(
        "ew1", "f32", WorkClass::Warp, 2, vec![co4(), co4()], Reduce::None,
        Some(AccMp { acc: "f32".to_string(), mp: MathFidelity::ReducedMantissa }),
    );
    assert_token(
        "KISS-CLASSIFY-6.7-0013",
        &k,
        "sk8|ew1|f32|cuda:sm89|ix32|warp|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-|f32/rm",
    );
}

/// KISS-CLASSIFY-6.7-0013 rule (c)/(e): when NEITHER coordinate deviates (accumulator
/// == compute dtype AND mp == default `st`), the field is omitted **entirely** — no
/// trailing `|`, and specifically NOT the reduce field's `-` convention (rule e).
/// A non-deviating cell is byte-identical to the pre-sk4 codec modulo dtype renames.
// Backs[enforced]: KISS-CLASSIFY-6.7-0013 — a non-deviating (acc, mp) is omitted entirely, giving a nine-field token with no trailing field.
#[test]
fn sk4_noncontraction_acc_mp_omitted_when_default() {
    let k = key_acc_mp("rdc", "f32", WorkClass::Warp, 2, vec![co1_d8(), red_out(0x03)], Reduce::All, None);
    let token = k.to_token();
    assert_eq!(token, "sk8|rdc|f32|cuda:sm89|ix32|warp|r2|co/00/v1/d8/f/f32;co/03/v1/da/f/f32|rall");
    // the omitted field means a nine-field token: no trailing precision field at all.
    assert_eq!(token.split('|').count(), 9, "rule (c)/(e): no trailing precision field");
}

/// KISS-CLASSIFY-6.7-0013 rule (d): the all-default spelling (accumulator == compute
/// dtype AND mp == default `st`) is a forbidden redundant emission and MUST be
/// rejected — a canonical producer omits the field entirely (rule c), so its
/// presence at default is invalid. Distinct from the malformed-field decline.
// Backs[enforced]: KISS-CLASSIFY-6.7-0013 — a present (acc, mp) field with both slots at default declines RedundantAccMpField while a deviating one parses.
#[test]
fn sk4_noncontraction_acc_mp_rejects_redundant_default() {
    // f32 compute, f32 accumulator, default `st` — all-default → RedundantAccMpField.
    let redundant = "sk8|rdc|f32|cuda:sm89|ix32|warp|r2|co/00/v1/d8/f/f32;co/03/v1/da/f/f32|rall|f32/st";
    assert_eq!(from_token(redundant), Err(KeyDecline::RedundantAccMpField));
    // but a deviating spelling on the same stem parses (accumulator f64 ≠ compute f32).
    let deviating = "sk8|rdc|f32|cuda:sm89|ix32|warp|r2|co/00/v1/d8/f/f32;co/03/v1/da/f/f32|rall|f64/st";
    assert!(from_token(deviating).is_ok(), "a genuinely-deviating acc+mp field must parse");
    // and a default accumulator with a deviating mp parses (mp ≠ default).
    let mp_only = "sk8|rdc|f32|cuda:sm89|ix32|warp|r2|co/00/v1/d8/f/f32;co/03/v1/da/f/f32|rall|f32/rm";
    assert!(from_token(mp_only).is_ok(), "a deviating-mp-only acc+mp field must parse");
}

/// KISS-CLASSIFY-6.7-0009/6.7-0013: the non-contraction `(acc+mp)` field declines
/// malformed spellings with typed declines — an accumulator outside the closed §6.1
/// set, a reserved accumulator, a bad `<mp>` code, and a wrong part-count (1 or 3
/// parts, incl. a contraction-shaped payload wrongly placed on a non-gem cell).
// Backs[enforced]: KISS-CLASSIFY-6.7-0013 — the (acc + mp) field must be exactly <acc>/<mp> with a closed-set accumulator and an st/rm code.
// Backs[enforced]: KISS-CLASSIFY-6.7-0009 — each malformed (acc + mp) spelling declines with a typed decline, not a panic.
#[test]
fn sk4_noncontraction_acc_mp_declines() {
    let stem = "sk8|rdc|f32|cuda:sm89|ix32|warp|r2|co/00/v1/d8/f/f32;co/03/v1/da/f/f32|rall";
    // unknown accumulator dtype.
    assert_eq!(from_token(&format!("{stem}|f99/rm")), Err(KeyDecline::UnknownDtype));
    // reserved accumulator dtype (recognized-but-reserved, distinct from unknown).
    assert_eq!(from_token(&format!("{stem}|f8e4m3fnuz/rm")), Err(KeyDecline::ReservedDtype));
    // bad `<mp>` code (`zz` — not st/rm).
    assert_eq!(from_token(&format!("{stem}|f64/zz")), Err(KeyDecline::BadAccMpField));
    // wrong part-count: 1 part (no `<mp>`).
    assert_eq!(from_token(&format!("{stem}|f64")), Err(KeyDecline::BadAccMpField));
    // wrong part-count: 3 parts.
    assert_eq!(from_token(&format!("{stem}|f64/st/x")), Err(KeyDecline::BadAccMpField));
    // a contraction-shaped payload on a non-gem cell is simply a malformed acc+mp
    // field (6 parts, not 2) — under sk4 the 10th slot IS the acc+mp field here.
    assert_eq!(
        from_token(&format!("{stem}|ctll/d16/f32/f32/f32/st")),
        Err(KeyDecline::BadAccMpField)
    );
}

// ---- §6.5-0009 vector-width derivation ---------------------------------------

/// KISS-CLASSIFY-6.5-0009: the vector-access width derivation — the byte cap, the
/// exact-modulo alignment gate, extent divisibility, the `alignment = 0` and
/// sub-byte-dtype `v1` cases, and the **zero-extent** rule (KISS #82 finding 4,
/// ruled 2026-07-23): at `E = 0` the divisibility test is *vacuously* satisfied,
/// so a naive derivation elects the largest admissible `L`; the ruled reading is
/// `v1`, consistent with §6.5-0012 bucketing `E = 0` as `da`.
#[test]
fn test_classify_vec_width_derivation() {
    let f32 = Some(4u32); // 4 storage bytes
    let f64 = Some(8u32);

    // (c) positive control: 4*4 = 16 <= cap, 256 % 16 == 0, 256 % 4 == 0 -> v4.
    assert_eq!(derive_vec_width(1, 256, f32, 256, false), VecWidth::V4);
    // byte cap: f64 v8 would be 64 bytes > 16; v2 = 16 bytes fits -> v2.
    assert_eq!(derive_vec_width(1, 256, f64, 256, false), VecWidth::V2);
    // extent divisibility: 6 is divisible by 2 but not 4 -> v2.
    assert_eq!(derive_vec_width(1, 6, f32, 256, false), VecWidth::V2);
    // odd extent divides by nothing -> v1.
    assert_eq!(derive_vec_width(1, 7, f32, 256, false), VecWidth::V1);
    // alignment = 0 (unspecified) cannot honor a packed load -> v1.
    assert_eq!(derive_vec_width(1, 256, f32, 0, false), VecWidth::V1);
    // exact-modulo alignment gate, the discriminating case (§6.5-0009): f16,
    // alignment 24. 24 % (4*2)=0 -> v4 passes; 24 % (8*2)=8 != 0 -> v8 fails, even
    // though v8 is within the f16 byte cap (8*2=16<=16). So the divisor test yields
    // v4, NOT the naive floor(24/2)=12->8 shortcut's v8 -- this is the case the
    // clause's (now-corrected) example must demonstrate, which the old f32/48 one
    // could not (for f32 the 16-byte load cap already limits the result to v4, so the
    // shortcut is capped back to v4 and never diverges).
    assert_eq!(derive_vec_width(1, 256, Some(2u32), 24, false), VecWidth::V4);
    // sub-byte dtype (storage under one byte, encoded None) -> v1.
    assert_eq!(derive_vec_width(1, 256, None, 256, false), VecWidth::V1);

    // ---- the #82 finding-4 ruling: zero-extent innermost axis -> v1 ----------
    // E = 0 satisfies "L divides E" for EVERY L, and 256 % 16 == 0, so the naive
    // reading would return v4 here (the vacuous-truth trap Fuel surfaced). The
    // ruled reading is v1: a zero-length run has nothing to load.
    assert_eq!(derive_vec_width(1, 0, f32, 256, false), VecWidth::V1, "E=0 must not vectorize");
    // ...and it holds however permissive the dtype and alignment are.
    assert_eq!(derive_vec_width(1, 0, f64, 256, false), VecWidth::V1);
    assert_eq!(derive_vec_width(1, 0, f32, 4096, false), VecWidth::V1);
    // cross-check the §6.5-0012 companion: E=0 buckets `da`, so both derivations
    // now agree that the empty case is the degenerate one, not the maximal one.
    assert_eq!(derive_div_bucket(0), DivBucket::Da);
}

// ---- §6.5-0013 vector-width derivation: forward-unit-stride precondition ------

/// KISS-CLASSIFY-6.5-0013 (`test_classify_vec_width_unit_stride`): a `vL` with
/// `L > 1` requires the innermost active axis to be forward-unit-stride; a
/// flipped (`stride = -1`) or strided (`|stride| > 1`) innermost axis derives
/// `v1` even when the byte-cap / extent / alignment tests of §6.5-0009(c) would
/// otherwise pass, and a non-power-of-two alignment gates by exact modulo.
#[test]
fn test_classify_vec_width_unit_stride() {
    // f32: 4 storage bytes; inner extent 256 (divisible by 8/4/2); alignment 256.
    let f32 = Some(4u32);

    // forward-unit-stride, no broadcast -> vectorizes (v4: 4*4=16 <= 16 byte cap,
    // 256 % 16 == 0, 256 % 4 == 0). This is the positive control.
    assert_eq!(derive_vec_width(1, 256, f32, 256, false), VecWidth::V4);

    // flipped innermost axis (stride -1): |stride| == 1 but not a forward run ->
    // v1. This is the transposed/reversed-operand trap §6.5-0013 closes.
    assert_eq!(derive_vec_width(-1, 256, f32, 256, false), VecWidth::V1);

    // NOTE on the §6.6-0007 flipped flag: it is deliberately NOT a parameter here.
    // The flag is set iff *any* axis of the operand has a negative stride, whereas
    // §6.5-0013 tests the INNERMOST axis's signed stride. An operand whose outer
    // axis is reversed but whose innermost run is forward-contiguous has the flag
    // set and still derives v4 -- gating on the flag would wrongly derive v1.
    // This derivation cannot make that mistake because it never sees the flag;
    // the hazard is for a foreign implementer reading the clause, which no test
    // here can catch. Hence the wording of §6.5-0013 rather than a case below.

    // strided innermost axis (|stride| == 2, e.g. a transpose): -> v1.
    assert_eq!(derive_vec_width(2, 256, f32, 256, false), VecWidth::V1);

    // forward-unit-stride but an axis broadcasts -> v1.
    assert_eq!(derive_vec_width(1, 256, f32, 256, true), VecWidth::V1);

    // §6.5-0009(c) exact-modulo alignment gate: alignment 48 (non-power-of-two)
    // for f32 admits v4 (48 % 16 == 0) but NOT v8 (48 % 32 != 0); a power-of-two
    // floor (A = 32) would have wrongly admitted v8.
    assert_eq!(derive_vec_width(1, 256, f32, 48, false), VecWidth::V4);

    // alignment 0 (unspecified) cannot honor a packed load -> v1.
    assert_eq!(derive_vec_width(1, 256, f32, 0, false), VecWidth::V1);

    // sub-byte dtype (storage < 1 byte) -> v1 regardless of stride/alignment.
    assert_eq!(derive_vec_width(1, 256, None, 256, false), VecWidth::V1);
}

// ---- A.2 decline vectors: structural codec rejects (§6.7-0009) ---------------

const A_GOLDEN: &str = "sk8|ew2|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-";

// Proven: KISS-CLASSIFY-6.7-0009 (subject: impl; ref: PROVEN_BATCH1.md)
#[test]
fn reject_wrong_field_count() {
    // Backs[enforced]: KISS-CLASSIFY-6.7-0009 — a wrong field count declines WrongFieldCount, never a panic.
    assert_eq!(from_token("sk8|ew2|f32"), Err(KeyDecline::WrongFieldCount { got: 3 }));
}

// Backs[enforced]: KISS-CLASSIFY-6.7-0002 — a field 0 that is not `sk` plus a version (`vv4`, `skx`) declines BadVersionPrefix.
#[test]
fn reject_bad_version_prefix() {
    // the "wall": a MALFORMED version field (no `sk` prefix) is BadVersionPrefix,
    // distinct from a well-formed-but-other version (see reject_unsupported_schema_version).
    let t = A_GOLDEN.replacen("sk8", "vv4", 1);
    assert_eq!(from_token(&t), Err(KeyDecline::BadVersionPrefix));
    // a non-numeric remainder after `sk` is likewise the wall.
    let t2 = A_GOLDEN.replacen("sk8", "skx", 1);
    assert_eq!(from_token(&t2), Err(KeyDecline::BadVersionPrefix));
}

/// KISS-CLASSIFY-6.7-0015: the version-field decline splits, on the §6.1-0001
/// recognized-vs-unknown model, into a SIGNPOST and a WALL. A well-formed CANONICAL
/// version that isn't this build's is UnsupportedSchemaVersion{got} — a recognized
/// token from another schema, so a consumer re-derives rather than treating it as
/// garbage. A malformed field (no `sk`, non-numeric, or a non-canonical leading zero)
/// is BadVersionPrefix — not a token. The split is what makes the §6.7-0014 MAY-arm
/// safe in both directions.
#[test]
fn test_classify_unsupported_schema_version() {
    // signpost: a well-formed CANONICAL other version → UnsupportedSchemaVersion{got}.
    assert_eq!(
        from_token(&A_GOLDEN.replacen("sk8", "sk9", 1)),
        Err(KeyDecline::UnsupportedSchemaVersion { got: 9 })
    );
    assert_eq!(
        from_token(&A_GOLDEN.replacen("sk8", "sk3", 1)),
        Err(KeyDecline::UnsupportedSchemaVersion { got: 3 })
    );
    // wall: a malformed version field stays BadVersionPrefix, NOT the signpost —
    // no `sk` prefix, a non-numeric remainder, or the non-canonical leading zero.
    assert_eq!(from_token(&A_GOLDEN.replacen("sk8", "vv4", 1)), Err(KeyDecline::BadVersionPrefix));
    assert_eq!(from_token(&A_GOLDEN.replacen("sk8", "skx", 1)), Err(KeyDecline::BadVersionPrefix));
    assert_eq!(from_token(&A_GOLDEN.replacen("sk8|", "sk04|", 1)), Err(KeyDecline::BadVersionPrefix));
}

/// KISS-CLASSIFY-6.7-0014: a build MAY retain a bounded `sk3` decoder arm through the
/// `sk4` series but MUST retire it by `sk5`; a consumer MUST NOT rely on
/// cross-implementation `sk3` acceptance. This REFERENCE build ships NO `sk3` arm, so
/// it declines a well-formed `sk3` token — the conformant no-arm choice — and does so
/// with the signpost (UnsupportedSchemaVersion), telling a consumer to re-derive.
#[test]
fn test_classify_no_sk3_decoder_arm() {
    let sk3 = A_GOLDEN.replacen("sk8", "sk3", 1);
    // ships no accept-both arm: the sk3 token is NOT decoded, it is declined …
    assert_eq!(from_token(&sk3), Err(KeyDecline::UnsupportedSchemaVersion { got: 3 }));
    // … and specifically NOT accepted as if it were sk4 (no silent cross-vocab decode).
    assert!(from_token(&sk3).is_err(), "reference build must not accept a persisted sk3 token");
}

// Backs[enforced]: KISS-CLASSIFY-6.7-0005 — a field-8 spelling outside the four reduce values declines BadReduceField.
#[test]
fn reject_bad_reduce_field() {
    // KISS-CLASSIFY-6.7-0005 — a field-8 spelling outside the four reduce values declines BadReduceField (second backing).
    let t = format!("{}zzz", A_GOLDEN.strip_suffix('-').unwrap());
    assert_eq!(from_token(&t), Err(KeyDecline::BadReduceField));
}

// Backs[enforced]: KISS-CLASSIFY-6.7-0010 — an uppercase hex broadcast mask (`FF`) declines UppercaseOrWidthHex.
#[test]
fn reject_uppercase_hex_mask() {
    // KISS-CLASSIFY-6.7-0010 — an uppercase hex mask declines UppercaseOrWidthHex (second backing).
    // §6.7-0010: masks must be lowercase, 2 digits — a `FF` broadcast mask is refused.
    let t = A_GOLDEN.replacen("co/00/", "co/FF/", 1);
    assert_eq!(from_token(&t), Err(KeyDecline::UppercaseOrWidthHex));
}

// Backs[enforced]: KISS-CLASSIFY-6.7-0004 — an operand sub-key with an unknown contig code declines BadOperandSubKey.
#[test]
fn reject_bad_operand_subkey() {
    // KISS-CLASSIFY-6.7-0004 — a malformed operand sub-key declines BadOperandSubKey (second backing).
    let t = A_GOLDEN.replacen("co/00/v4/d16/f", "zz/00/v4/d16/f", 1); // unknown contig code
    assert_eq!(from_token(&t), Err(KeyDecline::BadOperandSubKey));
}

// Backs[enforced]: KISS-CLASSIFY-6.7-0003 — a work-class code outside warp/block/grid in field 5 declines BadWorkClass.
#[test]
fn reject_bad_work_class() {
    // KISS-CLASSIFY-6.7-0003 — an unknown work-class code in field 5 declines BadWorkClass (second backing).
    let t = A_GOLDEN.replacen("|grid|", "|foo|", 1);
    assert_eq!(from_token(&t), Err(KeyDecline::BadWorkClass));
}

// Backs[enforced]: KISS-CLASSIFY-6.7-0003 — a non-decimal rank (`rX`) in field 6 declines BadRank.
#[test]
fn reject_bad_rank() {
    // KISS-CLASSIFY-6.7-0003 — a non-decimal rank in field 6 declines BadRank (second backing).
    let t = A_GOLDEN.replacen("|r2|", "|rX|", 1);
    assert_eq!(from_token(&t), Err(KeyDecline::BadRank));
}

// Proven: KISS-CLASSIFY-6.5-0006 (subject: impl; ref: PROVEN_BATCH1.md)
#[test]
fn reject_unknown_cell_class() {
    // Backs[enforced]: KISS-CLASSIFY-6.5-0006 — a non-member op-family declines UnknownCellClass.
    // A.2 decline vector: `sk8|zzz|f32|…` — op-family outside the closed §6.5-0006 set.
    let t = A_GOLDEN.replacen("|ew2|", "|zzz|", 1);
    assert_eq!(from_token(&t), Err(KeyDecline::UnknownCellClass));
}

// Proven: KISS-CLASSIFY-6.1-0001 (subject: impl; ref: PROVEN_BATCH1.md)
#[test]
fn reject_unknown_dtype() {
    // Backs[enforced]: KISS-CLASSIFY-6.1-0001 — a dtype outside the closed set declines UnknownDtype.
    // A.2 decline vector: `sk8|ew2|f99|…` — dtype outside the closed §6.1 set.
    let t = A_GOLDEN.replacen("|f32|", "|f99|", 1);
    assert_eq!(from_token(&t), Err(KeyDecline::UnknownDtype));
}

#[test]
fn accepts_every_closed_cell_class_and_dtype() {
    // Backs[enforced]: KISS-CLASSIFY-6.1-0001 (acceptance half only) — every closed-set dtype token is
    // accepted and each reserved one declines ReservedDtype. Does NOT cover the set's CONTENTS:
    // this loops `DTYPES` while `from_token` checks `DTYPES.contains(..)` — a self-comparison
    // (the #191 tautology shape), so it cannot detect the closed vocabulary changing. `kiss_tables`
    // remains the only check that the set is exactly the pinned one; this is NOT a full
    // lint->harness substitution (cf. #263 op-family-domain neighbourhood).
    // every one of the 24 op-family codes and 24 dtype tokens is recognized
    for fam in CELL_CLASSES {
        let t = A_GOLDEN.replacen("|ew2|", &format!("|{fam}|"), 1);
        assert_ne!(from_token(&t), Err(KeyDecline::UnknownCellClass), "op-family {fam} rejected");
    }
    for dt in DTYPES {
        let t = A_GOLDEN.replacen("|f32|", &format!("|{dt}|"), 1);
        if RESERVED_DTYPES.contains(&dt) {
            // in the closed vocabulary — recognized on parse — but reserved:
            // use typed-declines at this schema version (§6.1-0001).
            assert_eq!(from_token(&t), Err(KeyDecline::ReservedDtype), "reserved dtype {dt}");
        } else {
            assert_ne!(from_token(&t), Err(KeyDecline::UnknownDtype), "dtype {dt} rejected");
            assert_ne!(from_token(&t), Err(KeyDecline::ReservedDtype), "active dtype {dt} declined as reserved");
        }
    }
}

// Proven: KISS-CLASSIFY-6.5-0007 (subject: impl; ref: PROVEN_BATCH1.md)
#[test]
fn test_classify_work_class_element_count() {
    // Backs[enforced]: KISS-CLASSIFY-6.5-0007 — derive_work_class returns warp/block/grid per the <=32 / <=1024 element-count boundaries.
    // §6.5-0010 + §6.6-0013 (backs the clause; KISS #82 finding 2 ruling, 2026-07-23):
    // the work-class total element count is the FRAME-MAX — the product over the
    // iteration-frame axes of each axis's max extent across operands — NOT the output
    // operand's frame. Boundaries §6.5-0007: <=32 warp, <=1024 block, else grid.

    // The disambiguating cell the ruling asks for: a `gem` whose two readings land in
    // DIFFERENT buckets. lhs[M,K]=[8,4096], rhs[K,N]=[4096,8], out[M,N]=[8,8].
    //   frame-max (all rank 2, right-aligned): axis0 = max(8,4096,8) = 4096,
    //                                          axis1 = max(4096,8,8) = 4096
    //     => 4096 * 4096 = 16_777_216  (> 1024)            => grid    <- RULED reading
    //   output-frame (out only): 8 * 8 = 64  (in 33..=1024) => block  <- REJECTED reading
    // The two readings genuinely diverge, so this golden forces any implementation
    // (incl. Baracuda at the next regen) to reveal which one it computes.
    let lhs = [8i64, 4096];
    let rhs = [4096i64, 8];
    let out = [8i64, 8];
    assert_eq!(
        work_class_element_count(&[&lhs, &rhs, &out]),
        16_777_216,
        "frame-max element count for the skinny-output gem cell"
    );
    assert_eq!(derive_work_class(&[&lhs, &rhs, &out]), WorkClass::Grid, "frame-max => grid");
    // prove the rejected output-frame reading really would disagree:
    assert_eq!(derive_work_class(&[&out]), WorkClass::Block, "output-frame alone => block (the rejected reading)");

    // Second disambiguating cell — catches the OPERAND-0-NUMEL reading (distinct from
    // the output-frame reading above). A gem lhs[M,K]=[8,8], rhs[K,N]=[8,4096],
    // out[M,N]=[8,4096]:
    //   frame-max: axis0 = max(8,8,8) = 8, axis1 = max(8,4096,4096) = 4096
    //     => 8 * 4096 = 32768 (> 1024)          => grid   <- RULED reading
    //   operand-0 (lhs) numel: 8 * 8 = 64  (33..=1024)  => block  <- a REJECTED reading
    //   output-frame (out): 8 * 4096 = 32768            => grid   (agrees here — so this
    //     cell does NOT catch output-frame; the first cell does. The two cells together
    //     pin frame-max against BOTH the output-frame and operand-0-numel readings.)
    // Operand-0-numel diverges from frame-max whenever operand-0 is not the frame-
    // defining operand — here lhs is small on the N axis that rhs/out make large.
    let g2_lhs = [8i64, 8];
    let g2_rhs = [8i64, 4096];
    let g2_out = [8i64, 4096];
    assert_eq!(work_class_element_count(&[&g2_lhs, &g2_rhs, &g2_out]), 32_768, "frame-max mixes the large N axis in");
    assert_eq!(derive_work_class(&[&g2_lhs, &g2_rhs, &g2_out]), WorkClass::Grid, "frame-max => grid");
    assert_eq!(derive_work_class(&[&g2_lhs]), WorkClass::Block, "operand-0 (lhs) numel alone => block (a rejected reading)");

    // Appendix A.1 skinny-decode cell: here both readings bucket the same (grid), so it
    // does NOT disambiguate — pinned to lock the frame-max VALUE (4096*4096), not 8*4096.
    let a1_lhs = [8i64, 4096];
    let a1_rhs = [4096i64, 4096];
    let a1_out = [8i64, 4096];
    assert_eq!(work_class_element_count(&[&a1_lhs, &a1_rhs, &a1_out]), 16_777_216);
    assert_eq!(derive_work_class(&[&a1_lhs, &a1_rhs, &a1_out]), WorkClass::Grid);

    // §6.5-0007 boundary cells (single-operand frames): exact thresholds.
    assert_eq!(derive_work_class(&[&[32i64]]), WorkClass::Warp, "32 is the warp ceiling");
    assert_eq!(derive_work_class(&[&[33i64]]), WorkClass::Block, "33 crosses to block");
    assert_eq!(derive_work_class(&[&[1024i64]]), WorkClass::Block, "1024 is the block ceiling");
    assert_eq!(derive_work_class(&[&[1025i64]]), WorkClass::Grid, "1025 crosses to grid");

    // right-alignment: a lower-rank operand broadcasts on the leading frame axis
    // (contributes extent 1), so [4,8] vs [8] => axis0 max(4,1)=4, axis1 max(8,8)=8 => 32.
    assert_eq!(work_class_element_count(&[&[4i64, 8], &[8i64]]), 32);
    assert_eq!(derive_work_class(&[&[4i64, 8], &[8i64]]), WorkClass::Warp);
}

// Backs[enforced]: KISS-CLASSIFY-6.6-0008
#[test]
fn test_classify_broadcast_axis_mask() {
    // KISS-CLASSIFY-6.6-0008: the broadcast-axis mask is a bitmask over iteration-frame
    // axes (§6.6-0013), bit `i` (LSB = axis 0, outermost-first §6.3-0011) set iff frame
    // axis `i` has extent > 1 AND this operand's stride there is 0. The load-bearing
    // guard is `extent > 1` — the mask is NOT "any zero stride sets the bit".

    // THE disambiguating cell the clause names. A size-1 leading axis carries stride
    // 0 legitimately (there is nothing to walk), so extents [1,256] strides [0,1]
    // MUST yield mask 0 — NOT 0b01. The naive "any zero stride" impl sets bit 0 here
    // and is caught: axis0 has extent 1 (not > 1), axis1 has stride 1 (not 0), so
    // neither axis broadcasts.
    assert_eq!(
        derive_bcast_mask(&[1, 256], &[0, 1]),
        0b00,
        "KISS-CLASSIFY-6.6-0008: size-1 axis with stride 0 is NOT a broadcast — the naive any-zero-stride impl wrongly returns 0b01"
    );

    // The genuine broadcast: same layout but the leading axis is REAL (extent 256)
    // and the operand refuses to walk it (stride 0) — bit 0 set.
    assert_eq!(
        derive_bcast_mask(&[256, 256], &[0, 1]),
        0b01,
        "a real (extent>1) axis with stride 0 IS a broadcast — bit 0 set"
    );

    // Bit position tracks the axis index (LSB = axis 0). A broadcast on the inner
    // axis (axis 1) sets bit 1, not bit 0 — catches a reversed bit order.
    assert_eq!(derive_bcast_mask(&[256, 256], &[1, 0]), 0b10, "inner-axis broadcast sets bit 1");
    // Both real axes broadcasting sets both bits.
    assert_eq!(derive_bcast_mask(&[256, 256], &[0, 0]), 0b11, "both real axes broadcast");
    // A fully-walked operand (no zero stride) has an empty mask.
    assert_eq!(derive_bcast_mask(&[256, 256], &[256, 1]), 0b00, "no broadcast axis => empty mask");
    // Every axis size-1: no bit is ever set even though every stride is 0.
    assert_eq!(derive_bcast_mask(&[1, 1], &[0, 0]), 0b00, "all size-1 axes never set a bit even at stride 0");

    // MAX_RANK bound (§6.6-0008: a single byte suffices). Axis 0 at full rank 8 sets
    // the LSB; axis 7 (the highest representable) sets the MSB — the whole mask still
    // fits one byte.
    assert_eq!(
        derive_bcast_mask(&[2, 2, 2, 2, 2, 2, 2, 2], &[0, 1, 2, 4, 8, 16, 32, 64]),
        0b0000_0001,
        "axis-0 broadcast at full rank 8 sets bit 0"
    );
    assert_eq!(
        derive_bcast_mask(&[2, 2, 2, 2, 2, 2, 2, 2], &[1, 2, 4, 8, 16, 32, 64, 0]),
        0b1000_0000,
        "axis-7 (highest representable) broadcast sets the MSB (bit 7)"
    );

    // Consistency with derive_layout_tag part (1): a non-empty mask iff the layout tag
    // is Broadcast — the two use the identical extent>1 && stride==0 predicate
    // (§6.5-0002 vs §6.6-0008), so they can never disagree on whether ANY axis
    // broadcasts.
    assert_ne!(derive_bcast_mask(&[256, 256], &[0, 1]), 0);
    assert_eq!(derive_layout_tag(&[256, 256], &[0, 1]), Contig::Broadcast);
    assert_eq!(derive_bcast_mask(&[1, 256], &[0, 1]), 0);
    assert_ne!(derive_layout_tag(&[1, 256], &[0, 1]), Contig::Broadcast);
    // sk5 (#520, §6.6-0008): an OWN axis of extent 1 has stride 0 for the mask test
    // WHATEVER stride the descriptor records for it — a unit axis is never stepped, so its
    // stride is arbitrary and the bit must not depend on it. Frame [128, 256]; an operand
    // `[1, 256]` records stride 256 (a slice of a wider buffer) in one framework and stride
    // 0 (a broadcast view) in another; both are the SAME tensor and MUST derive the SAME
    // mask `0b01`. At sk4 the first spelled `00` and the second `01` — two tokens.
    let frame = [128i64, 256];
    assert_eq!(
        derive_bcast_mask_in_frame(&[1, 256], &[256, 1], &frame),
        0b01,
        "KISS-CLASSIFY-6.6-0008: an extent-1 own axis with a non-zero recorded stride must set its bit (frame extent 128 > 1)"
    );
    assert_eq!(
        derive_bcast_mask_in_frame(&[1, 256], &[0, 1], &frame),
        derive_bcast_mask_in_frame(&[1, 256], &[256, 1], &frame),
        "KISS-CLASSIFY-6.6-0008: the mask depends on the recorded stride of a unit axis (the sk4 two-spellings defect)"
    );
    // The guard is unchanged where the FRAME extent is 1: a unit axis in a unit frame axis
    // sets nothing, whatever its stride (no over-broadcast).
    assert_eq!(derive_bcast_mask_in_frame(&[1, 256], &[256, 1], &[1, 256]), 0b00);
    // A real own axis walked with a non-zero stride is still not a broadcast.
    assert_eq!(derive_bcast_mask_in_frame(&[128, 256], &[256, 1], &frame), 0b00);

    // The A.1 KEEPDIM reduction OUTPUTS are exactly this case (§6.6-0009 folds each reduced axis
    // to an own extent-1 axis under a frame extent > 1), so their masks are NOT 00: the golden
    // reduction vectors were first minted with `00` and had to be re-derived (Fuel, #535 review).
    assert_eq!(derive_bcast_mask_in_frame(&[4, 1], &[1, 1], &[4, 8]), 0b10, "[4,8] -> [4,1]: axis 1 folded");
    assert_eq!(derive_bcast_mask_in_frame(&[1, 1], &[1, 1], &[4, 8]), 0b11, "[4,8] -> [1,1]: both axes folded");
    assert_eq!(derive_bcast_mask_in_frame(&[1], &[1], &[8]), 0b01, "[8] -> [1]");
    assert_eq!(
        derive_bcast_mask_in_frame(&[2, 1, 3, 1], &[3, 3, 1, 1], &[2, 4, 3, 5]),
        0b1010,
        "[2,4,3,5] -> [2,1,3,1]: axes 1 and 3 folded"
    );
}

// Backs[enforced]: KISS-CLASSIFY-6.1-0001 — a reserved dtype in any dtype position declines ReservedDtype, distinct from the UnknownDtype of the retired bare spelling.
#[test]
fn reserved_fnuz_dtypes_typed_decline() {
    // KISS-CLASSIFY-6.1-0001 — the reserved fnuz dtypes decline ReservedDtype, distinct from unknown (second backing).
    // §6.1-0001: `f8e4m3fnuz`/`f8e5m2fnuz` are IN the closed vocabulary (their
    // spellings pinned now so a byte-incompatible variant can never squat on
    // them) but reserved — recognized on parse, distinct from an unknown token,
    // and their use typed-declines at this schema version. Cross-implementation
    // seam: Baracuda's reader declines them identically (PR #81 review note).
    for dt in RESERVED_DTYPES {
        let t = A_GOLDEN.replacen("|f32|", &format!("|{dt}|"), 1);
        assert_eq!(from_token(&t), Err(KeyDecline::ReservedDtype), "{dt} in the dtype field");
    }
    // the retired bare spelling stays an UNKNOWN token — the two declines differ.
    let bare = A_GOLDEN.replacen("|f32|", "|e4m3|", 1);
    assert_eq!(from_token(&bare), Err(KeyDecline::UnknownDtype));
    // a reserved spelling inside the gem precision group declines the same way.
    let gem = "sk8|ctr|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-|ctll/d16/f32/f8e4m3fnuz/f32/st";
    assert_eq!(from_token(gem), Err(KeyDecline::ReservedDtype));
}

// Backs[enforced]: KISS-CLASSIFY-6.7-0005 — a producer emits `rall` / `rlast` for the all-axes and trailing cases, never an x<hh> bitmask.
#[test]
fn producer_emits_rall_not_equivalent_mask() {
    // §6.7-0005: the all-axes and trailing cases MUST serialize as rall / rlast,
    // never the equivalent x<hh> bitmask.
    let all = key("rdc", "f32", "cuda:sm89", WorkClass::Warp, 2, vec![co4(), co4()], Reduce::All, None);
    assert!(all.to_token().ends_with("|rall"));
    let last = key("rdc", "f32", "cuda:sm89", WorkClass::Warp, 2, vec![co4(), co4()], Reduce::Trailing, None);
    assert!(last.to_token().ends_with("|rlast"));
}

// ---- §6.4 / §6.7 / §6.8 codec bounds: a reader MUST reject a malformed key -----
// Each of the four below caught a real hole in the shipped from_token: it parsed
// the malformed token as valid. The reference reader is now a validating reader.

/// KISS-CLASSIFY-6.4-0004 (`test_classify_structure_key_token_length_bound`): a
/// reader MUST reject a token of length 0 or > MAX_STRUCTURE_KEY_LEN (4096), and
/// on the O(1) byte length before allocating on it. Catches a reader that splits
/// first and parses an attacker-sized token (the previous one did).
#[test]
fn test_classify_structure_key_token_length_bound() {
    assert_eq!(MAX_STRUCTURE_KEY_LEN, 4096);
    assert_eq!(from_token(""), Err(KeyDecline::TokenLengthOutOfBound { len: 0 }));
    let too_long = "x".repeat(MAX_STRUCTURE_KEY_LEN + 1);
    assert_eq!(
        from_token(&too_long),
        Err(KeyDecline::TokenLengthOutOfBound { len: 4097 })
    );
    // the canonical golden is well within bound and still parses.
    assert!(from_token(A_GOLDEN).is_ok());
}

/// KISS-CLASSIFY-6.4-0002 (`test_classify_max_operands_is_16`): a reader MUST
/// reject a key declaring more than MAX_OPERANDS (16) per-operand sub-keys. Catches
/// a reader that `split(';').collect()`s an unbounded operand vector.
#[test]
fn test_classify_max_operands_is_16() {
    assert_eq!(MAX_OPERANDS, 16);
    let with = |n: usize| {
        let ops = std::iter::repeat("co/00/v4/d16/f/f32").take(n).collect::<Vec<_>>().join(";");
        A_GOLDEN.replacen("co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32", &ops, 1)
    };
    // one past the bound is a typed decline, not a truncation.
    assert_eq!(from_token(&with(17)), Err(KeyDecline::TooManyOperands { got: 17 }));
    // exactly 16 is accepted (the boundary is not over-tight) ...
    assert!(from_token(&with(16)).is_ok());
    // ... and so are the counts the sk6 limit of 8 refused: a reader still capped at 8 fails here.
    assert!(from_token(&with(9)).is_ok());
    assert!(from_token(&with(15)).is_ok());
}

/// KISS-CLASSIFY-6.8-0001 (`test_classify_target_token_grammar`): target_capability
/// MUST be `<namespace>:<capability-set>` — exactly one `:`, both parts non-empty.
/// Catches a reader that copies field 3 unchecked (the previous one did): a bare
/// `cuda` with no capability set would pass and later fail to select a kernel.
#[test]
fn test_classify_target_token_grammar() {
    for bad in ["cuda", "cuda:sm89:extra", ":sm89", "cuda:"] {
        let t = A_GOLDEN.replacen("cuda:sm89", bad, 1);
        assert_eq!(from_token(&t), Err(KeyDecline::BadTargetGrammar), "accepted `{bad}`");
    }
    assert!(from_token(A_GOLDEN).is_ok()); // `cuda:sm89` is well-formed
}

/// KISS-CLASSIFY-6.7-0002 (`test_classify_token_version_prefix`): field 0 is `sk`
/// followed by the canonical decimal version. Catches a reader that `parse::<u32>()`s
/// the version (accepting the non-canonical `sk04`, which parses to 4).
// Backs[enforced]: KISS-CLASSIFY-6.7-0002
#[test]
fn test_classify_token_version_prefix() {
    // non-canonical leading-zero `sk04` is the WALL (BadVersionPrefix): a bare
    // parse::<u32>() would accept it as 4 — the load-bearing guard §6.7-0015 keeps.
    assert_eq!(
        from_token(&A_GOLDEN.replacen("sk8|", "sk04|", 1)),
        Err(KeyDecline::BadVersionPrefix)
    );
    // a well-formed CANONICAL other version `sk9` is the SIGNPOST
    // (UnsupportedSchemaVersion), not the wall — §6.7-0015 recognized-vs-malformed split.
    assert_eq!(
        from_token(&A_GOLDEN.replacen("sk8|", "sk9|", 1)),
        Err(KeyDecline::UnsupportedSchemaVersion { got: 9 })
    );
    assert!(from_token(A_GOLDEN).is_ok()); // `sk4` is canonical
}

/// KISS-CLASSIFY-6.6-0010 (`test_classify_contraction_field_optional`): the
/// contraction field is present IFF cell_class == gem. A reader MUST reject a
/// 10-field non-gem token and a 9-field gem token with a typed decline. Catches a
/// reader that does not cross-check family vs contraction presence (the shipped
/// from_token parsed both as valid).
#[test]
fn test_classify_contraction_field_optional() {
    let gem = A_GOLDEN.replacen("|ew2|", "|ctr|", 1);
    // gem WITH contraction (10 fields) — the only valid gem form (sk4 precision group).
    let gem_10 = format!("{gem}|ctll/d16/f32/f32/f32/st");
    assert!(from_token(&gem_10).is_ok(), "valid gem+contraction rejected");
    // gem WITHOUT contraction (9 fields) — must be rejected (ContractionPresenceMismatch
    // now fires ONLY on this arm: a gem cell missing its mandatory precision field).
    assert_eq!(from_token(&gem), Err(KeyDecline::ContractionPresenceMismatch));
    // non-gem (bin) WITH a contraction-shaped 10th field — under sk4 the 10th slot of a
    // non-gem cell IS the `(acc+mp)` field (§6.7-0013), so a 6-part contraction payload
    // is simply a malformed acc+mp field (not 2 parts) → BadAccMpField. The pre-sk4
    // "non-gem carrying the contraction field" framing is obsolete: the op-family now
    // decides what the 10th field *is*, not merely whether it may be present.
    let bin_10 = format!("{A_GOLDEN}|ctll/d16/f32/f32/f32/st");
    assert_eq!(from_token(&bin_10), Err(KeyDecline::BadAccMpField));
    // non-gem (bin) WITHOUT a trailing field (9 fields) — the base codec, accepted.
    assert!(from_token(A_GOLDEN).is_ok());
}

/// KISS-CLASSIFY-6.6-0017 (`test_classify_reduce_field_cell_class_gated`): the
/// reduce field is non-`-` ONLY for a reduction cell (cell_class == red); every
/// other family MUST carry `-`. A reader MUST reject a non-`red` token whose
/// reduce field is not `-` with a typed decline. Catches a reader that parses the
/// reduce field without gating it on cell_class (the shipped from_token did).
#[test]
fn test_classify_reduce_field_cell_class_gated() {
    let stem = A_GOLDEN.strip_suffix('-').unwrap(); // "...|"
    // a non-red (bin) cell carrying any non-`-` reduce value is rejected.
    for r in ["rall", "rlast", "x0a"] {
        let t = format!("{stem}{r}");
        assert_eq!(
            from_token(&t),
            Err(KeyDecline::ReduceNotGatedToRdc),
            "non-red cell accepted reduce `{r}`"
        );
    }
    // a non-red cell with `-` is the base form, accepted.
    assert!(from_token(A_GOLDEN).is_ok());
    // an rdc cell carries the same reduce values legitimately. `x01` (not the out-of-range
    // `x0a`) is a well-formed canonical subset at A_GOLDEN's rank 2: it reduces axis 0
    // only — neither all-axes (rall), the lone trailing axis (rlast), nor empty (`-`) —
    // so it is the one bitmask spelling that survives §6.6-0009 canonicalization here.
    let red_stem = stem.replacen("|ew2|", "|rdc|", 1);
    for r in ["rall", "rlast", "x01"] {
        let t = format!("{red_stem}{r}");
        assert!(from_token(&t).is_ok(), "rdc cell rejected reduce `{r}`");
    }
    // sk5 (§6.6-0017, "iff"): an rdc cell with the empty reduced set `-` is the
    // not-a-reduction case and declines — the gate is two-directional.
    assert_eq!(
        from_token(&format!("{red_stem}-")),
        Err(KeyDecline::RdcWithoutReduce),
        "an rdc cell carrying `-` was accepted"
    );
}

/// KISS-CLASSIFY-6.7-0005 / -6.6-0009 (#160): field 8 MUST be one of the four canonical
/// spellings `-` / `rall` / `rlast` / `x<hh>`, and an `x<hh>` bitmask is legal ONLY when its
/// reduced-axis set has no shorter canonical spelling for the cell's rank. A reader MUST
/// reject an `x<hh>` that re-encodes the empty set (`-`), the all-axes set (`rall`), or the
/// lone innermost axis (`rlast`) with a typed decline (`NonCanonicalReduceField`) — kept
/// DISTINCT from an out-of-range bit (index ≥ rank), which is `BadReduceField` (§6.7-0009).
///
/// These are the paired flips for `validate_reduce_mask`: delete that guard and every `Err`
/// below becomes `Ok` (a sentinel-overloading token would round-trip silently). The five
/// declining tokens are the exact literals published as decline vectors in
/// `structure_key_vectors.json`, so this test and the artifact move together.
// Backs[enforced]: KISS-CLASSIFY-6.7-0005 — an x<hh> with a shorter canonical spelling (x03, x02, x00, rank-1 x01, rank-0 rall) declines NonCanonicalReduceField.
// Backs[enforced]: KISS-CLASSIFY-6.7-0009 — an out-of-range mask bit (x04 at rank 2, rank-0 rlast) declines BadReduceField, distinct from the non-canonical decline.
#[test]
fn test_classify_noncanonical_reduce_mask_declines() {
    // all-axes at rank 2 (bits 0,1) — MUST be rall, never x03.
    assert_eq!(
        from_token("sk8|rdc|f32|cuda:sm89|ix32|warp|r2|co/00/v1/d8/f/f32;co/00/v1/da/f/f32|x03"),
        Err(KeyDecline::NonCanonicalReduceField)
    );
    // lone innermost axis at rank 2 (bit 1) — MUST be rlast, never x02.
    assert_eq!(
        from_token("sk8|rdc|f32|cuda:sm89|ix32|warp|r2|co/00/v1/d8/f/f32;co/00/v1/da/f/f32|x02"),
        Err(KeyDecline::NonCanonicalReduceField)
    );
    // empty set — that is not a reduction; MUST be `-`, never x00.
    assert_eq!(
        from_token("sk8|rdc|f32|cuda:sm89|ix32|warp|r2|co/00/v1/d8/f/f32;co/00/v1/da/f/f32|x00"),
        Err(KeyDecline::NonCanonicalReduceField)
    );
    // rank 1: all-axes and the lone trailing axis coincide (both are bit 0). §6.6-0009 ties
    // that to `rall`, so `x01` at rank 1 is non-canonical — the tie has one winner, not x<hh>.
    assert_eq!(
        from_token("sk8|rdc|f32|cuda:sm89|ix32|warp|r1|co/00/v1/d8/f/f32;co/00/v1/da/f/f32|x01"),
        Err(KeyDecline::NonCanonicalReduceField)
    );
    // out-of-range: bit 2 set at rank 2 (only axes 0,1 exist). A DIFFERENT producer bug from a
    // sentinel overload — kept discriminable so a consumer can tell "wrong spelling of a real
    // set" from "a set that cannot exist for this rank." §6.7-0009.
    assert_eq!(
        from_token("sk8|rdc|f32|cuda:sm89|ix32|warp|r2|co/00/v1/d8/f/f32;co/00/v1/da/f/f32|x04"),
        Err(KeyDecline::BadReduceField)
    );
    // rank 0 (scalar): no axis to reduce, so ONLY `-` is valid. The `rall`/`rlast` SENTINELS are
    // not `Reduce::Subset`, so they bypass `validate_reduce_mask` and are caught by a separate
    // rank-0 guard. THESE ARE THAT GUARD'S OWN FLIPS — every Subset-arm assertion above stays
    // green if the rank-0 guard is deleted, so the guard would be untested without them. And the
    // two SPLIT on §6.6-0009's real-set-vs-cannot-exist axis, NOT to one code:
    //   * `rall` = the full set of ZERO axes = the empty set — a real set spelled wrong that `-`
    //     owns → NonCanonicalReduceField, exactly x00's shape;
    //   * `rlast` = a lone innermost axis that does not exist at rank 0 — a set that cannot exist
    //     for the rank → BadReduceField, exactly x04@r2's out-of-range shape.
    let rall_r0 = from_token("sk8|rdc|f32|cuda:sm89|ix32|warp|r0|co/00/v1/d8/f/f32;co/00/v1/da/f/f32|rall");
    let rlast_r0 = from_token("sk8|rdc|f32|cuda:sm89|ix32|warp|r0|co/00/v1/d8/f/f32;co/00/v1/da/f/f32|rlast");
    assert_eq!(rall_r0, Err(KeyDecline::NonCanonicalReduceField));
    assert_eq!(rlast_r0, Err(KeyDecline::BadReduceField));
    // The discriminability §6.7-0005 / §6.6-0009 demand OF THIS PAIR — asserted on the two
    // sentinel OUTCOMES, not on two enum variants (which are distinct by construction and prove
    // nothing). This is the guard that fails if the two rank-0 arms are ever merged to one code.
    assert_ne!(rall_r0, rlast_r0);
    // boundary: `-` is the ONE valid rank-0 reduce (built at runtime, not a source literal).
    let ok_r0 =
        "sk8|rdc|f32|cuda:sm89|ix32|warp|r0|co/00/v1/d8/f/f32;co/00/v1/da/f/f32|rall"
            .replace("|rdc|", "|ew2|") // a rank-0 NON-reduction: an `rdc` cell cannot carry `-` (§6.6-0017)
            .replace("|rall", "|-");
    assert!(from_token(&ok_r0).is_ok(), "rank-0 `-` (no reduction) must parse");
    // BOUNDARY (guard discriminates, does not over-reject): a genuine partial reduction that
    // has NO shorter canonical spelling survives. At rank 2, reducing axis 0 only (bit 0) is
    // neither all-axes (x03), the lone trailing axis (x02), nor empty — so `x01` is the correct
    // accepted x<hh> spelling. Built at runtime so it is not a source literal the artifact-
    // superset scanner would require as a vector.
    let survives =
        "sk8|rdc|f32|cuda:sm89|ix32|warp|r2|co/00/v1/d8/f/f32;co/00/v1/da/f/f32|x03".replace("|x03", "|x01");
    assert!(
        from_token(&survives).is_ok(),
        "a partial reduction with no shorter canonical spelling must parse as x<hh>"
    );
}

/// KISS-CLASSIFY-7.1-0002 (`test_classify_unclaimed_input_typed_decline`): every
/// unrecognized or out-of-range input yields a typed decline (an Err), never a
/// panic / OOB read. Each arm catches a reader that would silently ACCEPT (return
/// Ok for) that malformed input. (The "collapsed reduction" arm of §7.1-0002 is a
/// derivation-side concern, not a from_token token defect, and is out of scope for
/// the token reader tested here.)
#[test]
fn test_classify_unclaimed_input_typed_decline() {
    // unknown dtype
    assert_eq!(
        from_token(&A_GOLDEN.replacen("|f32|", "|f99|", 1)),
        Err(KeyDecline::UnknownDtype)
    );
    // unknown op-family
    assert_eq!(
        from_token(&A_GOLDEN.replacen("|ew2|", "|zzz|", 1)),
        Err(KeyDecline::UnknownCellClass)
    );
    // over-MAX_RANK rank: r9 with MAX_RANK == 8
    assert_eq!(MAX_RANK, 8);
    assert_eq!(
        from_token(&A_GOLDEN.replacen("|r2|", "|r9|", 1)),
        Err(KeyDecline::BadRank)
    );
    // boundary: r8 == MAX_RANK is accepted (the bound is not off-by-one).
    assert!(from_token(&A_GOLDEN.replacen("|r2|", "|r8|", 1)).is_ok());
    // over-MAX_OPERANDS count: 17 sub-keys
    let seventeen = std::iter::repeat("co/00/v4/d16/f/f32").take(17).collect::<Vec<_>>().join(";");
    let over_ops = A_GOLDEN.replacen(
        "co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32",
        &seventeen,
        1,
    );
    assert_eq!(from_token(&over_ops), Err(KeyDecline::TooManyOperands { got: 17 }));
    // malformed operand sub-key (unknown contig code)
    assert_eq!(
        from_token(&A_GOLDEN.replacen("co/00/v4/d16/f", "zz/00/v4/d16/f", 1)),
        Err(KeyDecline::BadOperandSubKey)
    );
    // over-length token (> MAX_STRUCTURE_KEY_LEN), rejected without OOB
    let too_long = "x".repeat(MAX_STRUCTURE_KEY_LEN + 1);
    assert_eq!(
        from_token(&too_long),
        Err(KeyDecline::TokenLengthOutOfBound { len: 4097 })
    );
    // malformed target (missing capability set)
    assert_eq!(
        from_token(&A_GOLDEN.replacen("cuda:sm89", "cuda", 1)),
        Err(KeyDecline::BadTargetGrammar)
    );
    // wholly malformed / garbage token — a typed decline, not a panic.
    assert!(from_token("not-a-structure-key").is_err());
    // the canonical golden still parses (the battery is not over-broad).
    assert!(from_token(A_GOLDEN).is_ok());
}

/// KISS-CLASSIFY-6.3-0011 (`test_classify_axis_ordering_convention`): the
/// innermost axis is the HIGHEST active index (axis `rank-1`), not axis 0. Teeth:
/// a column-major reader that treats axis 0 as innermost picks the wrong extent
/// for the divisibility bucket. Verified against Appendix A `[4,1]` -> `da`
/// (inner axis 1 extent 1), which a column-major reader would mis-bucket `d4`
/// (axis 0 extent 4).
// Backs[enforced]: KISS-CLASSIFY-6.3-0011
#[test]
fn test_classify_axis_ordering_convention() {
    // the innermost active axis index is rank-1 (row-major / outermost-first).
    assert_eq!(innermost_active_axis(0), None); // rank-0 scalar: no axis
    assert_eq!(innermost_active_axis(1), Some(0));
    assert_eq!(innermost_active_axis(2), Some(1)); // NOT Some(0): catches column-major
    assert_eq!(innermost_active_axis(4), Some(3));

    // bound to a real derivation: the div bucket reads extents[rank-1], the LAST
    // extent. For [8,5] the inner axis is extent 5 (odd) -> `da`; a column-major
    // reader taking extents[0]=8 would wrongly bucket `d8`.
    assert_eq!(derive_div_bucket_of(&[8, 5]), DivBucket::Da);
    assert_eq!(derive_div_bucket_of(&[5, 8]), DivBucket::D8);
    // Appendix A `[4,1] -> [4,1]` output: inner axis 1 extent 1 -> `da`
    // (not axis 0 extent 4 -> `d4`).
    assert_eq!(derive_div_bucket_of(&[4, 1]), DivBucket::Da);

    // §6.3-0011 (wording-only clarification, PM ruling B): the innermost active axis
    // INCLUDES a unit-extent axis -- there is NO non-unit exclusion for the vector-width
    // (§6.5-0009/-0013) and divisibility (§6.5-0012) derivations. (Only the layout tag,
    // §6.5-0002, separately visits the active NON-UNIT axes; its behaviour is unchanged.)
    let f32b = Some(4u32);
    // [4,1] f32, strides [1,1], 256-byte aligned: inner axis is axis 1 (E=1, stride 1)
    //   -> E=1 divides nothing >1 -> v1; bucket `da`.
    assert_eq!(innermost_active_axis(2), Some(1));
    assert_eq!(derive_vec_width(1, 1, f32b, 256, false), VecWidth::V1);
    assert_eq!(derive_div_bucket_of(&[4, 1]), DivBucket::Da);
    // [8,1]: same -- the trailing unit axis, not the extent-8 outer axis, is read.
    assert_eq!(derive_vec_width(1, 1, f32b, 256, false), VecWidth::V1);
    assert_eq!(derive_div_bucket_of(&[8, 1]), DivBucket::Da);
    // contrast [1,8]: inner axis is axis 1 with E=8 -> d8, and v4 (f32: 4*4=16 byte cap,
    // 256 % 16 == 0, 8 % 4 == 0; v8 would be 32 bytes > cap).
    assert_eq!(derive_div_bucket_of(&[1, 8]), DivBucket::D8);
    assert_eq!(derive_vec_width(1, 8, f32b, 256, false), VecWidth::V4);
    // A "skip unit axes" reader would read E=4 for [4,1] (-> d4 / v4) and E=8 for [8,1]
    // (-> d8 / v4): the two disagree with the rank-1 reading on BOTH derivations.
    assert_ne!(derive_div_bucket_of(&[4, 1]), derive_div_bucket(4));
    assert_ne!(derive_vec_width(1, 1, f32b, 256, false), derive_vec_width(1, 4, f32b, 256, false));
    // layout (§6.5-0002) keeps its own notion: [4,1]/[1,1] is `co` by the non-unit axes.
    assert_eq!(derive_layout_tag(&[4, 1], &[1, 1]), Contig::Contiguous);
    // The whole-cell token Fuel pins for an f32 [4,1] one-operand `bin` cell on
    // cuda:sm89, 256B-aligned (fuel eee8e119, trailing_unit_axis_reads_rank_minus_1_inner):
    // 4 elements -> warp; offset 3 -> ix32; sub-key co/00/v1/da/f.
    assert_eq!(derive_work_class(&[&[4, 1]]), WorkClass::Warp);
    let k = key("ew2", "f32", "cuda:sm89", WorkClass::Warp, 2, vec![co1_da()], Reduce::None, None);
    // (Assembled from fields, not written as one literal: these worked-example tokens are
    // deliberately NOT corpus vectors -- the corpus has no shape-input derivation format --
    // and `artifact_covers_every_golden_token_literal` scans test literals for corpus coverage.)
    let fuel_tok = ["sk8", "ew2", "f32", "cuda:sm89", "ix32", "warp", "r2", "co/00/v1/da/f/f32", "-"].join("|");
    assert_eq!(k.to_token(), fuel_tok);
    assert_eq!(from_token(&fuel_tok), Ok(k));
}

/// The full per-operand sub-key of an `f32` operand (`own_extents`/`own_strides`, 256-byte
/// aligned, natural orientation) in iteration `frame`, assembled per KISS-CLASSIFY-6.5-0014:
/// the MASK over the frame-padded view, everything else (layout, vector width, divisibility)
/// over the operand's OWN axes.
fn f32_sub_key_in_frame(own_extents: &[i64], own_strides: &[i64], frame: &[i64]) -> OperandSubKey {
    let any_own_broadcast = own_extents.iter().zip(own_strides).any(|(&e, &s)| e > 1 && s == 0);
    let layout = derive_layout_tag(own_extents, own_strides);
    let inner = own_extents.len() - 1;
    // §6.5-0009(a): v1 iff the (own-axes) layout is broadcast; else the (c) ladder.
    let vec = if layout == Contig::Broadcast {
        VecWidth::V1
    } else {
        derive_vec_width(own_strides[inner], own_extents[inner], Some(4), 256, any_own_broadcast)
    };
    op(
        layout,
        derive_bcast_mask_in_frame(own_extents, own_strides, frame),
        vec,
        derive_div_bucket_of(own_extents),
        false,
    )
}

/// KISS-CLASSIFY-6.5-0014 (`test_classify_layout_own_axes_mask_frame_padded`): the
/// broadcast MASK is computed over the FRAME-PADDED view of a lower-rank operand (leading
/// padded axes = frame extent, stride 0) but `layout_tag`, vector width and divisibility
/// read the operand's OWN axes. Teeth: a reader that derives the layout over the padded
/// view calls a `[256]`/`[1]` operand in a `[128,256]` frame `br` (and `v1`), not `co`
/// (`v4`); and a dense and a strided rank-3 operand in a rank-4 frame would collide.
#[test]
fn test_classify_layout_own_axes_mask_frame_padded() {
    let frame: &[i64] = &[128, 256];
    // the padded view (mask input) of the worked example: [256]/[1] -> [128,256]/[0,1].
    assert_eq!(frame_padded_view(&[256], &[1], frame), (vec![128, 256], vec![0, 1]));
    assert_eq!(derive_bcast_mask_in_frame(&[256], &[1], frame), 0x01);
    // the layout is the own-axes one: co (NOT br, which the padded view would give).
    assert_eq!(derive_layout_tag(&[256], &[1]), Contig::Contiguous);
    assert_eq!(derive_layout_tag(&frame_padded_view(&[256], &[1], frame).0, &frame_padded_view(&[256], &[1], frame).1), Contig::Broadcast);
    // worked example 1: sub-key co/01/v4/d16/f (own innermost fwd-unit, E=256, L=4).
    assert_eq!(
        f32_sub_key_in_frame(&[256], &[1], frame),
        op(Contig::Contiguous, 0x01, VecWidth::V4, DivBucket::D16, false)
    );
    let k = key(
        "ew2", "f32", "cuda:sm89", WorkClass::Grid, 2,
        vec![f32_sub_key_in_frame(&[256], &[1], frame), co4(), co4()], Reduce::None, None,
    );
    let tok = ["sk8", "ew2", "f32", "cuda:sm89", "ix32", "grid", "r2",
        "co/01/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32", "-"].join("|");
    assert_eq!(k.to_token(), tok);
    // [1,256] stride [0,1] in the same frame (r == R, no padded axis): own axis 0 is a
    // unit axis (co, no own broadcast -> v4) but the frame extent 128 > 1 sets mask bit 0.
    assert_eq!(derive_bcast_mask_in_frame(&[1, 256], &[0, 1], frame), 0x01);
    assert_eq!(
        f32_sub_key_in_frame(&[1, 256], &[0, 1], frame),
        op(Contig::Contiguous, 0x01, VecWidth::V4, DivBucket::D16, false)
    );
    // an operand that itself broadcasts a real axis stays br/v1 (own-axes step (1)):
    // [128,256]/[0,1] in the frame, the existing "operand 1 broadcasting axis 0" vector.
    assert_eq!(f32_sub_key_in_frame(&[128, 256], &[0, 1], frame), br1());
    // full-rank operand in the same frame is unchanged: co, mask 00.
    assert_eq!(derive_layout_tag(&[128, 256], &[256, 1]), Contig::Contiguous);
    assert_eq!(derive_bcast_mask_in_frame(&[128, 256], &[256, 1], frame), 0x00);
    // mask unchanged for the earlier frame-padded examples. A padded axis of frame extent 1
    // is a unit axis: no bit.
    assert_eq!(derive_bcast_mask_in_frame(&[256], &[1], &[1, 256]), 0x00);
    assert_eq!(derive_layout_tag(&[256], &[1]), Contig::Contiguous);
    // rank-0 scalar in a rank-2 frame: both real axes set a bit (0b11); its own axes are
    // empty, so the own-axes layout is the empty-product `contiguous`.
    assert_eq!(derive_bcast_mask_in_frame(&[], &[], frame), 0x03);
    assert_eq!(derive_layout_tag(&[], &[]), Contig::Contiguous);
    // padded axes outermost of three: [4] in [2,3,4] -> axes 0,1 padded (extents 2,3).
    assert_eq!(derive_bcast_mask_in_frame(&[4], &[1], &[2, 3, 4]), 0b011);
    // a rank-1 operand with its own broadcast axis ([4] stride [0]) is br AND masks its frame bit.
    assert_eq!(derive_layout_tag(&[4], &[0]), Contig::Broadcast);
    assert_eq!(derive_bcast_mask_in_frame(&[4], &[0], &[2, 3, 4]), 0b111);

    // worked example 2: the dense-vs-strided collision is gone. Frame rank 4; two rank-3
    // operands of extents [4,16,64], one dense, one strided; same mask, different layout.
    let frame4: &[i64] = &[8, 4, 16, 64];
    let dense = f32_sub_key_in_frame(&[4, 16, 64], &[1024, 64, 1], frame4);
    let strided = f32_sub_key_in_frame(&[4, 16, 64], &[2048, 128, 2], frame4);
    assert_eq!(dense, op(Contig::Contiguous, 0x01, VecWidth::V4, DivBucket::D16, false));
    assert_eq!(strided, op(Contig::Strided, 0x01, VecWidth::V1, DivBucket::D16, false));
    assert_eq!(dense.bcast_mask, strided.bcast_mask);
    assert_ne!(dense, strided);
    assert_ne!(dense.contig, strided.contig);
    // the padded-view layout the old rule used would have derived the SAME layout for both.
    let (de, ds) = frame_padded_view(&[4, 16, 64], &[1024, 64, 1], frame4);
    let (se, ss) = frame_padded_view(&[4, 16, 64], &[2048, 128, 2], frame4);
    assert_eq!(derive_layout_tag(&de, &ds), Contig::Broadcast);
    assert_eq!(derive_layout_tag(&se, &ss), Contig::Broadcast);
    let k4 = key("ew2", "f32", "cuda:sm89", WorkClass::Grid, 4, vec![dense, strided], Reduce::None, None);
    let tok4 = ["sk8", "ew2", "f32", "cuda:sm89", "ix32", "grid", "r4",
        "co/01/v4/d16/f/f32;st/01/v1/d16/f/f32", "-"].join("|");
    assert_eq!(k4.to_token(), tok4);
}

/// KISS-CLASSIFY-6.6-0021 (`test_classify_scale_dtype_at_operand0_declines`): a scale
/// type (`f8e8m0`/`f8e6m2`) at operand 0 has no defined `structure_key.dtype`; the
/// derivation declines. Teeth: it must NOT emit the scale spelling or fall through to
/// another operand's dtype, and a scale at a NON-zero position must not trigger it.
#[test]
fn test_classify_scale_dtype_at_operand0_declines() {
    assert_eq!(derive_primary_dtype(&["f32", "f32"]), Some("f32"));
    assert_eq!(derive_primary_dtype(&["f8e8m0", "i4", "bf16"]), None);
    assert_eq!(derive_primary_dtype(&["f8e6m2", "f32"]), None);
    assert_eq!(derive_primary_dtype(&["f8ue4m3", "f32"]), None);
    assert_eq!(derive_primary_dtype(&["f8ue5m3", "f32"]), None);
    // a scale at a non-zero position leaves the primary dtype = operand 0's dtype.
    assert_eq!(derive_primary_dtype(&["i4", "f8e8m0", "bf16"]), Some("i4"));
    // no operand 0 -> nothing to read -> decline.
    assert_eq!(derive_primary_dtype(&[]), None);
    // the scale set is exactly the §6.1-0013, -0020 and -0022 scale dtypes.
    assert_eq!(SCALE_DTYPES, ["f8e8m0", "f8e6m2", "f8ue4m3", "f8ue5m3"]);
}

/// KISS-CLASSIFY-6.5-0002 (`test_classify_layout_tag_derivation`): the 4-step
/// layout algorithm over `|stride|`, innermost-first. Teeth: (a) uses `|stride|`
/// so a reversed view is `co` (a signed-stride impl would call it `ic`/`st`); (b)
/// broadcast requires extent > 1 with stride 0 (an "any stride 0" impl mis-flags a
/// unit axis); (c) the product is innermost-first (a column-major impl mis-classes
/// a transpose). Verified against Appendix A: `[128,256]/[256,1]` -> `co`,
/// `[4,1]/[1,1]` -> `co`, `[1,1]/[1,1]` -> `co`.
#[test]
fn test_classify_layout_tag_derivation() {
    // contiguous multi-axis (Appendix A binary-add operand): P=1 at inner (|1|==1),
    // then |256|==256. -> co.
    assert_eq!(derive_layout_tag(&[128, 256], &[256, 1]), Contig::Contiguous);
    // empty product: every active axis extent 0 or 1 -> contiguous (Appendix A [1,1]).
    assert_eq!(derive_layout_tag(&[1, 1], &[1, 1]), Contig::Contiguous);
    // Appendix A output [4,1]/[1,1]: axis 1 (extent 1) dropped, axis 0 (4,|1|==P=1) -> co.
    assert_eq!(derive_layout_tag(&[4, 1], &[1, 1]), Contig::Contiguous);

    // real broadcast: axis 0 extent 128 (>1) has stride 0 -> br.
    assert_eq!(derive_layout_tag(&[128, 256], &[0, 1]), Contig::Broadcast);
    // NOT broadcast: the stride-0 axis has extent 1 (<=1); it is excluded, the
    // remaining axis is contiguous -> co. Catches an "any stride == 0" impl.
    assert_eq!(derive_layout_tag(&[1, 256], &[0, 1]), Contig::Contiguous);

    // reversed inner axis (stride -1): |stride| is used, so still contiguous (the
    // reversal lives only in the flipped flag). Catches a signed-stride impl.
    assert_eq!(derive_layout_tag(&[128, 256], &[256, -1]), Contig::Contiguous);

    // inner-contiguous: padded rows (outer |16| != product 8) but inner |1|==1.
    assert_eq!(derive_layout_tag(&[4, 8], &[16, 1]), Contig::InnerContiguous);

    // strided / transposed: inner axis |stride|=4 != 1 and product fails -> st.
    assert_eq!(derive_layout_tag(&[4, 8], &[1, 4]), Contig::Strided);
    // column-major-contiguous [2,3]/[1,2]: under the innermost-first product the
    // inner axis has |2| != P=1 and |stride|!=1 -> strided. A column-major
    // (outermost-first) product impl would wrongly call it contiguous.
    assert_eq!(derive_layout_tag(&[2, 3], &[1, 2]), Contig::Strided);
}

/// KISS-CLASSIFY-6.5-0011 (`test_classify_index_width_offset`): max touched offset
/// = max over operands of sum of `|stride|*(extent-1)` over non-broadcast axes;
/// `< 2^31` is `ix32`. Teeth: the `(extent-1)` off-by-one, and the exclusive 2^31
/// boundary. Verified against Appendix A binary-add operand
/// `256*127 + 1*255 = 32767`.
// Backs[enforced]: KISS-CLASSIFY-6.5-0011
#[test]
fn test_classify_index_width_offset() {
    // Appendix A: [128,256]/[256,1] -> 256*127 + 1*255 = 32512 + 255 = 32767.
    // An (extent) impl gives 256*128 + 1*256 = 33024 -> caught by the exact value.
    assert_eq!(operand_touched_offset(&[128, 256], &[256, 1]), 32767);

    // a broadcast axis (stride 0) contributes 0: only the inner axis counts.
    assert_eq!(operand_touched_offset(&[128, 256], &[0, 1]), 255);

    // |stride| is used: a reversed (stride -1) axis contributes +255, not -255.
    assert_eq!(operand_touched_offset(&[256], &[-1]), 255);

    // boundary teeth: extent 2^31, stride 1 -> offset 2^31 - 1 = 2147483647 < 2^31
    // -> ix32. An (extent) off-by-one gives exactly 2^31 -> ix64.
    let big = 1i64 << 31; // 2147483648
    assert_eq!(operand_touched_offset(&[big], &[1]), big - 1);
    assert_eq!(derive_index_width(&[(&[big], &[1])]), "ix32");
    // one element further: extent 2^31 + 1 -> offset exactly 2^31 -> ix64
    // (the boundary is exclusive).
    assert_eq!(derive_index_width(&[(&[big + 1], &[1])]), "ix64");

    // max is taken over all operands: the larger rhs offset (16777215) decides,
    // still < 2^31 -> ix32.
    let e0: &[i64] = &[128, 256];
    let s0: &[i64] = &[256, 1];
    let e1: &[i64] = &[4096, 4096];
    let s1: &[i64] = &[4096, 1];
    assert_eq!(operand_touched_offset(e1, s1), 16_777_215);
    assert_eq!(derive_index_width(&[(e0, s0), (e1, s1)]), "ix32");
}

/// KISS-CLASSIFY-6.5-0012 (`test_classify_div_bucket_derivation`): the div bucket
/// from the innermost extent E, with the `E >= N` guard. Teeth: the E=0 trap —
/// `0 % 16 == 0`, so an impl that drops the `E >= 16` guard mis-buckets a
/// zero-extent axis as `d16` instead of `da`. Verified against Appendix A:
/// inner extent 256 -> d16, 8 -> d8, 5 (odd) -> da, 1 -> da.
// Backs[enforced]: KISS-CLASSIFY-6.5-0012
#[test]
fn test_classify_div_bucket_derivation() {
    // the E=0 trap: guard makes it `da`, a guardless `E % 16 == 0` impl says d16.
    assert_eq!(derive_div_bucket(0), DivBucket::Da);

    // d16: divisible by 16 (Appendix A inner 256).
    assert_eq!(derive_div_bucket(16), DivBucket::D16);
    assert_eq!(derive_div_bucket(256), DivBucket::D16);
    assert_eq!(derive_div_bucket(48), DivBucket::D16); // 48 % 16 == 0
    // d8: divisible by 8 not 16 (Appendix A inner 8).
    assert_eq!(derive_div_bucket(8), DivBucket::D8);
    assert_eq!(derive_div_bucket(24), DivBucket::D8); // 24 % 16 == 8, 24 % 8 == 0
    // d4: divisible by 4 not 8.
    assert_eq!(derive_div_bucket(4), DivBucket::D4);
    assert_eq!(derive_div_bucket(12), DivBucket::D4); // 12 % 8 == 4, 12 % 4 == 0
    // d2: divisible by 2 not 4.
    assert_eq!(derive_div_bucket(2), DivBucket::D2);
    assert_eq!(derive_div_bucket(6), DivBucket::D2); // 6 % 4 == 2, 6 % 2 == 0
    // da: odd, unit, zero (Appendix A inner 5 odd, output inner 1).
    assert_eq!(derive_div_bucket(5), DivBucket::Da);
    assert_eq!(derive_div_bucket(3), DivBucket::Da);
    assert_eq!(derive_div_bucket(1), DivBucket::Da);
}

/// KISS-CLASSIFY-6.6-0019 — the weight role is a caller role hint (§6.6-0012), and
/// `<wdt>` is the hinted weight operand's dtype, NOT a fixed operand position. The
/// quantized-GEMM operand order [weight=i4, weight_scale=f8e8m0, activation=bf16]:
/// the hint (slot 0) yields `i4`; the fixed "operand-1" reading the codec once
/// documented yields the scale `f8e8m0`. This asserts the DISCRIMINATING property —
/// wdt = the weight AND != operand-1 — so a regression to positional derivation, or a
/// fixture flattened to uniform operand dtypes, goes red. It does NOT prove a foreign
/// emitter correct: per §6.6-0019's coverage note the rule is not corpus-detectable at
/// this schema version (the corpus round-trips tokens; nothing derives `<wdt>` from
/// operands).
// Backs[enforced]: KISS-CLASSIFY-6.6-0019
#[test]
fn test_classify_weight_role_hint() {
    let ops = ["i4", "f8e8m0", "bf16"]; // [weight, weight_scale, activation]
    let weight_slot = 0; // caller role hint (§6.6-0012), not a fixed position

    // <wdt> is the dtype of the caller-designated weight operand.
    assert_eq!(derive_weight_dtype(&ops, weight_slot), "i4");

    // The hazard, made concrete: a fixed "operand-1" reading names the SCALE.
    assert_eq!(derive_weight_dtype(&ops, 1), "f8e8m0");

    // The discriminator: the hint and the positional read genuinely disagree, so the
    // vector this pins would diverge byte-wise from a positional emitter. A regression
    // of the reference to positional, or a fixture flattened to one dtype, goes red.
    assert_ne!(
        derive_weight_dtype(&ops, weight_slot),
        derive_weight_dtype(&ops, 1),
        "weight-role hint must not coincide with a fixed operand-1 read",
    );
}

/// KISS-CLASSIFY-7.3-0002 (`test_classify_emit_only_profile_emit_direction`): an
/// emit-only implementation is evidenced by the EMIT direction alone -- the golden
/// positive vectors compared by byte-match on the tokens it PRODUCES, plus the
/// producer obligations checked on the emitted bytes. This test never calls
/// `from_token`: the shape checks below are a reader-independent parse of the OUTPUT
/// (so a producer with no token reader can run the same checks). Teeth: a producer that
/// emits an uppercase/variable-width mask, `x<hh>` for an all-axes reduce, a wrong field
/// count, or a contraction field on a non-`gem` cell fails here without any reader.
#[test]
fn test_classify_emit_only_profile_emit_direction() {
    use kiss_conformance::reference_vectors::positive_vectors;
    let is_lower_hex2 = |h: &str| h.len() == 2 && h.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    let pv = positive_vectors();
    assert!(!pv.is_empty(), "positive-vector set must not be empty (vacuous-pass guard)");
    for v in &pv {
        let tok = v.key.to_token();
        // (1) byte-match on the emitted token (the emit-direction golden check).
        assert_eq!(tok, v.token, "[{}] emitted token differs from the golden token", v.name);
        // (2) producer obligations, read off the emitted bytes with no reader.
        let f: Vec<&str> = tok.split('|').collect();
        assert!(f.len() == 9 || f.len() == 10, "[{}] 6.7-0001: field count {}", v.name, f.len());
        assert_eq!(f[0], "sk8", "[{}] 6.7-0002: field 0", v.name);
        assert!(CELL_CLASSES.contains(&f[1]), "[{}] 6.5-0006 cell class", v.name);
        assert!(DTYPES.contains(&f[2]) && !RESERVED_DTYPES.contains(&f[2]), "[{}] 6.1 dtype usable", v.name);
        assert!(f[3].contains(':'), "[{}] 6.8-0001 namespaced target", v.name);
        let ops: Vec<&str> = f[7].split(';').collect();
        assert!(!ops.is_empty() && ops.len() <= MAX_OPERANDS as usize, "[{}] 6.4-0002 operand count", v.name);
        for o in &ops {
            let p: Vec<&str> = o.split('/').collect();
            assert!(p.len() == 6 || p.len() == 7, "[{}] 6.7-0004 sub-key shape {o}", v.name);
            assert!(DTYPES.contains(&p[5]), "[{}] 6.7-0004 dtype component {o}", v.name);
            if p.len() == 7 {
                assert!(["dl", "dc"].contains(&p[6]), "[{}] 6.7-0004 dequant_form code {o}", v.name);
            }
            assert!(["co", "ic", "st", "br"].contains(&p[0]), "[{}] layout code", v.name);
            assert!(is_lower_hex2(p[1]), "[{}] 6.7-0010 lowercase two-digit mask {o}", v.name);
            assert!(["v1", "v2", "v4", "v8"].contains(&p[2]), "[{}] vec code", v.name);
            assert!(["d16", "d8", "d4", "d2", "da"].contains(&p[3]), "[{}] div code", v.name);
            assert!(["f", "r"].contains(&p[4]), "[{}] flip code", v.name);
        }
        let r = f[8];
        assert!(
            r == "-" || r == "rall" || r == "rlast" || (r.len() == 3 && r.starts_with('x') && is_lower_hex2(&r[1..])),
            "[{}] 6.7-0005 reduce spelling {r}", v.name
        );
        // 6.6-0010: the contraction field (`c<m><n><k>/...`, M/N/K in {t,s,m,l}) is present
        // iff the cell is a `ctr` cell; a non-`ctr` tenth field is the (acc+mp) field.
        let has_contraction = f.len() == 10
            && f[9].len() >= 4
            && f[9].starts_with('c')
            && f[9][1..4].chars().all(|c| "tsml".contains(c));
        assert_eq!(f[1] == "ctr", has_contraction, "[{}] 6.6-0010 contraction presence", v.name);
    }
    // The producer emits rall/rlast, never the equivalent x<hh> (6.7-0005), checked here
    // on emitted bytes: a Trailing/All key serializes without an `x` mask.
    let t = key("rdc", "f32", "cuda:sm89", WorkClass::Warp, 2, vec![co4(), co4()], Reduce::All, None).to_token();
    assert!(t.ends_with("|rall") && !t.contains("|x"), "emitted {t}");
}

// Backs[enforced]: KISS-CLASSIFY-6.5-0015 — the cell class is DERIVED by the ordered rules, from
// descriptor facts and the three declared facts only; no op name or family is an input.
// Teeth: every rule's boundary is pinned on both sides (the ordered precedence, the
// 1..=3 arity window, the written-operand extent test, the in-place counted-once rule),
// and the documented blind spot — a same-shape non-pointwise op derives an `ew*` class —
// is asserted as such so it cannot be "fixed" by a rule that reads the computation.
#[test]
fn test_classify_cell_class_derivation() {
    use OperandUse::{InPlace, Input, Output};
    let none = DeclaredFacts::default();
    let d = |ops: &[(OperandUse, &[i64])], f: DeclaredFacts| derive_cell_class(ops, f);

    // rule 4: pointwise by shape, by input arity (the A.1 goldens' structure).
    let mn: &[i64] = &[128, 256];
    assert_eq!(d(&[(Input, mn), (Input, mn), (Output, mn)], none), "ew2", "binary add");
    assert_eq!(d(&[(Input, mn), (Output, mn)], none), "ew1", "unary");
    assert_eq!(d(&[(Input, mn), (Input, mn), (Input, mn), (Output, mn)], none), "ew3", "ternary");
    // broadcast inputs are still pointwise: a missing leading axis and an extent-1 axis.
    assert_eq!(d(&[(Input, mn), (Input, &[256]), (Output, mn)], none), "ew2", "padded-axis broadcast");
    assert_eq!(d(&[(Input, mn), (Input, &[1, 256]), (Output, mn)], none), "ew2", "extent-1 broadcast");
    // an in-place operand is listed once, as an input, and is also the written operand.
    assert_eq!(d(&[(InPlace, mn), (Input, mn)], none), "ew2", "in-place accumulate");
    // zero-extent axes agree with themselves.
    assert_eq!(d(&[(Input, &[0, 4]), (Output, &[0, 4])], none), "ew1", "empty tensor");

    // rule 5: oth — outside the 1..=3 arity window, or not pointwise by shape.
    assert_eq!(d(&[(Output, &[4])], none), "oth", "no input operand");
    assert_eq!(d(&[(Input, mn), (Input, mn), (Input, mn), (Input, mn), (Output, mn)], none), "oth", "four inputs");
    assert_eq!(d(&[(Input, &[4, 8]), (Output, &[4, 1])], none), "oth", "folded output without a declared reduced set");
    assert_eq!(
        d(&[(Input, &[8, 4096]), (Input, &[4096, 4096]), (Output, &[8, 4096])], none),
        "oth",
        "a matmul whose caller omitted the M/N/K hints is NOT silently elementwise"
    );

    // rules 1-3 and their ORDER: the declared facts decide ahead of the shape rule.
    let ctr = DeclaredFacts { contraction_roles: true, ..none };
    let ndx = DeclaredFacts { index_role: true, ..none };
    let rdc = DeclaredFacts { reduced_axes_nonempty: true, ..none };
    let m: &[(OperandUse, &[i64])] = &[(Input, mn), (Input, mn), (Output, mn)];
    assert_eq!(d(m, ctr), "ctr");
    assert_eq!(d(m, ndx), "ndx");
    assert_eq!(d(&[(Input, &[4, 8]), (Output, &[4, 1])], rdc), "rdc");
    assert_eq!(
        d(m, DeclaredFacts { contraction_roles: true, index_role: true, reduced_axes_nonempty: true }),
        "ctr",
        "ctr outranks ndx and rdc"
    );
    assert_eq!(d(m, DeclaredFacts { index_role: true, reduced_axes_nonempty: true, ..none }), "ndx", "ndx outranks rdc");

    // THE DOCUMENTED BLIND SPOT, asserted as a fact of the design rather than a defect:
    // the class is structure, not computation. A same-shape prefix scan, softmax,
    // normalization or sort is indistinguishable from a unary activation by anything the
    // derivation may read — they share `ew1` and only the op identity separates them
    // (§6.6-0002, §6.6-0020); an attention over three same-shape inputs is `ew3`.
    let bhsd: &[i64] = &[2, 8, 16, 64];
    assert_eq!(d(&[(Input, bhsd), (Output, bhsd)], none), "ew1", "same-shape scan/softmax/norm/sort");
    assert_eq!(d(&[(Input, bhsd), (Input, bhsd), (Input, bhsd), (Output, bhsd)], none), "ew3", "same-shape attention");

    // every class the derivation can return is a member of the closed set (§6.5-0006).
    for r in ["ctr", "ndx", "rdc", "ew1", "ew2", "ew3", "oth"] {
        assert!(CELL_CLASSES.contains(&r));
    }
}

// Backs[enforced]: KISS-CLASSIFY-6.3-0009a — from sk5 an operand's `dequant_form` is keyed, as the
// optional last sub-key component; linear and codebook are distinct cells, an operand
// without a `quant` record carries no component (byte-identical to the five-part form).
#[test]
fn test_classify_dequant_form_keyed() {
    let plain = op(Contig::Contiguous, 0x00, VecWidth::V4, DivBucket::D16, false);
    let with = |dq| {
        let mut o = plain;
        o.dequant = Some(dq);
        o
    };
    let cell = |w: OperandSubKey| key("ew2", "i4", "cuda:sm90", WorkClass::Grid, 2, vec![w, plain, plain], Reduce::None, None);

    let none = cell(plain).to_token();
    let lin = cell(with(DequantForm::Linear)).to_token();
    let cbk = cell(with(DequantForm::Codebook)).to_token();
    // three cells, three keys: a codebook is not a linear dequant at any scale.
    assert!(none != lin && none != cbk && lin != cbk, "dequant_form must distinguish the cells: {none} / {lin} / {cbk}");
    assert!(lin.contains("|co/00/v4/d16/f/i4/dl;"), "linear spelled `dl` as the seventh component, after the dtype: {lin}");
    assert!(cbk.contains("|co/00/v4/d16/f/i4/dc;"), "codebook spelled `dc` as the seventh component: {cbk}");
    // an operand with no quant record carries the dtype and no dequant component.
    assert!(none.contains("|co/00/v4/d16/f/i4;co/00/v4/d16/f/i4;co/00/v4/d16/f/i4|"), "no component without a quant record: {none}");
    // the component round-trips and is read back to the same form.
    for tok in [&none, &lin, &cbk] {
        let k = from_token(tok).expect("a well-formed dequant_form spelling must parse");
        assert_eq!(&k.to_token(), tok, "round-trip byte-identical");
    }
    assert_eq!(from_token(&lin).unwrap().operands[0].dequant, Some(DequantForm::Linear));
    assert_eq!(from_token(&cbk).unwrap().operands[0].dequant, Some(DequantForm::Codebook));
    // only the two spellings parse; anything else is a typed decline, not a silent drop.
    assert_eq!(from_token(&lin.replacen("/dl;", "/zz;", 1)), Err(KeyDecline::BadDequantForm));
}

// Backs[enforced]: KISS-CLASSIFY-6.6-0022 — sk6 (board 193 R1.2 A, #222 candidate 1): a quantized `ctr`
// cell keys the dtype of its caller-designated scale operand as the contraction field's
// optional trailing `q<dtype>` component, so an `f8e8m0` scale and an `f16` scale are two
// cells; with no scale operand designated the component is absent; a non-`ctr` cell never
// carries it (the primary-dtype-only rule of §6.6-0015 stands for them).
#[test]
fn test_classify_quantized_scale_dtype_keyed() {
    let plain = op(Contig::Contiguous, 0x00, VecWidth::V4, DivBucket::D16, false);
    let dtypes = ["i4", "f8e8m0", "bf16"];
    let cell = |sdt: Option<&str>| {
        let c = Contraction {
            m: SizeClass::Tiny, n: SizeClass::Large, k: SizeClass::Large, k_div: DivBucket::D16, batch: None,
            wdt: derive_weight_dtype(&dtypes, 0).to_string(), acc: "f32".to_string(), out: "bf16".to_string(),
            mp: MathFidelity::Stable, sdt: sdt.map(str::to_string),
            block: sdt.map(|_| BlockLen::L32),
        };
        // sk8: every sub-key carries its operand's dtype; the scale sibling carries the scale dtype.
        let with = |d: &'static str| OperandSubKey { dtype: d, ..plain };
        let scale_dt = DTYPES.iter().copied().find(|d| Some(*d) == sdt).unwrap_or("f8e8m0");
        key("ctr", "i4", "cuda:sm90", WorkClass::Grid, 2,
            vec![with("i4"), with(scale_dt), with("bf16"), with("bf16")], Reduce::None, Some(c))
    };
    // the caller's scale-role hint (slot 1) selects the scale operand; position alone does not.
    assert_eq!(derive_scale_dtype(&dtypes, Some(1)), Some("f8e8m0"));
    assert_eq!(derive_scale_dtype(&dtypes, None), None, "no scale operand designated => no component");
    let e8 = cell(derive_scale_dtype(&dtypes, Some(1))).to_token();
    let f16 = cell(Some("f16")).to_token();
    let none = cell(None).to_token();
    assert!(e8 != f16 && e8 != none && f16 != none, "scale dtype must distinguish the cells: {e8} / {f16} / {none}");
    assert!(e8.ends_with("/st/qf8e8m0/g32"), "spelled as `q<dtype>` then the block length: {e8}");
    assert!(f16.ends_with("/st/qf16/g32"), "{f16}");
    assert!(none.ends_with("/bf16/st"), "absent when no scale operand is designated: {none}");
    for tok in [&e8, &f16, &none] {
        let k = from_token(tok).expect("a well-formed scale-dtype spelling must parse");
        assert_eq!(&k.to_token(), tok, "round-trip byte-identical");
    }
    assert_eq!(from_token(&e8).unwrap().contraction.unwrap().sdt.as_deref(), Some("f8e8m0"));
    // batched and scaled together: the `b<class>` and `q<dtype>` coordinates are independent.
    let batched = e8.replacen("|ctll/d16/", "|ctll/d16/bm/", 1);
    let kb = from_token(&batched).expect("batch and scale coordinates compose");
    assert_eq!(kb.to_token(), batched);
    assert_eq!(kb.contraction.as_ref().unwrap().batch, Some(SizeClass::Medium));
    assert_eq!(kb.contraction.unwrap().sdt.as_deref(), Some("f8e8m0"));
    // the scale dtype is a closed-set dtype: unknown and reserved are typed declines.
    assert_eq!(from_token(&e8.replacen("qf8e8m0", "qzzz", 1)), Err(KeyDecline::UnknownDtype));
    assert_eq!(from_token(&e8.replacen("qf8e8m0", "qf8e6m2", 1)), Err(KeyDecline::ReservedDtype));
    // a `q` component with nothing else in the slot, or a second `q`, is malformed.
    assert_eq!(from_token(&e8.replacen("/st/qf8e8m0", "/qf8e8m0", 1)), Err(KeyDecline::BadContractionField));
    // a second `q`, after the block length, leaves a `q` without its own block length (sk8, §6.6-0022a).
    assert_eq!(from_token(&format!("{e8}/qf16")), Err(KeyDecline::BadBlockLength));
    // a non-`ctr` cell never carries the component (§6.6-0015 stands for it).
    let ew = "sk8|ew2|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-|f32/st/qf16";
    assert!(from_token(ew).is_err(), "a scale component outside a ctr contraction field MUST decline");
}

// Backs[enforced]: KISS-CLASSIFY-6.6-0023 — R1.8 / KISS#543 (option A, ruled via the PM 2026-10-16): the batch
// axes of a `ctr` cell are a caller role hint, never inferred from rank, position or extent; the
// cell is batched iff the hint is non-empty (a declared axis of extent 1 is batched); the `b<class>`
// class is that of the PRODUCT of the batch extents; a malformed hint is a typed decline.
#[test]
fn test_classify_batch_role_derivation() {
    // [B, M, K] x [B, K, N] -> [B, M, N]: frame axes B=0, M=1, N=2, K=3 (rank-3 batched matmul).
    let frame = [64, 8, 4096, 512];
    let mnk = [1, 2, 3];
    let out = [0, 1, 2];
    // one leading batch axis reproduces the rank-3 coordinate (B = 64 -> small).
    assert_eq!(derive_batch_class(&frame, &[0], &mnk, &out), Ok(Some(SizeClass::Small)));
    // no declared batch axis: not batched, the coordinate is absent -- even though the leading
    // extent is 64, so the answer comes from the declaration and not from the extents.
    assert_eq!(derive_batch_class(&frame, &[], &mnk, &out), Ok(None));
    // a declared batch axis of extent 1 is batched (class tiny): "batched" is a declaration.
    assert_eq!(derive_batch_class(&[1, 8, 4096, 512], &[0], &mnk, &out), Ok(Some(SizeClass::Tiny)));
    // rank 4 [B0, B1, M, K] x [B0, B1, K, N]: the class is that of the PRODUCT (4 * 64 = 256 -> mid),
    // not of either extent (tiny / small) and not of the leading one.
    let frame4 = [4, 64, 8, 4096, 512];
    let (mnk4, out4) = ([2, 3, 4], [0, 1, 2, 3]);
    assert_eq!(derive_batch_class(&frame4, &[0, 1], &mnk4, &out4), Ok(Some(SizeClass::Medium)));
    // the declaration decides which axes count: only axis 1 declared -> 64 -> small.
    assert_eq!(derive_batch_class(&frame4, &[1], &mnk4, &out4), Ok(Some(SizeClass::Small)));
    // the product saturates rather than overflowing: it is simply large.
    let huge = [i64::MAX, i64::MAX, 8, 4096, 512];
    assert_eq!(derive_batch_class(&huge, &[0, 1], &mnk4, &out4), Ok(Some(SizeClass::Large)));
    // size-class boundaries (§6.5-0008) as the batch class uses them.
    for (extent, class) in [(8, SizeClass::Tiny), (9, SizeClass::Small), (128, SizeClass::Small),
                            (129, SizeClass::Medium), (2048, SizeClass::Medium), (2049, SizeClass::Large)] {
        assert_eq!(size_class_of(extent), class, "extent {extent}");
    }
    // malformed hints are typed declines, never silently ignored or dropped.
    assert_eq!(derive_batch_class(&frame, &[9], &mnk, &out), Err(BatchRoleDecline::AxisOutOfRange));
    assert_eq!(derive_batch_class(&frame, &[0, 0], &mnk, &out), Err(BatchRoleDecline::DuplicateAxis));
    assert_eq!(derive_batch_class(&frame, &[1], &mnk, &out), Err(BatchRoleDecline::OverlapsContractionRole));
    assert_eq!(derive_batch_class(&frame, &[0], &mnk, &[1, 2]), Err(BatchRoleDecline::NotInOutput));
    assert_eq!(derive_batch_class(&[0, 8, 4096, 512], &[0], &mnk, &out), Err(BatchRoleDecline::NonPositiveExtent));
    // the coordinate it derives spells as today's token: `/b<class>` after the K-divisibility code.
    let c = Contraction {
        m: SizeClass::Tiny, n: SizeClass::Large, k: SizeClass::Medium, k_div: DivBucket::D16,
        batch: derive_batch_class(&frame4, &[0, 1], &mnk4, &out4).unwrap(),
        wdt: "f32".to_string(), acc: "f32".to_string(), out: "f32".to_string(),
        mp: MathFidelity::Stable, sdt: None, block: None,
    };
    let plain = op(Contig::Contiguous, 0x00, VecWidth::V4, DivBucket::D16, false);
    let tok = key("ctr", "f32", "cuda:sm90", WorkClass::Grid, 2, vec![plain, plain, plain], Reduce::None, Some(c)).to_token();
    assert!(tok.contains("/d16/bm/f32/f32/f32/st"), "batched spelling: {tok}");
    // distinct wire names for the five declines.
    let wires: std::collections::BTreeSet<_> = [
        BatchRoleDecline::AxisOutOfRange, BatchRoleDecline::DuplicateAxis, BatchRoleDecline::OverlapsContractionRole,
        BatchRoleDecline::NotInOutput, BatchRoleDecline::NonPositiveExtent,
    ].iter().map(BatchRoleDecline::wire).collect();
    assert_eq!(wires.len(), 5);
}
