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

/// (f32 input, f32 erf, f64 input, f64 erf): the correctly rounded value of a 140-digit decimal series
/// (Kummer's `erf(x) = 2/sqrt(pi) e^(-x^2) sum 2^n x^(2n+1)/(2n+1)!!`, pi by Machin), NOT from `hp`.
/// One author, two methods; libm (`math.erf`) is a second opinion only: it is not correctly rounded and
/// differs by 1 ULP from this table at f64 `erf(0.0625)` and `erf(5.9)`.
const ERF_REFERENCE: [(u64, u64, u64, u64); 8] = [
    (0x3D800000, 0x3D903EA4, 0x3FB0000000000000, 0x3FB207D480E90658),
    (0x3F000000, 0x3F053F7B, 0x3FE0000000000000, 0x3FE0A7EF5C18EDD2),
    (0x3F800000, 0x3F57BB3D, 0x3FF0000000000000, 0x3FEAF767A741088B),
    (0xBF800000, 0xBF57BB3D, 0xBFF0000000000000, 0xBFEAF767A741088B),
    (0x40000000, 0x3F7ECD71, 0x4000000000000000, 0x3FEFD9AE142795E3),
    (0x40400000, 0x3F7FFE8D, 0x4008000000000000, 0x3FEFFFD1AC4135F9),
    (0x40A00000, 0x3F800000, 0x4014000000000000, 0x3FEFFFFFFFFFC9E8),
    (0x40BCCCCD, 0x3F800000, 0x401799999999999A, 0x3FEFFFFFFFFFFFFF),
];

/// (f32 input, f32 lgamma, f64 input, f64 lgamma): the correctly rounded value of Spouge's formula in 420-digit
/// decimal (`a = 170`, pi by Machin), NOT from `hp`'s Stirling series. One author, two methods; libm
/// (`math.lgamma`) is a second opinion only and differs from this table by 1 to 15 ULP at nine of the twelve
/// f64 points on the box that minted it (15 at 1.5, where the result is close to its zero at 1).
const LGAMMA_REFERENCE: [(u64, u64, u64, u64); 12] = [
    (0x3A83126F, 0x40DD079C, 0x3F50624DD2F1A9FC, 0x401BA0F3807161AC),
    (0x3E800000, 0x3FA4DDEC, 0x3FD0000000000000, 0x3FF49BBD81C16EFB),
    (0x3F000000, 0x3F128682, 0x3FE0000000000000, 0x3FE250D048E7A1BD),
    (0x3FC00000, 0xBDF75CAE, 0x3FF8000000000000, 0xBFBEEB95B094C191),
    (0x40200000, 0x3E91C1F4, 0x4004000000000000, 0x3FD2383E809A67E8),
    (0x40400000, 0x3F317218, 0x4008000000000000, 0x3FE62E42FEFA39EF),
    (0x40900000, 0x401D0A05, 0x4012000000000000, 0x4003A140A3A623CB),
    (0x41200000, 0x414CD449, 0x4024000000000000, 0x40299A8921A7F7CF),
    (0x423E0000, 0x4306DFFF, 0x4047C00000000000, 0x4060DBFFE99602B9),
    (0x42400000, 0x4308CD7F, 0x4048000000000000, 0x406119AFE762626B),
    (0x42C80000, 0x43B3912E, 0x4059000000000000, 0x40767225B4879462),
    (0x447A0000, 0x45B889C3, 0x408F400000000000, 0x40B711386DA7CAB6),
];

/// As [`LGAMMA_REFERENCE`] for `x < 0`: the correctly rounded value of the REFLECTION formula
/// `ln pi - ln |sin(pi x)| - lnGamma(1 - x)` (mpmath, 1500 bits), NOT `hp`'s recurrence shift.
const LGAMMA_NEG_REFERENCE: [(u64, u64, u64, u64); 9] = [
    (0xBA83126F, 0x40DD1111, 0xBF50624DD2F1A9FC, 0x401BA2222112607E),
    (0xBF000000, 0x3FA1FC4D, 0xBFE0000000000000, 0x3FF43F89A3F0EDD6),
    (0xBF802000, 0x40DDCB3F, 0xBFF0040000000000, 0x401BB967D7C50EA2),
    (0xBFC00000, 0x3F5C2C0B, 0xBFF8000000000000, 0x3FEB858151820F86),
    (0xC0600000, 0xBFA78D88, 0xC00C000000000000, 0xBFF4F1B0FE64A5D8),
    (0xC1280000, 0xC1725B38, 0xC025000000000000, 0xC02E4B670D05976A),
    (0xC23E0000, 0xC309974B, 0xC047C00000000000, 0xC06132E9620D2723),
    (0xC2C88000, 0xC3B5B351, 0xC059100000000000, 0xC076B66A2E797B34),
    (0xC47A2000, 0xC5B8D380, 0xC08F440000000000, 0xC0B71A700D2E2E4D),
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

// harness-internal: checks frozen oracle cells against an independent decimal series
#[test]
fn erf_interior_cells_match_the_decimal_series() {
    let cells = load().vectors;
    for (x32, y32, x64, y64) in ERF_REFERENCE {
        for (dtype, x, y) in [("f32", x32, y32), ("f64", x64, y64)] {
            let c = cells
                .iter()
                .find(|c| c.op == "erf" && c.dtype == dtype && bits(&c.inputs[0]) == x && c.tags.iter().any(|t| t == "interior"))
                .unwrap_or_else(|| panic!("no interior erf {dtype} cell for {x:X}"));
            assert_eq!(bits(&c.expected), y, "erf {dtype} {x:X}");
        }
    }
}

// harness-internal: checks frozen oracle cells against an independent decimal method
#[test]
fn lgamma_interior_cells_match_the_spouge_reference() {
    let cells = load().vectors;
    for (x32, y32, x64, y64) in LGAMMA_REFERENCE.into_iter().chain(LGAMMA_NEG_REFERENCE) {
        for (dtype, x, y) in [("f32", x32, y32), ("f64", x64, y64)] {
            let c = cells
                .iter()
                .find(|c| c.op == "lgamma" && c.dtype == dtype && bits(&c.inputs[0]) == x && c.tags.iter().any(|t| t == "interior"))
                .unwrap_or_else(|| panic!("no interior lgamma {dtype} cell for {x:X}"));
            assert_eq!(bits(&c.expected), y, "lgamma {dtype} {x:X}");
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
