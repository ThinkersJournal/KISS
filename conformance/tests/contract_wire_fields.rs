// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two optional fields CireSnave approved on 2026-12-17 (board 677, items 890 "b" and 891 "b"):
//! the Guarantees `accumulation_k` (KISS-CONTRACT-6.8-0015) and the Interface `output_extents`
//! (KISS-CONTRACT-6.5-0021). Each drives the SHIPPED readers, with an accepted and a declined arm.

use kiss_conformance::contract::{
    appendix_c_body, appendix_c_guarantees_block, check_record_consistency, Document, parse_guarantees_block, parse_interface_block,
    render_block, RecordDecline, SectionDecline, Value,
};
use kiss_conformance::dispatch_expr::LaunchScalars;
use kiss_conformance::wire_fields::{
    accumulator_keyed_by_key, check_output_extents, parse_accumulation_k, parse_numerics_assumptions, parse_output_extents,
    ExtentsDecline, KDecline, NumericsDecline, OutputExtents, ShapeCheck,
};

fn with_line(mut block: Vec<u8>, line: &str) -> Vec<u8> {
    block.extend_from_slice(line.as_bytes());
    block.push(b'\n');
    block
}

// Backs[enforced]: KISS-CONTRACT-6.8-0015 — `accumulation_k` is optional and pinned last after `entry_exit_visibility`; its value is an ascending array of `<S>/<A>{k=<real>}` with a finite positive real and no duplicate; any other spelling is a typed decline
#[test]
fn test_contract_accumulation_k_field() {
    let golden = appendix_c_guarantees_block();
    // Control: absent parses (no field moves), present and last parses.
    assert!(parse_guarantees_block(&golden).is_ok());
    let good = "[f32/f32{k=f32:3f800000}]";
    let b = with_line(golden.clone(), &format!("accumulation_k = {good}"));
    assert_eq!(parse_guarantees_block(&b).unwrap().last().map(|(k, _)| k.as_str()), Some("accumulation_k"));
    // After `entry_exit_visibility` when both are present; before it breaks the pinned order.
    let both = with_line(with_line(golden.clone(), "entry_exit_visibility = caller-ordered"), &format!("accumulation_k = {good}"));
    assert!(parse_guarantees_block(&both).is_ok());
    let swapped = with_line(with_line(golden.clone(), &format!("accumulation_k = {good}")), "entry_exit_visibility = caller-ordered");
    assert_eq!(parse_guarantees_block(&swapped), Err(SectionDecline::WrongOrder));

    // Two elements, ascending by the bytes of `<S>/<A>`.
    let two = parse_accumulation_k("[bf16/f32{k=f32:3f800000}, f16/f32{k=f64:3ff0000000000000}]").unwrap();
    assert_eq!((two[0].compute, two[1].compute), ("bf16", "f16"));

    // The declines, each distinct.
    for (bad, want) in [
        ("f32/f32{k=f32:3f800000}", KDecline::NotAnArray),
        ("[]", KDecline::NotAnArray),
        ("[f32/f32]", KDecline::Malformed("f32/f32".into())),
        ("[f32/f32{k=f32:3f800000]", KDecline::Malformed("f32/f32{k=f32:3f800000".into())),
        ("[nope/f32{k=f32:3f800000}]", KDecline::UnknownDtype("nope".into())),
        ("[f32/f32{k=1.5}]", KDecline::BadReal("1.5".into())),
        ("[f32/f32{k=f32:3F800000}]", KDecline::BadReal("f32:3F800000".into())),
        ("[f32/f32{k=f32:00000000}]", KDecline::NotFiniteAndPositive("f32:00000000".into())),
        ("[f32/f32{k=f32:bf800000}]", KDecline::NotFiniteAndPositive("f32:bf800000".into())),
        ("[f32/f32{k=f32:7f800000}]", KDecline::NotFiniteAndPositive("f32:7f800000".into())),
        ("[f32/f32{k=f32:7fc00000}]", KDecline::NotFiniteAndPositive("f32:7fc00000".into())),
        ("[f32/f32{k=f32:3f800000}, f32/f32{k=f32:40000000}]", KDecline::Duplicate("f32/f32".into())),
        ("[f32/f32{k=f32:3f800000}, bf16/f32{k=f32:3f800000}]", KDecline::NotAscending("bf16/f32".into())),
    ] {
        assert_eq!(parse_accumulation_k(bad), Err(want), "{bad}");
    }
    // The same declines reach the section reader as a typed field decline.
    let b = with_line(golden.clone(), "accumulation_k = [f32/f32{k=f32:00000000}]");
    assert_eq!(
        parse_guarantees_block(&b),
        Err(SectionDecline::BadFieldValue { field: "accumulation_k", got: "[f32/f32{k=f32:00000000}]".into() })
    );
}

