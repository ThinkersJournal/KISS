// SPDX-License-Identifier: MIT OR Apache-2.0
//! R2.4 slice 1: the value-bearing OpAttrs vectors (`corpus/opattrs_value_vectors.json`).
//!
//! The artifact is minted by a GENERIC schema-driven encoder (`opattrs_value`). Here it is held against
//! (1) the hand encoders in `opattrs.rs` — a second derivation by the same author, so agreement shows the
//! code consistent with the table and not that the table is read correctly (the E6 caveat) — and
//! (2) the spec's own Appendix E.2 worked blobs, which are hand-written in the spec text. Controls prove
//! the cross-check can go red. The `reduce`/`prefix_scan` divergence is recorded, not hidden.

use kiss_conformance::opattrs::{
    self, CastRounding, CastSaturation, ColumnOrdering, IndexDtype, MathFidelityOrd, Monoid, OobPolicy, ScanExclusivity, ScatterCombine,
    SortDirection,
};
use kiss_conformance::opattrs_schema::parse_table;
use kiss_conformance::structural::TieRule;
use kiss_conformance::opattrs_value::{
    self as ov, encode, encode_vectors, equivalences, not_emitted, Attrs, EncodeVector, Value,
};

/// The pinned size of the minted population (133 before `reduce`/`prefix_scan` were minted).
const POPULATION: usize = 339; // 338 + 1 (0.18.0: `matmul`'s `precision_tag` (2 variations) became `accuracy_kind` (3: max_ulp, max_relative, max_absolute); `accuracy_value` is not varied alone, its legal values depend on the kind); 325 + 13 (`matmul` is a carrier: its base + 11 field variations, +3 reduce monoid members; the tuple-state monoids are not values of a scan's field); 313 + 12 (the window ops' `padding` vector became `padding_lo` + `padding_hi`: avg_pool, max_pool, im2col mint four more variations each); 307 + 6 (bitcast: target_dtype value vectors, board 427); 295 + 12 (iota: target_dtype x extents x axis value vectors, board 422); 294 + 1 (gather `oob_policy=reject`); 252 (0.9.1) + 32: the four norm ops take a u16 axis mask (norm_axes), which mints the subset variations

fn get<'a>(v: &'a EncodeVector, name: &str) -> &'a Value {
    &v.attrs.iter().find(|(n, _)| n == name).unwrap_or_else(|| panic!("{}: no `{name}`", v.op)).1
}
fn tok<'a>(v: &'a EncodeVector, name: &str) -> &'a str {
    match get(v, name) {
        Value::Token(t) => t,
        other => panic!("{}: `{name}` is {other:?}, not a token", v.op),
    }
}
fn byte(v: &EncodeVector, name: &str) -> u8 {
    match get(v, name) {
        Value::Byte(n) => *n,
        other => panic!("{}: `{name}` is {other:?}", v.op),
    }
}
fn flag(v: &EncodeVector, name: &str) -> bool {
    match get(v, name) {
        Value::Flag(b) => *b,
        other => panic!("{}: `{name}` is {other:?}", v.op),
    }
}
fn vecu32(v: &EncodeVector, name: &str) -> Vec<u32> {
    match get(v, name) {
        Value::Vector(e) => e.clone(),
        other => panic!("{}: `{name}` is {other:?}", v.op),
    }
}
fn axes(v: &EncodeVector) -> (Vec<usize>, usize) {
    let field = if v.attrs.iter().any(|(n, _)| n == "norm_axes") { "norm_axes" } else { "reduce_axes" };
    match get(v, field) {
        Value::Axes { axes, rank } => (axes.clone(), *rank),
        other => panic!("{}: {field} is {other:?}", v.op),
    }
}
fn oob(t: &str) -> OobPolicy {
    match t {
        "skip" => OobPolicy::Skip,
        "clamp" => OobPolicy::Clamp,
        "zero-fill" => OobPolicy::ZeroFill,
        "reject" => OobPolicy::Reject,
        _ => panic!("oob {t}"),
    }
}
fn idt(t: &str) -> IndexDtype {
    match t {
        "u32" => IndexDtype::U32,
        "i32" => IndexDtype::I32,
        "i64" => IndexDtype::I64,
        _ => panic!("index_dtype {t}"),
    }
}

