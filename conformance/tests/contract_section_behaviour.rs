// SPDX-License-Identifier: MIT OR Apache-2.0
//! Behavioural tests for Contract section schemas whose earlier credit rested on spec text only
//! (#458): each one runs the reference reader and writer, so a broken implementation fails it.

use kiss_conformance::contract::{
    appendix_c_body, appendix_c_capabilities_block, appendix_c_guarantees_block,
    appendix_c_identity_block, appendix_c_provenance_block, check_record_consistency,
    parse_guarantees_block, parse_identity_block, parse_provenance_block, parse_semantics_block,
    Document, RecordDecline, SectionDecline,
};
use kiss_conformance::dispatch::{parse_dispatch_block, DispatchDecline, DispatchModel};
use kiss_conformance::section_vectors::read_full_document;

const IDENTITY: [&str; 7] = [
    "contract_kind",
    "contract_version",
    "kernel_name",
    "revision_hash",
    "accept_predicate",
    "op_identity",
    "target_capability",
];

fn block(heading: &str, lines: &[&str]) -> Vec<u8> {
    let mut out = format!("{heading}\n");
    for l in lines {
        out.push_str(l);
        out.push('\n');
    }
    out.into_bytes()
}

fn lines_of(block: &[u8]) -> Vec<String> {
    let text = std::str::from_utf8(block).expect("UTF-8 block");
    text.lines().skip(1).map(str::to_string).collect()
}

fn identity(lines: &[String]) -> Result<Vec<(String, String)>, SectionDecline> {
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    parse_identity_block(&block("[section:1:identity]", &refs))
}

// Backs[stated]: KISS-CONTRACT-6.3-0001
#[test]
fn test_contract_identity_field_schema() {
    let written = appendix_c_identity_block();
    let fields = parse_identity_block(&written).expect("KISS-CONTRACT-6.3-0001: the written block reads");
    let keys: Vec<&str> = fields.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(keys, IDENTITY, "KISS-CONTRACT-6.3-0001: the writer emits the seven fields in order");

    let lines = lines_of(&written);
    for (i, name) in IDENTITY.iter().enumerate() {
        let mut without = lines.clone();
        without.remove(i);
        assert_eq!(
            identity(&without),
            Err(SectionDecline::MissingField((*name).to_string())),
            "KISS-CONTRACT-6.3-0001: an omitted field is declined"
        );
    }
    for i in 0..IDENTITY.len() - 1 {
        let mut swapped = lines.clone();
        swapped.swap(i, i + 1);
        assert_eq!(
            identity(&swapped),
            Err(SectionDecline::WrongOrder),
            "KISS-CONTRACT-6.3-0001: neighbours {i} and {} swapped is declined",
            i + 1
        );
    }
    let mut extra = lines;
    extra.push("vendor_note = x".to_string());
    assert_eq!(
        identity(&extra),
        Err(SectionDecline::UnknownField("vendor_note".to_string())),
        "KISS-CONTRACT-6.3-0001: exactly these fields, so an eighth is declined"
    );
}

fn semantics(lines: &[&str]) -> Result<Vec<(String, String)>, SectionDecline> {
    parse_semantics_block(&block("[section:2:semantics]", lines))
}

/// The Appendix C document with its Semantics block replaced by `with` (empty: removed).
fn document_with_semantics(with: &str) -> Vec<u8> {
    let body = String::from_utf8(appendix_c_body()).expect("UTF-8 body");
    let start = body.find("[section:2:semantics]\n").expect("semantics heading");
    let end = body.find("[section:3:interface]\n").expect("interface heading");
    let body = format!("{}{with}{}", &body[..start], &body[end..]).into_bytes();
    Document { contract_kind: "kiss-contract".into(), contract_version: "5".into(), body }.encode()
}

fn full_read_fault(semantics: &str) -> Option<(&'static str, &'static str)> {
    read_full_document(&document_with_semantics(semantics)).err().map(|d| (d.section, d.tag))
}

