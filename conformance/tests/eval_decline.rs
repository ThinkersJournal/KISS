// SPDX-License-Identifier: MIT OR Apache-2.0
//! The op-evaluation decline codes (KISS#420, KISS#431).

use kiss_conformance::eval_decline::*;
use kiss_conformance::opattrs::{decode_window_param_vector, window_param_vector};

/// The code column of the §6.22 table, read from the spec itself.
fn spec_codes() -> Vec<String> {
    let spec = include_str!("../../spec/ops.md");
    let start = spec.find("### 6.22 Op-evaluation decline codes").expect("§6.22 heading");
    let body = &spec[start..];
    let body = &body[..body.find("**KISS-OPS-6.22-0002**").expect("§6.22-0002")];
    body.lines()
        .filter_map(|l| l.trim().strip_prefix("| `"))
        .filter_map(|l| l.split('`').next())
        .map(str::to_owned)
        .collect()
}

#[test]
fn test_ops_eval_decline_code_closed_set() {
    let ours: Vec<&str> = EvalDecline::ALL.iter().map(|c| c.as_str()).collect();
    assert_eq!(spec_codes(), ours, "KISS-OPS-6.22-0001: the crate's set is the spec's table");
    for c in EvalDecline::ALL {
        assert_eq!(EvalDecline::parse(c.as_str()), Some(*c), "KISS-OPS-6.22-0001: round trip");
    }
    for outside in ["", "unsupported", "Rank-Exceeded", "out-of-range-index"] {
        assert_eq!(EvalDecline::parse(outside), None, "KISS-OPS-6.22-0001: {outside:?} is outside the set");
    }
    // KISS#431: both sides name the same code for a window vector longer than MAX_RANK
    let encoder = window_param_vector(&[1; 9]).unwrap_err().window_vector_code();
    assert_eq!(encoder, Some(EvalDecline::RankExceeded), "KISS-OPS-6.19-0037: the encoder");
    let reader = decode_window_param_vector(&[9]).unwrap_err().window_vector_code();
    assert_eq!(reader, Some(EvalDecline::RankExceeded), "KISS-OPS-6.19-0037: the reader");
}

#[test]
fn test_ops_eval_decline_ordinal_vs_count() {
    // operand 3 of a two-operand op: the bytes are wrong, however many operands were supplied
    for supplied in [1, 2, 4] {
        assert_eq!(
            operand_reference_decline(3, 2, supplied),
            Some(EvalDecline::AxisOutOfRange),
            "KISS-OPS-6.22-0002: an ordinal past its bound"
        );
    }
    assert_eq!(
        operand_reference_decline(1, 2, 1),
        Some(EvalDecline::OperandMissing),
        "KISS-OPS-6.22-0002: a supplied count short of the arity"
    );
    assert_eq!(operand_reference_decline(1, 2, 2), None, "KISS-OPS-6.22-0002: the legal control");
}

#[test]
fn test_ops_eval_decline_not_implemented_is_legal_only() {
    assert_eq!(refusal_code(None), EvalDecline::NotImplemented, "KISS-OPS-6.22-0003: legal but not carried out");
    for c in EvalDecline::ALL.iter().filter(|c| **c != EvalDecline::NotImplemented) {
        assert_eq!(refusal_code(Some(*c)), *c, "KISS-OPS-6.22-0003: a forbidden request keeps its own code");
    }
}

#[test]
fn test_conform_eval_decline_vector_pin() {
    use EvalDecline::{AxesEmpty, NotImplemented, RankExceeded};
    assert!(vector_pin_is_admissible("rank-exceeded", &[RankExceeded]), "KISS-CONFORM-6.7-0007: one condition, pinned");
    assert!(!vector_pin_is_admissible("not-implemented", &[NotImplemented]), "KISS-CONFORM-6.7-0007: never pinned");
    assert!(!vector_pin_is_admissible("rank-exceeded", &[RankExceeded, AxesEmpty]), "KISS-CONFORM-6.7-0007: two conditions");
    assert!(!vector_pin_is_admissible("rank-exceeded", &[AxesEmpty]), "KISS-CONFORM-6.7-0007: the wrong condition");
    assert!(!vector_pin_is_admissible("unsupported", &[]), "KISS-CONFORM-6.7-0007: outside the set");
}