fn monoid(t: &str) -> Monoid {
    match t {
        "sum" => Monoid::Sum,
        "prod" => Monoid::Prod,
        "max" => Monoid::Max,
        "min" => Monoid::Min,
        "welford" => Monoid::Welford,
        "online-softmax" => Monoid::OnlineSoftmax,
        "argmax" => Monoid::ArgMax,
        _ => panic!("monoid {t}"),
    }
}
fn fidelity(t: &str) -> MathFidelityOrd {
    match t {
        "bit-stable" => MathFidelityOrd::BitStable,
        "reduced-mantissa-permitted" => MathFidelityOrd::ReducedMantissa,
        _ => panic!("math_fidelity {t}"),
    }
}
/// The §6.1 ordinal of an accumulator token, from the classify.md table itself (an independent read of
/// the order `DTYPES` is expected to share).
fn acc_ordinal(t: &str) -> u8 {
    if t == "compute-dtype" {
        return 0;
    }
    let spec = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../spec/classify.md"))
        .unwrap()
        .replace("\r\n", "\n");
    let mut rows = spec.lines().filter_map(|l| {
        let c: Vec<&str> = l.split('|').map(str::trim).collect();
        (c.len() > 4 && c[1].starts_with('`') && c[2] != "---" && ["float", "int", "uint", "bool", "complex"].contains(&c[2]))
            .then(|| c[1].trim_matches('`').to_string())
    });
    let mut seen = Vec::new();
    for r in rows.by_ref() {
        if seen.contains(&r) {
            break; // the §6.1 table is the first run of rows; a repeated token starts another table
        }
        seen.push(r);
    }
    seen.iter().position(|d| d == t).unwrap_or_else(|| panic!("`{t}` not in the classify.md §6.1 table")) as u8 + 1
}