// Backs[enforced]: KISS-CONTRACT-6.8-0016 — `numerics_assumptions` is optional and pinned last after `accumulation_k`; its value is a strictly ascending array from the closed set `finite-inputs`, `flush-subnormals`; `[]`, an unknown token, a repeat and a wrong order decline; `flush-subnormals` declines with a `bit-stable` `math_fidelity`, `finite-inputs` does not.
#[test]
fn test_contract_numerics_assumptions_field() {
    let golden = appendix_c_guarantees_block();
    // Control: absent parses and the golden is `bit-stable`.
    assert!(parse_guarantees_block(&golden).is_ok());
    assert!(String::from_utf8(golden.clone()).unwrap().contains("math_fidelity = bit-stable"));
    // Accepts: each token alone, both together, and `finite-inputs` with `bit-stable`.
    for good in ["[finite-inputs]"] {
        let b = with_line(golden.clone(), &format!("numerics_assumptions = {good}"));
        assert_eq!(parse_guarantees_block(&b).unwrap().last().map(|(k, _)| k.as_str()), Some("numerics_assumptions"), "{good}");
    }
    // After `accumulation_k` when both are present; before it breaks the pinned order.
    let ak = "accumulation_k = [f32/f32{k=f32:3f800000}]";
    let na = "numerics_assumptions = [finite-inputs]";
    assert!(parse_guarantees_block(&with_line(with_line(golden.clone(), ak), na)).is_ok());
    assert_eq!(parse_guarantees_block(&with_line(with_line(golden.clone(), na), ak)), Err(SectionDecline::WrongOrder));
    // `flush-subnormals` is fine once the fidelity is not `bit-stable`.
    let relaxed = String::from_utf8(golden.clone()).unwrap().replace("math_fidelity = bit-stable", "math_fidelity = contraction-permitted");
    for good in ["[flush-subnormals]", "[finite-inputs, flush-subnormals]"] {
        let b = with_line(relaxed.clone().into_bytes(), &format!("numerics_assumptions = {good}"));
        assert!(parse_guarantees_block(&b).is_ok(), "{good}");
    }

    for (bad, want) in [
        ("finite-inputs", NumericsDecline::NotAnArray),
        ("[]", NumericsDecline::NotAnArray),
        ("[finite-inputs, ]", NumericsDecline::UnknownToken(String::new())),
        ("[fast-math]", NumericsDecline::UnknownToken("fast-math".into())),
        ("[finite-inputs, finite-inputs]", NumericsDecline::Duplicate("finite-inputs".into())),
        ("[flush-subnormals, finite-inputs]", NumericsDecline::NotAscending("finite-inputs".into())),
        ("[flush-subnormals]", NumericsDecline::FlushWithBitStable),
        ("[finite-inputs, flush-subnormals]", NumericsDecline::FlushWithBitStable),
    ] {
        assert_eq!(parse_numerics_assumptions(bad, "bit-stable"), Err(want), "{bad}");
    }
    // Control: `finite-inputs` alone is accepted under `bit-stable`.
    assert_eq!(parse_numerics_assumptions("[finite-inputs]", "bit-stable"), Ok(vec!["finite-inputs"]));
    // The same declines reach the section reader as a typed field decline.
    for bad in ["[]", "[flush-subnormals]"] {
        let b = with_line(golden.clone(), &format!("numerics_assumptions = {bad}"));
        assert_eq!(
            parse_guarantees_block(&b),
            Err(SectionDecline::BadFieldValue { field: "numerics_assumptions", got: bad.into() })
        );
    }
}

// Backs[enforced]: KISS-CONTRACT-6.8-0015 — an accumulator-keyed cell (a reduction or contraction key) whose Guarantees carries no `accumulation_k` is a typed decline, and carrying one clears it
#[test]
fn test_contract_accumulation_k_required_on_accumulator_cell() {
    assert!(accumulator_keyed_by_key("sk8|rdc|f32|cuda:sm89|ix32|warp|r2|co/00/v1/d8/f/f32;co/02/v1/da/f/f32|rlast"));
    assert!(accumulator_keyed_by_key("sk8|ctr|f32|cuda:sm89|ix32|block|r2|x|y"));
    // Control: the golden is an element-wise cell, which owes no `accumulation_k`.
    assert!(!accumulator_keyed_by_key(
        "sk8|ew2|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;st/00/v1/d16/f/f32;co/00/v4/d16/f/f32|-"
    ));
    // The golden document with its accept_predicate (Identity and Capabilities alike) swapped for a
    // reduction key; the second copy also carries the field, inserted last in the Guarantees block.
    let body = String::from_utf8(appendix_c_body()).unwrap();
    let ew2 = "sk8|ew2|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;st/00/v1/d16/f/f32;co/00/v4/d16/f/f32|-";
    let rdc = "sk8|rdc|f32|cuda:sm89|ix32|warp|r2|co/00/v1/d8/f/f32;co/02/v1/da/f/f32|rlast";
    assert_eq!(body.matches(ew2).count(), 2, "control: the golden names its key in Identity and Capabilities");
    let swapped = body.replace(ew2, rdc);
    let doc = |b: String| Document { contract_kind: "kiss-contract".into(), contract_version: "8".into(), body: b.into_bytes() }.encode();
    let without = doc(swapped.clone());
    let marker = "[section:7:provenance]";
    assert_eq!(swapped.matches(marker).count(), 1);
    let with = doc(swapped.replace(marker, &format!("accumulation_k = [f32/f32{{k=f32:3f800000}}]\n{marker}")));
    assert!(matches!(
        check_record_consistency(&without),
        Err(RecordDecline::AccumulationKMissing { .. })
    ));
    assert_eq!(check_record_consistency(&with), Ok(()));
}

