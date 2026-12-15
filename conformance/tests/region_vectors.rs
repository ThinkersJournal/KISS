// SPDX-License-Identifier: MIT OR Apache-2.0
//! KISS-CONFORM-6.5-0018: the region bundle, and the §6.8-0010 layer on a ULP-class output whose
//! NaN is MOVED (KISS#352).
use kiss_conformance::region_vectors::{load, Region, RegionCell};
use kiss_conformance::{compare_output, corpus, semantics};

fn bundle_text() -> String {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/corpus/region-select-exp-nan.json");
    std::fs::read_to_string(p).unwrap()
}

fn cells() -> Vec<RegionCell> {
    load(&bundle_text()).expect("the committed region bundle loads")
}

fn word(b: &[u8]) -> u32 {
    b.iter().fold(0, |acc, &x| (acc << 8) | u32::from(x))
}

/// Evaluate a region; `select` moves bits, `exp` computes.
fn eval(r: &Region, cell: &RegionCell) -> u32 {
    match r {
        Region::Input(i) => word(&cell.inputs[*i].bits),
        Region::Op { op, args } => match op.as_str() {
            "select" => eval(&args[if eval(&args[0], cell) != 0 { 1 } else { 2 }], cell),
            "exp" => semantics::exp(f32::from_bits(eval(&args[0], cell))).to_bits(),
            other => panic!("unknown region op {other}"),
        },
    }
}

/// Tc ids the candidate `f` fails on.
fn failures(f: impl Fn(&RegionCell) -> u32) -> Vec<u64> {
    let fails = |c: &RegionCell| {
        let actual = f(c).to_be_bytes();
        compare_output("", c.class, &c.dtype, &actual, &c.expected, c.ulp_bound, c.nan_provenance).is_err()
    };
    cells().iter().filter(|c| fails(c)).map(|c| c.tc_id).collect()
}

// Backs[enforced]: KISS-CONFORM-6.5-0018 — a region bundle loads under its own schema; the op-vector reader declines it, and the region reader declines an `op` vector, a missing or malformed `region`, an out-of-range input and an unrecognised schema or version
#[test]
fn test_conform_region_vector_bundle() {
    let good = bundle_text();
    assert_eq!(cells().len(), 7);
    assert!(corpus::load(&good).unwrap_err().contains("unrecognized `schema`"));
    let v1 = concat!(env!("CARGO_MANIFEST_DIR"), "/corpus/ops-arith.json");
    assert!(load(&std::fs::read_to_string(v1).unwrap()).is_err(), "a v1 bundle is not a region bundle");
    let edits = [
        ("\"schema_version\": 1", "\"schema_version\": 2"),
        ("region-vectors-v1", "region-vectors-v9"),
        ("\"tcId\": 1,", "\"tcId\": 1, \"op\": \"select\","),
        ("\"tcId\": 1, \"region\"", "\"tcId\": 1, \"regions\""),
        ("{\"input\":2}", "{\"input\":3}"),
        ("{\"input\":2}", "{\"slot\":2}"),
        ("\"nan_provenance\": \"moved\",", ""),
    ];
    for (from, to) in edits {
        let bad = good.replacen(from, to, 1);
        assert_ne!(bad, good, "the edit `{from}` must apply");
        assert!(load(&bad).is_err(), "`{from}` -> `{to}` must decline");
    }
}

// harness-internal: checks the committed rows against this file's own reference evaluator
#[test]
fn the_reference_region_passes_every_row() {
    assert_eq!(failures(|c| eval(&c.region, c)), Vec::<u64>::new());
}

// Backs[enforced]: KISS-CONFORM-6.8-0010 — on a ULP-class output, a moved NaN compares exact-byte (a rewritten payload, sign or quiet bit fails) while a computed NaN's payload and sign are not compared
#[test]
fn a_moved_nan_under_a_ulp_class_is_exact_byte() {
    let moved = |c: &RegionCell| c.tags.iter().any(|t| t == "moved-nan");
    // A candidate that canonicalises every NaN: only the three moved rows fail.
    let canonical = |c: &RegionCell| {
        let v = eval(&c.region, c);
        if f32::from_bits(v).is_nan() { 0x7FC0_0000 } else { v }
    };
    assert_eq!(failures(canonical), vec![3, 4, 5]);
    // A candidate that flips the sign and payload of computed NaNs only: every row passes.
    let other_payload = |c: &RegionCell| {
        let v = eval(&c.region, c);
        if f32::from_bits(v).is_nan() && !moved(c) { 0xFFC0_0777 } else { v }
    };
    assert_eq!(failures(other_payload), Vec::<u64>::new());
    // A candidate that quiets the moved signaling NaN: that row fails.
    let quieting = |c: &RegionCell| {
        let v = eval(&c.region, c);
        if f32::from_bits(v).is_nan() { v | 0x0040_0000 } else { v }
    };
    assert_eq!(failures(quieting), vec![4]);
}

// harness-internal: regression guard on compare_output's ULP arm over the finite rows of the bundle
#[test]
fn the_ulp_arm_still_gates_finite_rows() {
    let off_by = |n: u32| {
        move |c: &RegionCell| {
            let v = eval(&c.region, c);
            if f32::from_bits(v).is_nan() { v } else { v + n }
        }
    };
    assert_eq!(failures(off_by(2)), Vec::<u64>::new());
    assert_eq!(failures(off_by(3)), vec![6, 7]);
}
