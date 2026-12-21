// SPDX-License-Identifier: MIT OR Apache-2.0
//! The Semantics `lift_residue` field (board 684): KISS-CONTRACT-6.4-0012 and KISS-CONSUME-6.3-0009.
//! Each test drives the SHIPPED reader with an accepted and a declined arm.

use kiss_conformance::contract::{appendix_c_semantics_block, parse_semantics_block, SectionDecline};
use kiss_conformance::lift_residue::{
    parse_lift_residue, render_lift_residue, residue_regions, ResidueDecline, ResidueEntry,
};

const CAT: &str = "unrecognized-but-expressible";

fn sem_with(kind: &str, residue: Option<&str>) -> Vec<u8> {
    let text = String::from_utf8(appendix_c_semantics_block()).unwrap();
    let mut out = String::new();
    for line in text.lines() {
        if line.starts_with("semantics_kind = ") {
            out.push_str(&format!("semantics_kind = {kind}\n"));
        } else {
            out.push_str(line);
            out.push('\n');
        }
        if line.starts_with("op_dag = ") {
            if let Some(r) = residue {
                out.push_str(&format!("lift_residue = {r}\n"));
            }
        }
    }
    out.into_bytes()
}

// Backs[enforced]: KISS-CONTRACT-6.4-0012 — a declared-op-tag Semantics carries `lift_residue` after `op_dag`; any other kind must not; the value is an array of Residue{ascending region; category; version} entries ordered by first node with no node twice
#[test]
fn test_contract_lift_residue_field() {
    // Control: the accepted forms read, including the empty array and two entries.
    let ok = format!("[Residue{{[2, 3, 7]; {CAT}; ops-0.9.0}}, Residue{{[9]; inexpressible-residue; ops-0.9.0}}]");
    for v in ["[]", ok.as_str()] {
        let fields = parse_semantics_block(&sem_with("declared-op-tag", Some(v))).unwrap();
        let names: Vec<&str> = fields.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(&names[..3], ["semantics_kind", "op_dag", "lift_residue"], "{v}");
    }
    // The reader and the renderer agree on the canonical text.
    let parsed = parse_lift_residue(&ok).unwrap();
    assert_eq!(parsed[0], ResidueEntry { region: vec![2, 3, 7], category: CAT.into(), ops_version: "ops-0.9.0".into() });
    assert_eq!(render_lift_residue(&parsed), ok);
    // Presence rule, both directions.
    assert_eq!(
        parse_semantics_block(&sem_with("declared-op-tag", None)),
        Err(SectionDecline::MissingField("lift_residue".into()))
    );
    assert!(matches!(
        parse_semantics_block(&sem_with("machine-checkable-IR", Some("[]"))),
        Err(SectionDecline::BadFieldValue { field: "lift_residue", .. })
    ));
    // Declines, each by its own category.
    let d = |v: &str| parse_lift_residue(v).unwrap_err();
    assert_eq!(d("Residue{[1]; x; v}"), ResidueDecline::NotAnArray);
    assert!(matches!(d(&format!("[Residue{{[]; {CAT}; v}}]")), ResidueDecline::BadRegion(_)));
    assert!(matches!(d(&format!("[Residue{{[3, 3]; {CAT}; v}}]")), ResidueDecline::RegionNotAscending(_)));
    assert!(matches!(d(&format!("[Residue{{[4, 2]; {CAT}; v}}]")), ResidueDecline::RegionNotAscending(_)));
    assert!(matches!(d(&format!("[Residue{{[01]; {CAT}; v}}]")), ResidueDecline::BadNodeNumber(_)));
    assert!(matches!(d(&format!("[Residue{{[4294967296]; {CAT}; v}}]")), ResidueDecline::BadNodeNumber(_)));
    assert!(matches!(d("[Residue{[1]; not-a-kernel; v}]"), ResidueDecline::BadCategory(_)));
    assert!(matches!(d(&format!("[Residue{{[1]; {CAT}; }}]")), ResidueDecline::BadVersion(_)));
    assert!(matches!(d(&format!("[Residue{{[1]; {CAT}; a b}}]")), ResidueDecline::BadVersion(_)));
    assert!(matches!(d(&format!("[Residue{{[1]; {CAT}}}]")), ResidueDecline::Malformed(_)));
    assert!(matches!(d(&format!("[Residue{{[1]; {CAT}; v}}, ]")), ResidueDecline::Malformed(_)));
    assert_eq!(
        d(&format!("[Residue{{[5]; {CAT}; v}}, Residue{{[2]; {CAT}; v}}]")),
        ResidueDecline::EntriesNotAscending
    );
    assert_eq!(
        d(&format!("[Residue{{[1, 5]; {CAT}; v}}, Residue{{[5, 6]; {CAT}; v}}]")),
        ResidueDecline::RegionsOverlap(5)
    );
}

// Backs[enforced]: KISS-CONSUME-6.3-0009 — a residue region is the ascending list of node numbers in the input vector's own node table, one region per maximal connected component of un-lifted nodes; the same graph in another node order gives other, equally correct numbers
#[test]
fn test_consume_residue_region_node_numbers() {
    // Graph: nodes 0..5; 1-2 and 2-3 connect un-lifted nodes; node 4 is lifted and sits between 3 and 5;
    // node 0 is un-lifted and alone.
    let lifted = [false, false, false, false, true, false];
    let edges = [(1u32, 2u32), (3, 2), (3, 4), (4, 5)];
    assert_eq!(residue_regions(&lifted, &edges), vec![vec![0], vec![1, 2, 3], vec![5]]);
    // A lifted node never joins two components (4 separates {1,2,3} from {5}); without it they would join.
    let all_unlifted = [false; 6];
    assert_eq!(residue_regions(&all_unlifted, &edges), vec![vec![0], vec![1, 2, 3, 4, 5]]);
    // The same graph with its nodes numbered in reverse order: other numbers, same shape.
    let rev = |n: u32| 5 - n;
    let lifted_rev: Vec<bool> = (0..6u32).map(|i| lifted[rev(i) as usize]).collect();
    let edges_rev: Vec<(u32, u32)> = edges.iter().map(|&(a, b)| (rev(a), rev(b))).collect();
    let regions = residue_regions(&lifted_rev, &edges_rev);
    assert_eq!(regions, vec![vec![0], vec![2, 3, 4], vec![5]]);
    assert_ne!(regions, residue_regions(&lifted, &edges), "the numbers follow the vector's own node table");
    // An edge naming a node outside the table is ignored, never a panic.
    assert_eq!(residue_regions(&[false, false], &[(0, 9)]), vec![vec![0], vec![1]]);
}