fn scalars(rank: u32) -> LaunchScalars {
    LaunchScalars {
        rank,
        n: 12,
        extents: vec![vec![3, 4], vec![3, 4]],
        strides: vec![vec![4, 1], vec![4, 1]],
        idx_extents: vec![],
        off: vec![0, 0],
        ws_bytes: None,
        param: vec![],
    }
}

fn interface(extra: &[(&str, &str)]) -> Vec<u8> {
    let mut f: Vec<(&str, &str)> = vec![
        ("entry_point", "k"),
        ("rank", "2"),
        ("positional_signature", "[]"),
        ("launch_scalars", "[]"),
        ("count_unit", "elements"),
        ("in_place", "none"),
        ("alignment_bytes", "16"),
    ];
    f.extend_from_slice(extra);
    let vals: Vec<(&str, Value)> = f.iter().map(|(k, v)| (*k, Value::Str((*v).to_string()))).collect();
    render_block(3, "interface", &vals)
}

// Backs[enforced]: KISS-CONTRACT-6.5-0021 — `output_extents` is optional and pinned last after `output_layouts`; one element per output operand, each `-` or `extents(...)` with exactly `rank` expressions; count, arity, whitespace and grammar failures are typed declines
#[test]
fn test_contract_output_extents_field() {
    // Control: absent parses with seven fields; present parses with eight; with output_layouts first, nine.
    assert_eq!(parse_interface_block(&interface(&[])).map(|f| f.len()), Ok(7));
    let good = "[extents(extents0[0],extents0[1]), -]";
    assert_eq!(parse_interface_block(&interface(&[("output_extents", good)])).map(|f| f.len()), Ok(8));
    assert_eq!(
        parse_interface_block(&interface(&[("output_layouts", "[dense, -]"), ("output_extents", good)])).map(|f| f.len()),
        Ok(9)
    );
    // Before `output_layouts` breaks the pinned order.
    assert_eq!(
        parse_interface_block(&interface(&[("output_extents", good), ("output_layouts", "[dense, -]")])),
        Err(SectionDecline::WrongOrder)
    );
    // Block-level: arity mismatch reaches the section reader as a field decline.
    let b = interface(&[("output_extents", "[extents(n)]")]);
    assert!(matches!(parse_interface_block(&b), Err(SectionDecline::BadFieldValue { field: "output_extents", .. })));

    let s = scalars(2);
    let parsed = parse_output_extents(good, 2, &s).unwrap();
    assert_eq!(parsed[0], OutputExtents::Axes(vec!["extents0[0]".into(), "extents0[1]".into()]));
    assert_eq!(parsed[1], OutputExtents::Undetermined);
    // Declines.
    assert_eq!(parse_output_extents("[-]", 2, &s), Err(ExtentsDecline::CountMismatch { want: 2, got: 1 }));
    assert_eq!(parse_output_extents("-", 1, &s), Err(ExtentsDecline::NotAnArray));
    assert_eq!(parse_output_extents("[extents(n)]", 1, &s), Err(ExtentsDecline::RankMismatch { want: 2, got: 1 }));
    assert_eq!(parse_output_extents("[extents(n,n,n)]", 1, &s), Err(ExtentsDecline::RankMismatch { want: 2, got: 3 }));
    assert_eq!(parse_output_extents("[extents(n, 4)]", 1, &s), Err(ExtentsDecline::CountMismatch { want: 1, got: 2 }));
    assert_eq!(parse_output_extents("[shape(n,4)]", 1, &s), Err(ExtentsDecline::Malformed("shape(n,4)".into())));
    assert!(matches!(parse_output_extents("[extents(n,wobble)]", 1, &s), Err(ExtentsDecline::BadExpression(_))));
    assert!(matches!(parse_output_extents("[extents(n,0-1)]", 1, &s), Err(ExtentsDecline::BadExpression(_))));
    assert!(matches!(parse_output_extents("[extents(n,007)]", 1, &s), Err(ExtentsDecline::BadExpression(_))));
}

// Backs[enforced]: KISS-CONTRACT-6.4-0011 — the declared per-output extents are evaluated and compared with the shape rule: equal is consistent, unequal inconsistent, and an output stated `-` is undetermined, never inconsistent
#[test]
fn test_contract_output_extents_shape_check() {
    let s = scalars(2);
    let stated = parse_output_extents("[extents(extents0[0],extents0[1]), -]", 2, &s).unwrap();
    assert_eq!(check_output_extents(&stated[0], &s, &[3, 4]), ShapeCheck::Match);
    assert_eq!(check_output_extents(&stated[0], &s, &[3, 5]), ShapeCheck::Mismatch);
    assert_eq!(check_output_extents(&stated[0], &s, &[3]), ShapeCheck::Mismatch);
    assert_eq!(check_output_extents(&stated[1], &s, &[3, 5]), ShapeCheck::Undetermined);
}