/// The hand encoder's bytes for a vector, `None` where `opattrs.rs` has no encoder for the op.
fn hand(v: &EncodeVector) -> Option<Vec<u8>> {
    Some(match v.op.as_str() {
        "reduce" => {
            let (a, r) = axes(v);
            opattrs::encode_reduce(
                monoid(tok(v, "monoid")), &a, r, flag(v, "keepdim"),
                acc_ordinal(tok(v, "accumulator")), fidelity(tok(v, "math_fidelity")),
            ).unwrap()
        }
        "prefix_scan" => {
            let (a, r) = axes(v);
            assert_eq!(a.len(), 1, "a scan folds exactly one axis");
            let ex = if tok(v, "exclusivity") == "inclusive" { ScanExclusivity::Inclusive } else { ScanExclusivity::Exclusive };
            opattrs::encode_prefix_scan(
                monoid(tok(v, "monoid")), a[0], r, ex,
                acc_ordinal(tok(v, "accumulator")), fidelity(tok(v, "math_fidelity")),
            ).unwrap()
        }
        "matmul" => opattrs::encode_matmul(
            acc_ordinal(tok(v, "accumulator")),
            fidelity(tok(v, "math_fidelity")),
            match tok(v, "accuracy_kind") {
                "none" => opattrs::AccuracyKind::None,
                "max_ulp" => opattrs::AccuracyKind::MaxUlp,
                "max_relative" => opattrs::AccuracyKind::MaxRelative,
                "max_absolute" => opattrs::AccuracyKind::MaxAbsolute,
                t => panic!("accuracy_kind {t}"),
            },
            match get(v, "accuracy_value") {
                Value::U64(n) => *n,
                other => panic!("matmul: `accuracy_value` is {other:?}"),
            },
        ),
        "gather" => opattrs::encode_gather(byte(v, "axis"), oob(tok(v, "oob_policy")), byte(v, "index_operand"), idt(tok(v, "index_dtype"))),
        "scatter" => {
            let c = match tok(v, "combine") {
                "assign" => ScatterCombine::Assign,
                "atomic-add" => ScatterCombine::AtomicAdd,
                "atomic-max" => ScatterCombine::AtomicMax,
                "atomic-min" => ScatterCombine::AtomicMin,
                t => panic!("combine {t}"),
            };
            opattrs::encode_scatter(byte(v, "axis"), c, oob(tok(v, "oob_policy")), byte(v, "index_operand"), idt(tok(v, "index_dtype")))
        }
        "sort_network" => {
            let d = if tok(v, "direction") == "ascending" { SortDirection::Ascending } else { SortDirection::Descending };
            opattrs::encode_sort_network(byte(v, "axis"), d, flag(v, "stability"))
        }
        "reduce_var" | "reduce_std" => {
            let (a, r) = axes(v);
            opattrs::encode_reduce_var(&a, r, flag(v, "keepdim"), flag(v, "bessel_correction")).unwrap()
        }
        "reduce_mean" | "reduce_norm2" | "logsumexp" | "any" | "all" => {
            let (a, r) = axes(v);
            opattrs::encode_reduction_family(&a, r, flag(v, "keepdim")).unwrap()
        }
        "argmax" | "argmin" => {
            let t = match tok(v, "tie_rule") {
                "lowest" => TieRule::Lowest,
                "highest" => TieRule::Highest,
                "any" => TieRule::Any,
                t => panic!("tie_rule {t}"),
            };
            opattrs::encode_arg_reduce(flag(v, "keepdim"), t)
        }
        "softmax" | "log_softmax" | "rms_norm" | "layer_norm" => {
            let (a, r) = axes(v);
            opattrs::encode_norm_axes(&a, r).unwrap()
        }
        "index_select" | "embedding" | "scatter_add" => {
            opattrs::encode_index_select(byte(v, "axis"), byte(v, "index_operand"), idt(tok(v, "index_dtype")))
        }
        "avg_pool" => opattrs::encode_avg_pool(
            &vecu32(v, "window_size"),
            &vecu32(v, "stride"),
            &vecu32(v, "dilation"),
            &vecu32(v, "padding_lo"),
            &vecu32(v, "padding_hi"),
            flag(v, "count_include_pad"),
        ).unwrap(),
        "im2col" => {
            let o = if tok(v, "output_column_ordering") == "channel-major" { ColumnOrdering::ChannelMajor } else { ColumnOrdering::TapMajor };
            opattrs::encode_im2col(&vecu32(v, "window_size"), &vecu32(v, "stride"), &vecu32(v, "dilation"), &vecu32(v, "padding_lo"), &vecu32(v, "padding_hi"), o).unwrap()
        }
        "cast" => {
            // independent of the generic encoder's table lookup: the ordinals this suite exercises, spelled out
            let target = match tok(v, "target_dtype") {
                "f16" => 1,
                "bf16" => 2,
                "f32" => 3,
                "i32" => 9,
                "f8e4m3fn" => 14,
                "f4e2m1" => 25,
                t => panic!("target_dtype {t} not in the hand table"),
            };
            let r = match tok(v, "rounding") {
                "nearest-even" => CastRounding::NearestEven,
                "toward-zero" => CastRounding::TowardZero,
                "toward-negative-infinity" => CastRounding::TowardNegInf,
                "toward-positive-infinity" => CastRounding::TowardPosInf,
                t => panic!("rounding {t}"),
            };
            let sat = if tok(v, "saturation") == "none" { CastSaturation::None } else { CastSaturation::Clamp };
            opattrs::encode_cast(target, r, sat)
        }
        "concat" => opattrs::encode_concat(byte(v, "axis")),
        "squeeze" | "unsqueeze" => opattrs::encode_axes_mask(byte(v, "axes")),
        "bitcast" => {
            let target = match tok(v, "target_dtype") {
                "f16" => 1,
                "bf16" => 2,
                "f32" => 3,
                "i32" => 9,
                "f8e4m3fn" => 14,
                "f4e2m1" => 25,
                t => panic!("target_dtype {t} not in the hand table"),
            };
            opattrs::encode_bitcast(target)
        }
        "iota" => {
            let target = match tok(v, "target_dtype") {
                "f16" => 1,
                "bf16" => 2,
                "f32" => 3,
                "i32" => 9,
                "f8e4m3fn" => 14,
                "f4e2m1" => 25,
                t => panic!("target_dtype {t} not in the hand table"),
            };
            opattrs::encode_iota(target, &vecu32(v, "extents"), byte(v, "axis")).unwrap()
        }
        _ => return None,
    })
}