// Backs[stated]: KISS-CONTRACT-6.4-0001
#[test]
fn test_contract_semantics_mandatory() {
    const HEAD: &str = "[section:2:semantics]\n";
    const KIND: &str = "semantics_kind = machine-checkable-IR";
    const DAG: &str = "op_dag = [Op{add; ; []}]";
    const NOTE: &str = "human_annotation = adds two tensors";

    let plain = format!("{HEAD}{KIND}\n{DAG}\n");
    assert_eq!(full_read_fault(&plain), None, "KISS-CONTRACT-6.4-0001: no annotation is permitted");
    let noted = format!("{HEAD}{KIND}\n{DAG}\n{NOTE}\n");
    assert_eq!(full_read_fault(&noted), None, "KISS-CONTRACT-6.4-0001: an annotation last is permitted");

    assert_eq!(
        full_read_fault(""),
        Some(("semantics", "missing-section")),
        "KISS-CONTRACT-6.4-0001: a contract without a Semantics section is declined"
    );
    for (lines, missing) in [([DAG], "semantics_kind"), ([KIND], "op_dag")] {
        assert_eq!(
            semantics(&lines),
            Err(SectionDecline::MissingField(missing.to_string())),
            "KISS-CONTRACT-6.4-0001: {missing} is not optional"
        );
    }
    for misplaced in [[NOTE, KIND, DAG], [KIND, NOTE, DAG], [DAG, KIND, NOTE]] {
        assert_eq!(
            semantics(&misplaced),
            Err(SectionDecline::WrongOrder),
            "KISS-CONTRACT-6.4-0001: the order is kind, dag, annotation: {misplaced:?}"
        );
    }
    let other_kind = format!("{HEAD}semantics_kind = prose\n{DAG}\n");
    assert_eq!(
        full_read_fault(&other_kind),
        Some(("semantics", "bad-semantics-kind")),
        "KISS-CONTRACT-6.4-0001: semantics_kind has exactly two values"
    );
}

fn dispatch(lines: &[&str]) -> Result<DispatchModel, DispatchDecline> {
    parse_dispatch_block(&block("[section:4:dispatch]", lines))
}

// Backs[stated]: KISS-CONTRACT-6.6-0001
#[test]
fn test_contract_dispatch_field_schema() {
    const DOMAIN: &str = "invocation_domain = extents0[0]";
    const SIZING: &str = "workgroup_sizing = 256";
    const GRID: &str = "count_to_grid = ceil_div(n, 256)";
    const SENTINEL: &str = "dispatch_model = geometry-agnostic";

    let declared = dispatch(&[DOMAIN, SIZING, GRID]).expect("KISS-CONTRACT-6.6-0001: three fields read");
    assert_eq!(
        declared.render_block(),
        block("[section:4:dispatch]", &[DOMAIN, SIZING, GRID]),
        "KISS-CONTRACT-6.6-0001: the writer emits the three fields in order"
    );
    assert_eq!(dispatch(&[SENTINEL]), Ok(DispatchModel::GeometryAgnostic), "KISS-CONTRACT-6.6-0001: sentinel");

    let subsets: [&[&str]; 6] =
        [&[DOMAIN], &[SIZING], &[GRID], &[DOMAIN, SIZING], &[DOMAIN, GRID], &[SIZING, GRID]];
    let reordered: [&[&str]; 2] = [&[SIZING, DOMAIN, GRID], &[DOMAIN, GRID, SIZING]];
    for bad in subsets.into_iter().chain(reordered) {
        assert_eq!(
            dispatch(bad),
            Err(DispatchDecline::PartialGeometry),
            "KISS-CONTRACT-6.6-0001: a subset or reordering is declined: {bad:?}"
        );
    }
    for field in [DOMAIN, SIZING, GRID] {
        assert_eq!(
            dispatch(&[SENTINEL, field]),
            Err(DispatchDecline::SentinelWithGeometry),
            "KISS-CONTRACT-6.6-0001: the sentinel excludes {field}"
        );
    }
    for retired in ["thread_mapping = n", "addressing_rule = n", "provider_internal = true"] {
        assert!(
            matches!(dispatch(&[DOMAIN, SIZING, GRID, retired]), Err(DispatchDecline::UnknownField(_))),
            "KISS-CONTRACT-6.6-0001: no field beyond the three: {retired}"
        );
    }
    assert_eq!(dispatch(&[]), Err(DispatchDecline::Empty), "KISS-CONTRACT-6.6-0001: neither alternative");
}

