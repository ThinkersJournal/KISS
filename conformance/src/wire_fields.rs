// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reference readers for the two optional fields CireSnave approved on 2026-12-17 (board 677, items
//! 890 "b" and 891 "b"): the Guarantees `accumulation_k` (KISS-CONTRACT-6.8-0015) and the Interface
//! `output_extents` (KISS-CONTRACT-6.4-0011, 6.5-0021).
//!
//! Both are **optional** and pinned **last** in their sections (after `entry_exit_visibility` and
//! `output_layouts`). Each reader returns a typed decline, never a panic.

use crate::contract::Real;
use crate::dispatch_expr::{eval, EvalMode, LaunchScalars};
use crate::structure_key::DTYPES;

// ---------------------------------------------------------------------------
// Guarantees `accumulation_k` (§6.8-0015)
// ---------------------------------------------------------------------------

/// One element of `accumulation_k`: the per-cell constant `k(S, A)` for compute dtype `S` and
/// accumulation type `A`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccumulationK {
    pub compute: &'static str,
    pub accumulator: &'static str,
    pub k: Real,
}

/// A typed decline of the `accumulation_k` value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KDecline {
    /// Not `[...]`, or an empty array (a present field names at least one cell).
    NotAnArray,
    /// An element that is not `<S>/<A>{k=<real>}`.
    Malformed(String),
    /// `S` or `A` is not a KISS-Classify dtype token.
    UnknownDtype(String),
    /// `k` is not a §6.11-0010 real (`f32:<8 hex>` / `f64:<16 hex>`, lowercase).
    BadReal(String),
    /// `k` is zero, negative, infinite or NaN: it MUST be finite and positive.
    NotFiniteAndPositive(String),
    /// Two elements share one `<S>/<A>` key.
    Duplicate(String),
    /// Elements are not ascending by the bytes of `<S>/<A>`.
    NotAscending(String),
}

fn dtype_token(s: &str) -> Option<&'static str> {
    DTYPES.iter().copied().find(|d| *d == s)
}

/// Parse the Guarantees `accumulation_k` value (§6.8-0015): `[<S>/<A>{k=<real>}, ...]`, elements
/// strictly ascending by the bytes of `<S>/<A>`, no duplicate key.
pub fn parse_accumulation_k(value: &str) -> Result<Vec<AccumulationK>, KDecline> {
    let inner = value.strip_prefix('[').and_then(|v| v.strip_suffix(']')).ok_or(KDecline::NotAnArray)?;
    if inner.is_empty() {
        return Err(KDecline::NotAnArray);
    }
    let mut out: Vec<AccumulationK> = Vec::new();
    for el in inner.split(", ") {
        let bad = || KDecline::Malformed(el.to_string());
        let body = el.strip_suffix('}').ok_or_else(bad)?;
        let (key, k) = body.split_once("{k=").ok_or_else(bad)?;
        let (s, a) = key.split_once('/').ok_or_else(bad)?;
        let compute = dtype_token(s).ok_or_else(|| KDecline::UnknownDtype(s.to_string()))?;
        let accumulator = dtype_token(a).ok_or_else(|| KDecline::UnknownDtype(a.to_string()))?;
        let real = Real::parse(k).ok_or_else(|| KDecline::BadReal(k.to_string()))?;
        let positive_finite = match real {
            Real::F32(b) => f32::from_bits(b).is_finite() && f32::from_bits(b) > 0.0,
            Real::F64(b) => f64::from_bits(b).is_finite() && f64::from_bits(b) > 0.0,
        };
        if !positive_finite {
            return Err(KDecline::NotFiniteAndPositive(k.to_string()));
        }
        if let Some(prev) = out.last() {
            let (p, c) = (format!("{}/{}", prev.compute, prev.accumulator), key.to_string());
            if p == c {
                return Err(KDecline::Duplicate(c));
            }
            if p.as_bytes() > c.as_bytes() {
                return Err(KDecline::NotAscending(c));
            }
        }
        out.push(AccumulationK { compute, accumulator, k: real });
    }
    Ok(out)
}