// harness-internal: freshness of a committed generated artifact against its generator, no clause asserted
#[test]
fn committed_artifact_is_the_generator_output() {
    let committed = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/corpus/opattrs_value_vectors.json"))
        .expect("run `cargo run --bin emit_opattrs_value_vectors > conformance/corpus/opattrs_value_vectors.json`");
    assert_eq!(
        committed.replace("\r\n", "\n"),
        ov::emit_opattrs_value_vectors_json(),
        "opattrs_value_vectors.json is STALE: regenerate it"
    );
}

// harness-internal: cross-check of the suite's generic encoder against its own hand encoders (self-consistency, no clause asserted)
#[test]
fn generic_encoder_agrees_with_the_hand_encoders_on_every_vector() {
    let (mut compared, mut skipped) = (0, 0);
    for v in encode_vectors() {
        match hand(&v) {
            Some(h) => {
                assert_eq!(h, v.blob, "{} tc {} ({}): hand encoder disagrees with the generic one", v.op, v.tc_id, v.tag);
                compared += 1;
            }
            None => skipped += 1,
        }
    }
    // generic-only (no hand encoder in opattrs.rs): max_pool (21)
    assert_eq!(skipped, 21, "max_pool is generic-only");
    assert_eq!(compared + skipped, POPULATION, "population is pinned");
}

// Backs[enforced]: KISS-OPS-6.19-0027 — the gather clamp blob is exactly the bytes `00 02 01 02` (axis, oob_policy, index_operand, index_dtype in order)
// Backs[enforced]: KISS-OPS-6.19-0028 — the scatter atomic-add blob is exactly `00 02 01 01 03` (axis, combine, fixed-skip oob_policy, index_operand, index_dtype)
// Backs[enforced]: KISS-OPS-6.19-0030 — the reduce_var blob is exactly `FF FF 01 00` (reduce_axes u16, fixed keepdim, bessel_correction)
// Backs[enforced]: KISS-OPS-6.19-0032 — the non-square avg_pool blob is the exact 37 bytes (four window vectors then count_include_pad)
#[test]
fn generic_encoder_reproduces_the_spec_appendix_e2_blobs() {
    let enc = |op: &str, a: Attrs| encode(op, &a).expect("encodes");
    let s = |t: &str| Value::Token(t.into());
    let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02X}")).collect::<Vec<_>>().join(" ");
    let g = enc("gather", vec![("axis".into(), Value::Byte(0)), ("oob_policy".into(), s("clamp")), ("index_operand".into(), Value::Byte(1)), ("index_dtype".into(), s("i32"))]);
    assert_eq!(hex(&g), "00 02 01 02", "E.2 gather clamp");
    let sc = enc("scatter", vec![("axis".into(), Value::Byte(0)), ("combine".into(), s("atomic-add")), ("oob_policy".into(), s("skip")), ("index_operand".into(), Value::Byte(1)), ("index_dtype".into(), s("i64"))]);
    assert_eq!(hex(&sc), "00 02 01 01 03", "E.2 scatter atomic-add");
    let rv = enc("reduce_var", vec![("reduce_axes".into(), Value::Axes { axes: vec![0, 1], rank: 2 }), ("keepdim".into(), Value::Flag(true)), ("bessel_correction".into(), Value::Flag(false))]);
    assert_eq!(hex(&rv), "FF FF 01 00", "E.2 reduce_var population");
    let ap = enc(
        "avg_pool",
        vec![
            ("window_size".into(), Value::Vector(vec![3, 5])),
            ("stride".into(), Value::Vector(vec![1, 2])),
            ("dilation".into(), Value::Vector(vec![1, 1])),
            ("padding_lo".into(), Value::Vector(vec![0, 0])),
            ("padding_hi".into(), Value::Vector(vec![0, 0])),
            ("count_include_pad".into(), Value::Flag(true)),
        ],
    );
    assert_eq!(
        hex(&ap),
        "02 03 00 00 00 05 00 00 00 02 01 00 00 00 02 00 00 00 02 01 00 00 00 01 00 00 00 02 00 00 00 00 00 00 00 00 02 00 00 00 00 00 00 00 00 01",
        "E.2 non-square avg_pool (46 bytes)"
    );
}