type SectionReader = fn(&[u8]) -> Result<Vec<(String, String)>, SectionDecline>;

fn value_of<'a>(lines: &'a [String], key: &str) -> Option<&'a str> {
    lines.iter().find_map(|l| l.strip_prefix(key)?.strip_prefix(" = "))
}

/// The Appendix C document with the Provenance `cost_provenance` set to `value`.
fn document_with_provenance_cost(value: &str) -> Vec<u8> {
    let body = String::from_utf8(appendix_c_body()).expect("UTF-8 body");
    let start = body.find("[section:7:provenance]\n").expect("provenance heading");
    let old = lines_of(&appendix_c_provenance_block());
    let old = value_of(&old, "cost_provenance").expect("provenance carries cost_provenance");
    let tail = body[start..].replace(
        &format!("cost_provenance = {old}\n"),
        &format!("cost_provenance = {value}\n"),
    );
    let body = format!("{}{tail}", &body[..start]).into_bytes();
    Document { contract_kind: "kiss-contract".into(), contract_version: "5".into(), body }.encode()
}

// Backs[stated]: KISS-CONTRACT-6.8-0007
#[test]
fn test_contract_cost_single_home() {
    let capabilities = lines_of(&appendix_c_capabilities_block());
    let cost = value_of(&capabilities, "cost").expect("KISS-CONTRACT-6.8-0007: Capabilities carries cost");
    let others: [(&str, Vec<u8>, SectionReader); 2] = [
        ("guarantees", appendix_c_guarantees_block(), parse_guarantees_block),
        ("provenance", appendix_c_provenance_block(), parse_provenance_block),
    ];
    for (name, written, read) in others {
        assert!(read(&written).is_ok(), "KISS-CONTRACT-6.8-0007: the written {name} block reads");
        assert_eq!(
            value_of(&lines_of(&written), "cost"),
            None,
            "KISS-CONTRACT-6.8-0007: the writer puts no cost in {name}"
        );
        let mut duplicated = written.clone();
        duplicated.extend_from_slice(format!("cost = {cost}\n").as_bytes());
        assert_eq!(
            read(&duplicated),
            Err(SectionDecline::UnknownField("cost".to_string())),
            "KISS-CONTRACT-6.8-0007: a cost duplicated into {name} is declined"
        );
    }

    let guarantees = lines_of(&appendix_c_guarantees_block());
    let held = value_of(&guarantees, "cost_provenance").expect("KISS-CONTRACT-6.8-0007: Guarantees carries it");
    assert_eq!(
        check_record_consistency(&document_with_provenance_cost(held)),
        Ok(()),
        "KISS-CONTRACT-6.8-0007: equal cost_provenance values are consistent"
    );
    let other = if held == "measured" { "declared" } else { "measured" };
    assert_eq!(
        check_record_consistency(&document_with_provenance_cost(other)),
        Err(RecordDecline::CostProvenanceMismatch { guarantees: held.into(), provenance: other.into() }),
        "KISS-CONTRACT-6.8-0007: a differing Provenance cost_provenance is declined"
    );
}

