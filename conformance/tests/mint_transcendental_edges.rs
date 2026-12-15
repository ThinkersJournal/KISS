// SPDX-License-Identifier: MIT OR Apache-2.0
//! `corpus/ops-transcendental-edges.json` (KISS-CONFORM-6.5-0008, KISS#465). The `cos` interior
//! expecteds are pinned here from a separate 90-digit decimal Taylor series, not from `hp`.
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

fn load() -> corpus::Corpus {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/corpus/ops-transcendental-edges.json");
    corpus::load(&std::fs::read_to_string(path).expect("run `cargo run --bin kiss_mint -- --write`"))
        .expect("bundle parses through load_cell")
}

// harness-internal: checks frozen oracle cells against an independent decimal series
#[test]
fn cos_interior_cells_match_the_decimal_series() {
    let cells = load().vectors;
    for (x32, y32, x64, y64) in COS_REFERENCE {
        for (dtype, x, y) in [("f32", x32, y32), ("f64", x64, y64)] {
            let c = cells
                .iter()
                .find(|c| c.op == "cos" && c.dtype == dtype && bits(&c.inputs[0]) == x)
                .unwrap_or_else(|| panic!("no cos {dtype} cell for {x:X}"));
            assert_eq!(bits(&c.expected), y, "cos {dtype} {x:X}");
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