// Backs[enforced]: KISS-OPS-6.19-0020 — rank-1 sole axis and a rank-3 full reduction encode 0xFFFF (never 0x0001/0x0007), trailing 0xFFFE, subset mask otherwise
// Backs[enforced]: KISS-OPS-6.19-0038 — an empty axis set (0x0000) is refused, never emitted
#[test]
fn rank_sensitivity_of_reduce_axes_matches_the_spec_examples() {
    // §6.19-0020 / Appendix E.1: the rank is NOT in the blob, so these share or split bytes by design
    assert_eq!(ov::reduce_axes_word(&[0], 1).unwrap(), 0xFFFF, "rank-1 sole axis is all-axes");
    assert_eq!(ov::reduce_axes_word(&[0, 1, 2], 3).unwrap(), 0xFFFF, "rank-3 full is not 07 00");
    assert_eq!(ov::reduce_axes_word(&[0], 2).unwrap(), 0x0001);
    assert_eq!(ov::reduce_axes_word(&[1], 2).unwrap(), 0xFFFE, "trailing");
    assert_eq!(ov::reduce_axes_word(&[0, 2], 3).unwrap(), 0x0005);
    assert!(ov::reduce_axes_word(&[], 2).is_err(), "0x0000 is unreachable (§6.19-0038)");
    assert!(ov::reduce_axes_word(&[2], 2).is_err());
}

// harness-internal: the byte equality is asserted inside equivalences(); this body only counts the pairs
#[test]
fn defaulted_and_explicit_equal_attributes_give_identical_bytes() {
    let eqs = equivalences();
    assert_eq!(
        eqs.len(),
        18,
        "gather, scatter, sort_network, reduce_var, reduce_std, avg_pool, im2col, reduce, prefix_scan, cast,          reduce_mean, reduce_norm2, logsumexp, any, all, argmax, argmin"
    );
    for e in &eqs {
        assert!(!e.omitted.is_empty(), "{}: an equivalence that omits nothing proves nothing", e.op);
    }
}

// harness-internal: non-vacuity check of the suite's own generated vector population (distinct pairs recorded), no clause asserted
#[test]
fn every_variation_that_differs_is_recorded_distinct_and_none_is_vacuous() {
    let vs = encode_vectors();
    let distinct = ov::distinct_pairs(&vs);
    assert!(distinct.len() >= 100, "distinct pairs: {}", distinct.len());
    for (a, b, op) in &distinct {
        let (va, vb) = (&vs[*a as usize - 1], &vs[*b as usize - 1]);
        assert_eq!((va.tc_id, vb.tc_id), (*a, *b));
        assert_eq!(&va.op, op);
        assert_ne!(va.blob, vb.blob);
    }
}

