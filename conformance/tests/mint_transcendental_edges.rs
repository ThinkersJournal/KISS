// SPDX-License-Identifier: MIT OR Apache-2.0
//! `corpus/ops-transcendental-edges.json` (KISS-CONFORM-6.5-0008, KISS#465). The `cos` and `atan`
//! interior expecteds are pinned here from separate high-precision decimal series, not from `hp`.
use kiss_conformance::corpus;

fn bits(b: &[u8]) -> u64 {
    b.iter().fold(0, |a, &x| (a << 8) | u64::from(x))
}

/// (f32 input, f32 cos, f64 input, f64 cos).
const COS_REFERENCE: [(u64, u64, u64, u64); 9] = [
    (0x3F000000, 0x3F60A940, 0x3FE0000000000000, 0x3FEC1528065B7D50),
    (0x3F800000, 0x3F0A5140, 0x3FF0000000000000, 0x3FE14A280FB5068C),
    (0xBF800000, 0x3F0A5140, 0xBFF0000000000000, 0x3FE14A280FB5068C),
    (0x40000000, 0xBED51133, 0x4000000000000000, 0xBFDAA22657537205),
    (0x40400000, 0xBF7D7026, 0x4008000000000000, 0xBFEFAE04BE85E5D2),
    (0x41200000, 0xBF56CD64, 0x4024000000000000, 0xBFEAD9AC890C6B1F),
    (0x42C80000, 0x3F5CC0EE, 0x4059000000000000, 0x3FEB981DBF665FDF),
    (0x3FC90FDB, 0xB33BBD2E, 0x3FF921FB54442D18, 0x3C91A62633145C07),
    (0x40490FDB, 0xBF800000, 0x400921FB54442D18, 0xBFF0000000000000),
];

/// (f32 input, f32 atan, f64 input, f64 atan), from a half-angle + Taylor series in 100-digit decimal.
const ATAN_REFERENCE: [(u64, u64, u64, u64); 8] = [
    (0x3F000000, 0x3EED6338, 0x3FE0000000000000, 0x3FDDAC670561BB4F),
    (0x3F800000, 0x3F490FDB, 0x3FF0000000000000, 0x3FE921FB54442D18),
    (0xBF800000, 0xBF490FDB, 0xBFF0000000000000, 0xBFE921FB54442D18),
    (0x40000000, 0x3F8DB70D, 0x4000000000000000, 0x3FF1B6E192EBBE44),
    (0x40400000, 0x3F9FE0BB, 0x4008000000000000, 0x3FF3FC176B7A8560),
    (0x41200000, 0x3FBC4DE9, 0x4024000000000000, 0x3FF789BD2C160054),
    (0xBE800000, 0xBE7ADBB0, 0xBFD0000000000000, 0xBFCF5B75F92C80DD),
    (0x447A0000, 0x3FC8EF16, 0x408F400000000000, 0x3FF91DE2C0E658BD),
];

fn load() -> corpus::Corpus {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/corpus/ops-transcendental-edges.json");
    corpus::load(&std::fs::read_to_string(path).expect("run `cargo run --bin kiss_mint -- --write`"))
        .expect("bundle parses through load_cell")
}

// harness-internal: checks frozen oracle cells against an independent decimal series
#[test]
fn cos_and_atan_interior_cells_match_the_decimal_series() {
    let cells = load().vectors;
    let cos = COS_REFERENCE.iter().map(|r| ("cos", *r));
    for (op, (x32, y32, x64, y64)) in cos.chain(ATAN_REFERENCE.iter().map(|r| ("atan", *r))) {
        for (dtype, x, y) in [("f32", x32, y32), ("f64", x64, y64)] {
            let c = cells
                .iter()
                .find(|c| c.op == op && c.dtype == dtype && bits(&c.inputs[0]) == x)
                .unwrap_or_else(|| panic!("no {op} {dtype} cell for {x:X}"));
            assert_eq!(bits(&c.expected), y, "{op} {dtype} {x:X}");
        }
    }
}

// harness-internal: every atom without an earlier bundle has both zeros or poles, an infinity and a NaN
#[test]
fn each_edge_atom_has_its_zero_infinity_and_nan_rows() {
    let cells = load().vectors;
    for op in ["exp", "log", "sin", "cos", "atan", "erf", "lgamma"] {
        let has = |f: &dyn Fn(f64) -> bool| {
            cells.iter().any(|c| c.op == op && c.dtype == "f64" && f(f64::from_bits(bits(&c.inputs[0]))))
        };
        assert!(has(&|x| x == 0.0 && x.is_sign_positive()), "{op}: +0");
        assert!(has(&|x| x == 0.0 && x.is_sign_negative()), "{op}: -0");
        // `sin(+inf)` is a NaN row, held in `ops-transcendental-nan.json`.
        assert!(op == "sin" || has(&|x| x == f64::INFINITY), "{op}: +inf");
    }
    for op in ["cos", "atan", "erf", "lgamma", "sqrt"] {
        assert!(cells.iter().any(|c| c.op == op && c.dtype == "f32" && bits(&c.inputs[0]) == 0x7F80_0001), "{op}: sNaN");
    }
}