/// The written Guarantees block with its `cost_provenance` line replaced by `line` (None: dropped).
fn guarantees_with_cost_provenance(line: Option<&str>) -> Result<Vec<(String, String)>, SectionDecline> {
    let mut lines = lines_of(&appendix_c_guarantees_block());
    let at = lines.iter().position(|l| l.starts_with("cost_provenance = ")).expect("field present");
    match line {
        Some(new) => lines[at] = new.to_string(),
        None => {
            lines.remove(at);
        }
    }
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    parse_guarantees_block(&block("[section:6:guarantees]", &refs))
}

// Backs[stated]: KISS-CONTRACT-6.8-0006
#[test]
fn test_contract_guarantees_cost_provenance() {
    for value in ["declared", "measured"] {
        assert!(
            guarantees_with_cost_provenance(Some(&format!("cost_provenance = {value}"))).is_ok(),
            "KISS-CONTRACT-6.8-0006: {value} is permitted"
        );
    }
    for value in ["estimated", "Declared", "measured ", ""] {
        assert_eq!(
            guarantees_with_cost_provenance(Some(&format!("cost_provenance = {value}"))),
            Err(SectionDecline::BadFieldValue { field: "cost_provenance", got: value.to_string() }),
            "KISS-CONTRACT-6.8-0006: no value but the two: {value:?}"
        );
    }
    assert_eq!(
        guarantees_with_cost_provenance(None),
        Err(SectionDecline::MissingField("cost_provenance".to_string())),
        "KISS-CONTRACT-6.8-0006: it is not omitted"
    );
    let mut restated = appendix_c_guarantees_block();
    restated.extend_from_slice(b"cost = O(n)\n");
    assert_eq!(
        parse_guarantees_block(&restated),
        Err(SectionDecline::UnknownField("cost".to_string())),
        "KISS-CONTRACT-6.8-0006: the cost itself is not restated in Guarantees"
    );
}

/// The written Guarantees block with the lines for `key` replaced by `line` (None: dropped).
fn guarantees_with_line(key: &str, line: Option<&str>) -> Result<Vec<(String, String)>, SectionDecline> {
    let mut lines = lines_of(&appendix_c_guarantees_block());
    let prefix = format!("{key} = ");
    let at = lines.iter().position(|l| l.starts_with(&prefix)).expect("field present");
    match line {
        Some(new) => lines[at] = new.to_string(),
        None => {
            lines.remove(at);
        }
    }
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    parse_guarantees_block(&block("[section:6:guarantees]", &refs))
}

// Backs[stated]: KISS-CONTRACT-6.8-0004
#[test]
fn test_contract_math_fidelity_imported() {
    for value in ["bit-stable", "reduced-mantissa-permitted:10"] {
        let line = format!("math_fidelity = {value}");
        assert!(
            guarantees_with_line("math_fidelity", Some(&line)).is_ok(),
            "KISS-CONTRACT-6.8-0004: {value} reads"
        );
    }
    // A re-forked spelling, or a dtype token in the field's place.
    for value in ["bit_stable", "Bit-Stable", "reduced-mantissa:10", "f32", "bf16", "tf32"] {
        let line = format!("math_fidelity = {value}");
        assert_eq!(
            guarantees_with_line("math_fidelity", Some(&line)),
            Err(SectionDecline::BadFieldValue { field: "math_fidelity", got: value.to_string() }),
            "KISS-CONTRACT-6.8-0004: {value} is declined"
        );
    }
    // Never inferred from a dtype: with `accumulation_type` still present, an absent field declines.
    assert_eq!(
        guarantees_with_line("math_fidelity", None),
        Err(SectionDecline::MissingField("math_fidelity".to_string())),
        "KISS-CONTRACT-6.8-0004: an absent math_fidelity is not inferred"
    );
    // Orthogonal to the determinism class: every class reads with either value.
    for class in ["exact-byte", "ULP/tolerance", "order-invariant/nondeterministic"] {
        let line = format!("determinism_class = {class}");
        assert!(
            guarantees_with_line("determinism_class", Some(&line)).is_ok(),
            "KISS-CONTRACT-6.8-0004: {class} does not constrain math_fidelity"
        );
    }
}
