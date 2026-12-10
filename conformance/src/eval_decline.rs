// SPDX-License-Identifier: MIT OR Apache-2.0
//! The closed op-evaluation decline-code set (KISS-OPS §6.22) and what a negative vector may pin
//! (KISS-CONFORM-6.7-0007).

/// One decline code of KISS-OPS-6.22-0001.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvalDecline {
    UnknownOp,
    OperandMissing,
    DtypeIllegal,
    DtypeMismatch,
    ShapeMismatch,
    AxisOutOfRange,
    AxesEmpty,
    RankExceeded,
    AttrsMalformed,
    AttrInadmissible,
    IndexOutOfBounds,
    ValueUnrepresentable,
    NotImplemented,
}

impl EvalDecline {
    /// The full closed set.
    pub const ALL: &'static [EvalDecline] = &[
        EvalDecline::UnknownOp,
        EvalDecline::OperandMissing,
        EvalDecline::DtypeIllegal,
        EvalDecline::DtypeMismatch,
        EvalDecline::ShapeMismatch,
        EvalDecline::AxisOutOfRange,
        EvalDecline::AxesEmpty,
        EvalDecline::RankExceeded,
        EvalDecline::AttrsMalformed,
        EvalDecline::AttrInadmissible,
        EvalDecline::IndexOutOfBounds,
        EvalDecline::ValueUnrepresentable,
        EvalDecline::NotImplemented,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            EvalDecline::UnknownOp => "unknown-op",
            EvalDecline::OperandMissing => "operand-missing",
            EvalDecline::DtypeIllegal => "dtype-illegal",
            EvalDecline::DtypeMismatch => "dtype-mismatch",
            EvalDecline::ShapeMismatch => "shape-mismatch",
            EvalDecline::AxisOutOfRange => "axis-out-of-range",
            EvalDecline::AxesEmpty => "axes-empty",
            EvalDecline::RankExceeded => "rank-exceeded",
            EvalDecline::AttrsMalformed => "attrs-malformed",
            EvalDecline::AttrInadmissible => "attr-inadmissible",
            EvalDecline::IndexOutOfBounds => "index-out-of-bounds",
            EvalDecline::ValueUnrepresentable => "value-unrepresentable",
            EvalDecline::NotImplemented => "not-implemented",
        }
    }

    /// Parse a token; a token outside the closed set is `None`.
    pub fn parse(token: &str) -> Option<EvalDecline> {
        EvalDecline::ALL.iter().copied().find(|c| c.as_str() == token)
    }
}

/// The code for an operand reference that failed (KISS-OPS-6.22-0002): `ordinal` is the one written in
/// the op's bytes, `arity` the number of operands the op takes, `supplied` the number given.
pub fn operand_reference_decline(ordinal: usize, arity: usize, supplied: usize) -> Option<EvalDecline> {
    if ordinal >= arity {
        Some(EvalDecline::AxisOutOfRange)
    } else if supplied != arity {
        Some(EvalDecline::OperandMissing)
    } else {
        None
    }
}

/// The code for a request an implementation will not carry out (KISS-OPS-6.22-0003): `forbidden` is the
/// code for the rule of the standard the request breaks, if it breaks one.
pub fn refusal_code(forbidden: Option<EvalDecline>) -> EvalDecline {
    forbidden.unwrap_or(EvalDecline::NotImplemented)
}

/// Whether a negative vector may pin `pin`, given the conditions its input meets (KISS-CONFORM-6.7-0007).
pub fn vector_pin_is_admissible(pin: &str, conditions_met: &[EvalDecline]) -> bool {
    match EvalDecline::parse(pin) {
        Some(EvalDecline::NotImplemented) | None => false,
        Some(code) => conditions_met == [code],
    }
}