/// §6.8-0015: whether the cell class of an `accept_predicate` (a Classify `structure_key`) is
/// accumulator-keyed through the key itself: a reduction (`rdc`) or a contraction (`ctr`). The
/// floating-point `atomic-add` cell of KISS-OPS §6.11-0024 is keyed by its op, which the key does
/// not carry, so this reader cannot see it; a reader that holds the Semantics op-DAG adds it.
#[must_use]
pub fn accumulator_keyed_by_key(accept_predicate: &str) -> bool {
    matches!(accept_predicate.split('|').nth(1), Some("rdc" | "ctr"))
}

// ---------------------------------------------------------------------------
// Guarantees `numerics_assumptions` (§6.8-0016)
// ---------------------------------------------------------------------------

/// The closed token set of `numerics_assumptions`, in the one canonical (ascending) order.
pub const NUMERICS_ASSUMPTION_TOKENS: [&str; 2] = ["finite-inputs", "flush-subnormals"];

/// A typed decline of the `numerics_assumptions` value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NumericsDecline {
    /// Not `[...]`, or an empty array (absence is the only way to state "none").
    NotAnArray,
    /// An element outside the closed set.
    UnknownToken(String),
    /// The same token twice.
    Duplicate(String),
    /// Tokens not in the canonical order.
    NotAscending(String),
    /// `flush-subnormals` together with a `bit-stable` `math_fidelity` (§6.17-0002 restated).
    FlushWithBitStable,
}

/// Parse the Guarantees `numerics_assumptions` value (§6.8-0016): `[<token>, ...]`, tokens from
/// [`NUMERICS_ASSUMPTION_TOKENS`], strictly ascending in that order, no repeat. `math_fidelity` is the
/// section's `math_fidelity` value, for the one cross-rule.
pub fn parse_numerics_assumptions(value: &str, math_fidelity: &str) -> Result<Vec<&'static str>, NumericsDecline> {
    let inner = value.strip_prefix('[').and_then(|v| v.strip_suffix(']')).ok_or(NumericsDecline::NotAnArray)?;
    if inner.is_empty() {
        return Err(NumericsDecline::NotAnArray);
    }
    let mut out: Vec<&'static str> = Vec::new();
    for el in inner.split(", ") {
        let tok = NUMERICS_ASSUMPTION_TOKENS
            .iter()
            .copied()
            .find(|t| *t == el)
            .ok_or_else(|| NumericsDecline::UnknownToken(el.to_string()))?;
        if let Some(prev) = out.last() {
            if *prev == tok {
                return Err(NumericsDecline::Duplicate(tok.to_string()));
            }
            if *prev > tok {
                return Err(NumericsDecline::NotAscending(tok.to_string()));
            }
        }
        out.push(tok);
    }
    if out.contains(&"flush-subnormals") && math_fidelity == "bit-stable" {
        return Err(NumericsDecline::FlushWithBitStable);
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// Interface `output_extents` (§6.4-0011, §6.5-0021)
// ---------------------------------------------------------------------------

/// A typed decline of the `output_extents` value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtentsDecline {
    /// The value is not `[...]`.
    NotAnArray,
    /// Element count differs from the number of output operands.
    CountMismatch { want: usize, got: usize },
    /// An element that is neither `-` nor `extents(<e0>,<e1>,...)`.
    Malformed(String),
    /// An `extents(...)` element with other than `rank` expressions (arity mismatch).
    RankMismatch { want: usize, got: usize },
    /// A whitespace character inside an element (the grammar carries none).
    NonCanonical(String),
    /// An expression the §6.6-0006 grammar declines, or one that is negative.
    BadExpression(String),
}

/// What the Interface says about one output operand's extents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutputExtents {
    /// `-`: the contract states nothing (the shape check is undetermined for this output).
    Undetermined,
    /// One §6.6-0006 expression per axis, spelled without spaces.
    Axes(Vec<String>),
}

fn top_level_commas(s: &str) -> Vec<&str> {
    let (mut depth, mut start, mut out) = (0i32, 0usize, Vec::new());
    for (i, c) in s.char_indices() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                out.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&s[start..]);
    out
}

