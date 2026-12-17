// SPDX-License-Identifier: MIT OR Apache-2.0
//! KISS#167 (board 673 "B plus C"): wire IDENTITIES are injective, read over the PUBLISHED files.
//!
//! The shape of `test_published_declines_are_injective_by_token` (KISS-CONFORM-6.3-0006): the
//! property is a property of the file a consumer binds to, so every test here reads the committed
//! corpus/registry and asserts a vacuity guard beside the distinctness. Classification maps (a
//! consumer's `DType -> ElementKind`) are deliberately NOT tested for injectivity: they need not be.

use kiss_conformance::grammar::encode_tag;
use kiss_conformance::json::{self, Json};
use std::collections::{BTreeMap, BTreeSet};

fn read_json(rel: &str) -> Json {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    let s = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("cannot read {}: {e}", p.display()));
    json::parse(&s).unwrap_or_else(|e| panic!("{} is not JSON: {e}", p.display()))
}

fn strings(v: &Json, out: &mut Vec<String>) {
    match v {
        Json::Str(s) => out.push(s.clone()),
        Json::Arr(a) => a.iter().for_each(|x| strings(x, out)),
        Json::Obj(o) => o.iter().for_each(|(_, x)| strings(x, out)),
        _ => {}
    }
}

fn field<'a>(v: &'a Json, k: &str) -> &'a Json {
    v.get(k).unwrap_or_else(|| panic!("missing `{k}`"))
}

/// KISS-GRAMMAR-6.8-0015: the published op manifest lists each op name once, and distinct names
/// give distinct tag serializations.
// Backs[enforced]: KISS-GRAMMAR-6.8-0015
#[test]
fn test_grammar_op_tag_injective_over_published_manifest() {
    let m = read_json("corpus/op_manifest.json");
    let ops: Vec<String> = field(&m, "all_ops").as_arr().expect("all_ops").iter().map(|x| x.as_str().unwrap().to_string()).collect();
    // vacuity guard: a manifest read as empty would pass "distinct" trivially, and the control
    // names must be present so the reader is looking at the op list and not at another array.
    assert!(ops.len() > 100, "op manifest read as {} names", ops.len());
    for control in ["add", "gelu", "gelu_tanh", "rem_floor", "rem_trunc"] {
        assert!(ops.iter().any(|o| o == control), "control op `{control}` missing from the manifest");
    }
    let names: BTreeSet<&String> = ops.iter().collect();
    assert_eq!(names.len(), ops.len(), "KISS-GRAMMAR-6.8-0015: an op name is listed twice");
    let tags: BTreeSet<Vec<u8>> = ops.iter().map(|o| encode_tag(o, &[], &[], 0)).collect();
    assert_eq!(tags.len(), ops.len(), "KISS-GRAMMAR-6.8-0015: two op names share one tag serialization");
}

/// KISS-CLASSIFY-6.8-0019: the registry lists each namespace once with no `:`, and the tokens in the
/// published structure_key vectors map to one (namespace, capability-set) pair each, with the same
/// capability-set under two namespaces giving two tokens.
// Backs[enforced]: KISS-CLASSIFY-6.8-0019
#[test]
fn test_classify_target_token_injective_across_namespaces() {
    let reg = read_json("registry/namespaces.json");
    let ns: Vec<String> =
        field(&reg, "namespaces").as_arr().expect("namespaces").iter().map(|e| field(e, "namespace").as_str().unwrap().to_string()).collect();
    assert!(ns.len() >= 2 && ns.iter().any(|n| n == "cuda"), "registry read as {ns:?}");
    assert_eq!(ns.iter().collect::<BTreeSet<_>>().len(), ns.len(), "KISS-CLASSIFY-6.8-0019: a namespace is listed twice");
    assert!(ns.iter().all(|n| !n.is_empty() && !n.contains(':')), "KISS-CLASSIFY-6.8-0019: namespace with `:` or empty: {ns:?}");

    let mut all = Vec::new();
    strings(&read_json("corpus/structure_key_vectors.json"), &mut all);
    // field 3 of an sk token is the target (`sk8|ew2|f32|cuda:sm89|...`)
    let targets: BTreeSet<String> = all
        .iter()
        .filter(|s| s.starts_with("sk") && s.matches('|').count() >= 4)
        .filter_map(|s| s.split('|').nth(3).map(str::to_string))
        .filter(|t| t.contains(':'))
        .collect();
    assert!(targets.len() >= 3 && targets.contains("cuda:sm89"), "targets read as {targets:?}");
    let mut by_pair: BTreeMap<(String, String), String> = BTreeMap::new();
    for t in &targets {
        assert_eq!(t.matches(':').count(), 1, "KISS-CLASSIFY-6.8-0019: `{t}` has more than one `:`");
        let (n, c) = t.split_once(':').unwrap();
        let prev = by_pair.insert((n.to_string(), c.to_string()), t.clone());
        assert!(prev.is_none(), "KISS-CLASSIFY-6.8-0019: pair ({n},{c}) read from two tokens");
        assert!(ns.iter().any(|x| x == n), "token `{t}` names unregistered namespace `{n}`");
    }
    // same capability-set, two namespaces: two tokens (positive control built from the registry itself)
    let mk = |n: &str| format!("{n}:sm89");
    assert_ne!(mk(&ns[0]), mk(&ns[1]));
}

/// KISS#167 board 673 C: the dtype table is enumerated (KISS-CLASSIFY-6.1-0001 lists exactly 38
/// tokens); this is a set-cardinality test over the published manifest, NOT a new clause, so a
/// repeated token would be caught rather than hidden inside an exact list.
// harness-internal: set-cardinality control over the published dtype manifest; board 673 decided no clause for the dtype table, so no clause is asserted
#[test]
fn test_dtype_manifest_tokens_are_a_set_of_38() {
    let m = read_json("corpus/dtype_manifest.json");
    let toks: Vec<&str> = field(&m, "dtypes").as_arr().expect("dtypes").iter().map(|d| field(d, "token").as_str().unwrap()).collect();
    assert_eq!(toks.len(), 38, "dtype manifest read as {} entries", toks.len());
    assert_eq!(toks.iter().collect::<BTreeSet<_>>().len(), 38, "two dtypes share one token");
    assert!(toks.contains(&"f16") && toks.contains(&"b1"), "control tokens missing");
}