// Backs[enforced]: KISS-OPS-6.19-0025 — the reduce blob is exactly 6 bytes `01 FF FF 01 00 01`, math_fidelity ordinal 1|2 never 0, a non-float accumulator is refused
// Backs[enforced]: KISS-OPS-6.19-0026 — every prefix_scan blob is the 6-byte monoid/reduce_axes/exclusivity/accumulator/math_fidelity form with the fidelity byte 1 or 2
#[test]
fn reduce_and_prefix_scan_are_minted_at_six_bytes_with_the_pinned_ordinals() {
    // board 201 ("Accept Fuel's table.") pinned `math_fidelity`; nothing is withheld any more.
    assert!(not_emitted().is_empty(), "no carrier op may be withheld once its fields are pinned");
    let schemas = parse_table();
    for op in ["reduce", "prefix_scan"] {
        let s = schemas.iter().find(|s| s.op == op).expect("carrier op");
        let names: Vec<&str> = s.fields.iter().map(|f| f.name.as_str()).collect();
        assert!(names.contains(&"accumulator") && names.contains(&"math_fidelity"), "{op}: {names:?}");
        assert!(!names.contains(&"math_precision"), "{op}: the field is spelled math_fidelity: {names:?}");
        assert_eq!(s.fixed_width(), Some(6), "{op}: the table says 6 bytes");
        let vs: Vec<_> = encode_vectors().into_iter().filter(|v| v.op == op).collect();
        assert!(vs.len() >= 8, "{op}: minted {} vectors", vs.len());
        assert!(vs.iter().all(|v| v.blob.len() == 6), "{op}: every blob is 6 bytes");
        // the last byte is the math_fidelity ordinal: only 1 or 2, never the reserved 0.
        assert!(vs.iter().all(|v| matches!(*v.blob.last().unwrap(), 1 | 2)), "{op}: fidelity byte");
        // a non-default accumulator and a non-default fidelity each appear (not just the defaults).
        assert!(vs.iter().any(|v| v.blob[4] != 0), "{op}: no non-default accumulator vector");
        assert!(vs.iter().any(|v| *v.blob.last().unwrap() == 2), "{op}: no reduced-mantissa vector");
    }
    // the hand encoder now agrees with Appendix E.2's 6-byte form
    let b = opattrs::encode_reduce(Monoid::Sum, &[0, 1], 2, true, 0, MathFidelityOrd::BitStable).unwrap();
    assert_eq!(b, vec![0x01, 0xFF, 0xFF, 0x01, 0x00, 0x01]);
    // an accumulator that is not a float, or a non-dtype, is a typed refusal, never a byte
    let bad = |acc: &str| {
        encode(
            "reduce",
            &vec![
                ("monoid".into(), Value::Token("sum".into())),
                ("reduce_axes".into(), Value::Axes { axes: vec![0], rank: 1 }),
                ("keepdim".into(), Value::Flag(true)),
                ("accumulator".into(), Value::Token(acc.into())),
                ("math_fidelity".into(), Value::Token("bit-stable".into())),
            ],
        )
    };
    assert!(bad("f32").is_ok());
    for no in ["i32", "bool", "f8e6m2", "not-a-dtype"] {
        assert!(bad(no).is_err(), "accumulator `{no}` must be refused");
    }
}

// harness-internal: guards the suite's treatment of `keepdim` as a real (non-fixed) flag against drift in the spec prose; asserts text, not an implementation
#[test]
fn keepdim_is_a_real_flag_and_the_clause_says_so() {
    // `is_fixed` no longer special-cases `keepdim`; the clause is the authority
    let spec = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../spec/ops.md")).unwrap().replace("\r\n", "\n");
    let at = spec.find("KISS-OPS-6.19-0030").expect("clause");
    let clause = &spec[at..at + 700];
    assert!(clause.contains("`keepdim` (bool `u8`, default `1`"), "6.19-0030 no longer says keepdim defaults to 1");
    assert!(!clause.contains("`keepdim` (bool `u8`, fixed"), "6.19-0030 still says keepdim is fixed");
    assert!(spec.contains("`MAX_RANK = 8` and `MAX_OPERANDS = 16`"), "pinned constants moved");
}

// ---- controls: the cross-check must be able to go red -----------------------------------------

// harness-internal: negative control proving the suite's hand-vs-generic cross-check can go red
#[test]
fn control_a_swapped_field_order_is_caught() {
    let mut schema = parse_table().into_iter().find(|s| s.op == "gather").unwrap();
    schema.fields.swap(0, 1); // oob_policy before axis
    let v = encode_vectors().into_iter().find(|v| v.op == "gather" && v.tag.starts_with("vary:oob_policy")).unwrap();
    // the swapped schema cannot even take the attrs (axis is a Byte, oob_policy a token), and where it can
    // the bytes differ from the hand encoder's
    match ov::encode_with_schema(&schema, &v.attrs) {
        Err(_) => {}
        Ok(b) => assert_ne!(Some(b), hand(&v)),
    }
}

// Backs[enforced]: KISS-OPS-6.19-0037 — an encoder refuses to emit an axis field >= MAX_RANK (axis 8)
#[test]
fn control_a_wrong_token_or_missing_field_is_refused_not_guessed() {
    let mut a: Attrs = ov::base_attrs("gather").unwrap();
    a[1].1 = Value::Token("wrap-around".into());
    assert!(encode("gather", &a).is_err(), "an unknown token must not become a byte");
    let mut b = ov::base_attrs("gather").unwrap();
    b.pop();
    assert!(encode("gather", &b).is_err(), "a missing mandatory field must not default silently");
    let mut c = ov::base_attrs("gather").unwrap();
    c[0].1 = Value::Byte(8);
    assert!(encode("gather", &c).is_err(), "axis >= MAX_RANK is refused (§6.19-0037)");
}