/// Parse the Interface `output_extents` value (§6.5-0021): `[e0, e1, ...]`, exactly one element per
/// output operand in canonical operand order; each `-` or `extents(<expr>,...)` with exactly
/// `scalars.rank` expressions. Each expression is checked against the §6.6-0006 grammar and the
/// launch-scalar vocabulary in `scalars`, and must evaluate non-negative.
pub fn parse_output_extents(
    value: &str,
    n_outputs: usize,
    scalars: &LaunchScalars,
) -> Result<Vec<OutputExtents>, ExtentsDecline> {
    let inner = value.strip_prefix('[').and_then(|v| v.strip_suffix(']')).ok_or(ExtentsDecline::NotAnArray)?;
    let parts: Vec<&str> = if inner.is_empty() { Vec::new() } else { inner.split(", ").collect() };
    if parts.len() != n_outputs {
        return Err(ExtentsDecline::CountMismatch { want: n_outputs, got: parts.len() });
    }
    parts.into_iter().map(|p| parse_one_extents(p, scalars)).collect()
}

fn parse_one_extents(p: &str, scalars: &LaunchScalars) -> Result<OutputExtents, ExtentsDecline> {
    if p.contains(char::is_whitespace) {
        return Err(ExtentsDecline::NonCanonical(p.to_string()));
    }
    if p == "-" {
        return Ok(OutputExtents::Undetermined);
    }
    let body = p
        .strip_prefix("extents(")
        .and_then(|b| b.strip_suffix(')'))
        .ok_or_else(|| ExtentsDecline::Malformed(p.to_string()))?;
    let exprs = top_level_commas(body);
    let rank = scalars.rank as usize;
    if rank == 0 {
        // A rank-0 output has no axis to state: its one spelling is `extents()`.
        return if body.is_empty() {
            Ok(OutputExtents::Axes(Vec::new()))
        } else {
            Err(ExtentsDecline::RankMismatch { want: 0, got: exprs.len() })
        };
    }
    if exprs.len() != rank {
        return Err(ExtentsDecline::RankMismatch { want: rank, got: exprs.len() });
    }
    for e in &exprs {
        eval(e, scalars, EvalMode::Domain).map_err(|d| ExtentsDecline::BadExpression(format!("{e}: {d:?}")))?;
    }
    Ok(OutputExtents::Axes(exprs.into_iter().map(String::from).collect()))
}

/// Block-level shape check of an `output_extents` value, used by the Interface section reader, which
/// does not hold the operand count: an array whose every element is `-` or `extents(...)` with exactly
/// `rank` top-level expressions and no whitespace. The operand count and each expression are checked by
/// [`parse_output_extents`].
#[must_use]
pub fn output_extents_well_shaped(value: &str, rank: usize) -> bool {
    let Some(inner) = value.strip_prefix('[').and_then(|v| v.strip_suffix(']')) else { return false };
    if inner.is_empty() {
        return true;
    }
    inner.split(", ").all(|p| {
        if p.contains(char::is_whitespace) {
            return false;
        }
        if p == "-" {
            return true;
        }
        let Some(body) = p.strip_prefix("extents(").and_then(|b| b.strip_suffix(')')) else { return false };
        let n = if body.is_empty() { 0 } else { top_level_commas(body).len() };
        n == rank && top_level_commas(body).iter().all(|e| !e.is_empty())
            || (rank == 0 && body.is_empty())
    })
}

/// The verdict of the §6.4-0011 shape check for one output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapeCheck {
    /// Every axis evaluated and equals the shape rule's extent.
    Match,
    /// Some axis evaluated to a different value.
    Mismatch,
    /// The contract states nothing for this output (`-`), or an expression cannot be evaluated.
    Undetermined,
}

/// §6.4-0011: compare the declared extents, evaluated against `scalars`, with the extents the shape
/// rule gives; an output stated `-` is undetermined, never a mismatch.
#[must_use]
pub fn check_output_extents(declared: &OutputExtents, scalars: &LaunchScalars, shape_rule: &[i64]) -> ShapeCheck {
    let OutputExtents::Axes(exprs) = declared else { return ShapeCheck::Undetermined };
    if exprs.len() != shape_rule.len() {
        return ShapeCheck::Mismatch;
    }
    for (e, want) in exprs.iter().zip(shape_rule) {
        match eval(e, scalars, EvalMode::Domain) {
            Ok(v) if v == *want => {}
            Ok(_) => return ShapeCheck::Mismatch,
            Err(_) => return ShapeCheck::Undetermined,
        }
    }
    ShapeCheck::Match
}
