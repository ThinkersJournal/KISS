// SPDX-License-Identifier: MIT OR Apache-2.0
//! KISS-Grammar Appendix A.1 vector G5, the DAG-shared-target extract vector: a param leaf reachable from
//! the root by two sequences of canonical operand indices, extracted by the lexicographically-least one
//! (§6.4-0007), the records emitted in ascending `param_slot` order (§6.8-0011).
//!
//! The expected paths below are written by hand from §6.4-0010 (kind order `Bind` 0x00 < `Op` 0x01 <
//! `Source` 0x02, then the `Bind` index byte), and the path set is enumerated by a SECOND method that
//! never calls `param_leaf_path` or the encoder's operand sorter: a walk over the DECODED node table,
//! whose operand lists are the canonical order as emitted.

use kiss_conformance::grammar::*;

/// Every root-to-leaf sequence of operand positions reaching a `Param(slot)` node, walked over the table.
fn all_paths_to_param(nodes: &[ParsedNode], at: usize, slot: u32, prefix: &mut Vec<u16>, out: &mut Vec<Vec<u16>>) {
    match &nodes[at] {
        ParsedNode::Source(SourceLeaf::Param(i)) if *i == slot => out.push(prefix.clone()),
        ParsedNode::Op { operands, .. } => {
            for (k, &child) in operands.iter().enumerate() {
                prefix.push(k as u16);
                all_paths_to_param(nodes, child as usize, slot, prefix, out);
                prefix.pop();
            }
        }
        _ => {}
    }
}

// Backs[enforced]: KISS-GRAMMAR-6.4-0007 — a param leaf shared by two parents is ONE node-table entry with
// two root paths, and the extract record carries the lexicographically-least; the non-least path is a
// different byte string, so a writer that emits it fails the golden.
// Backs[enforced]: KISS-GRAMMAR-6.8-0011 — records are written ascending by `param_slot` even when authored
// descending.
#[test]
fn test_grammar_g5_shared_param_least_path_and_slot_order() {
    let region = g5_region();
    let bytes = encode(&region).expect("G5 encodes");
    let parsed = decode(&bytes).expect("G5 decodes");

    // Hand-counted table: Bind0, Bind1, p0 (one entry for both uses), p1, mul, mul, inner add, root add.
    assert_eq!(parsed.nodes.len(), 8, "the shared leaf is deduplicated to one table entry");
    let p0_entries = parsed.nodes.iter().filter(|n| matches!(n, ParsedNode::Source(SourceLeaf::Param(0)))).count();
    assert_eq!(p0_entries, 1);

    // Second method: enumerate both paths over the decoded table (the root is the LAST node).
    let root = parsed.nodes.len() - 1;
    let mut found = Vec::new();
    all_paths_to_param(&parsed.nodes, root, 0, &mut Vec::new(), &mut found);
    found.sort();
    assert_eq!(found, vec![vec![0u16, 0, 1], vec![0, 1, 1]], "p0 is reachable by exactly two paths");
    let least = found.first().cloned().unwrap();
    assert_eq!(least, vec![0u16, 0, 1], "hand-derived from §6.4-0010");
    assert_ne!(found[0], found[1], "positive control: the two paths differ, so 'least' means something");

    // The library derivation agrees with the independent enumeration and the hand literal.
    assert_eq!(param_leaf_path(&region, 0), Some(least.clone()));
    assert_eq!(param_leaf_path(&region, 1), Some(vec![1]));

    // The wire carries the least path for slot 0 and records ascend by slot (authored 1 then 0).
    assert_eq!(region.extracts.iter().map(|e| e.param_slot).collect::<Vec<_>>(), vec![1, 0], "authored descending");
    assert_eq!(
        parsed.extracts,
        vec![Extract { path: vec![0, 0, 1], param_slot: 0 }, Extract { path: vec![1], param_slot: 1 }]
    );

    // A writer that emits the NON-least path for slot 0 produces different bytes than the golden.
    let mut other = g5_region();
    other.extracts = vec![Extract { path: vec![0, 1, 1], param_slot: 0 }, Extract { path: vec![1], param_slot: 1 }];
    let other_bytes = encode(&other).expect("the non-least path still resolves to the same leaf");
    assert_ne!(other_bytes, bytes, "the non-least path is a different byte string");
}
