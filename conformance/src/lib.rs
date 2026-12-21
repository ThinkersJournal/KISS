// SPDX-License-Identifier: MIT OR Apache-2.0
//! KISS reference conformance harness — core.
//!
//! Non-normative. This crate is *a* conformant implementation of the KISS
//! specification with no privilege and no exemption (KISS-Conform §0). The
//! normative source is the specification text under `spec/`; where this code and
//! a spec clause disagree, the clause governs.
//!
//! It implements two of the four KISS-Conform test modalities over the POD-tier
//! encodings — every field of which is determinism-class exact-byte, so the
//! **exact-byte** comparator (Conform §6.8) applies throughout:
//!
//!   * **Golden byte-vectors** (Conform §6.4): a reference codec reproduces the
//!     exact bytes/tokens pinned in the spec appendices, compared byte-for-byte.
//!   * **Negative / decline vectors** (Conform §6.7): a reader rejects malformed
//!     input with a typed decline, never a panic.
//!
//! Covered so far: the KISS-Ops OpAttrs encoding ([`opattrs`], Ops §6.19), the
//! KISS-Classify `structure_key` token codec ([`structure_key`], Classify §6.7),
//! and the KISS-Announce 56-byte handshake envelope ([`announce`], Announce §6.1).

/// Declare a **runtime gate** on a test, binding the `Some` value or declining the run.
///
/// A test whose execution depends on something discovered at run time — a toolchain, a
/// device — MUST decline through this macro rather than by an open-coded
/// `eprintln!(...); return;`. The macro *is* the declaration: declaring the gate and
/// performing the skip are the same act, so a test cannot decline invisibly.
///
/// `tools/kiss_trace.py` discovers these textually and records such a test exactly as it
/// records a `#[cfg(feature = "...")]`-gated one. A clause whose backing tests are ALL
/// gated is reported as **GATE-ONLY**, and the report prints a second coverage figure
/// excluding those clauses, so a qualified number sits beside the headline.
///
/// It does NOT decide whether a gate was satisfied in a particular run: `kiss_trace` is
/// a static analyser and never executes the harness, so it cannot know. Per-run
/// crediting is out of its reach by construction. What this closes is the
/// **invisibility** — an open-coded skip was indistinguishable from an unconditional
/// test, so a gate-only clause could not be told apart from a genuinely verified one.
///
/// ```ignore
/// let msvc = runtime_gate_some!("msvc", find_msvc());
/// ```
#[macro_export]
macro_rules! runtime_gate_some {
    ($gate:literal, $opt:expr) => {
        match $opt {
            Some(v) => v,
            None => {
                eprintln!(
                    "KISS-SKIP[{}]: declared runtime gate unsatisfied — this test did NOT execute",
                    $gate
                );
                return;
            }
        }
    };
}

/// Declare a **runtime gate** on a test from a predicate; declines the run if false.
///
/// The predicate form of [`runtime_gate_some!`]. Same contract: declaring the gate and
/// performing the skip are one act, so the decline is always discoverable.
///
/// ```ignore
/// runtime_gate!("cuda", nvcc_present());
/// ```
#[macro_export]
macro_rules! runtime_gate {
    ($gate:literal, $cond:expr) => {
        if !$cond {
            eprintln!(
                "KISS-SKIP[{}]: declared runtime gate unsatisfied — this test did NOT execute",
                $gate
            );
            return;
        }
    };
}

pub mod accuracy;
pub mod announce;
pub mod bundle_envelope;
pub mod cast;
pub mod cli;
pub mod correlation_id;
pub mod bundle_isolation;
pub mod antifork;
pub mod consumer_verify;
pub mod contract;
pub mod section_vectors;
pub mod corpus;
pub mod decline;
pub mod decomp_grammar;
pub mod derivation_vectors;
pub mod device_query;
pub mod derive;
pub mod nan_provenance;
pub mod determinism;
pub mod eval_decline;
pub mod per_output;
pub mod differential;
pub mod harness;
pub mod dispatch;
pub mod dispatch_expr;
pub mod bind;
pub mod bind_vectors;
pub mod expressibility;
pub mod grammar;
pub mod region_vectors;
pub mod opattrs_schema;
pub mod fidelity;
pub mod fp;
pub mod hp;
pub mod dtype;
pub mod integer;
pub mod json;
pub mod layout;
pub mod lift_residue;
pub mod wire_fields;
pub mod key_match;
pub mod namespace_vocabulary;
pub mod op_dag;
pub mod op_dag_vectors;
pub mod op_identity;
pub mod op_identity_vectors;
pub mod opattrs_field_types;
pub mod op_resolve;
pub mod opattrs;
pub mod opattrs_axes;
pub mod opattrs_value;
pub mod packed_reduce;
pub mod quant_block;
pub mod reduction_reference;
pub mod reference_vectors;
pub mod semantics;
pub mod shape_expr;
pub mod structural;
pub mod structural_dag;
pub mod fuzz;
pub mod structure_key;
pub mod synth;
pub mod tolerance;
pub mod verify_record;
pub mod window;

/// A determinism/fidelity class (KISS-Ops §6.0-0001) that selects a comparator
/// (KISS-Conform §6.8). Only `ExactByte` is exercised in this slice; the POD
/// tiers (Classify, Ops encodings) are exact-byte throughout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeterminismClass {
    ExactByte,
    UlpTolerance,
    OrderInvariant,
}

/// Compare `actual` against `expected` under a determinism class (Conform §6.8).
pub fn compare(class: DeterminismClass, actual: &[u8], expected: &[u8]) -> Result<(), String> {
    match class {
        DeterminismClass::ExactByte => {
            if actual == expected {
                Ok(())
            } else {
                Err(format!(
                    "byte mismatch under exact-byte comparator\n    expected: {}\n    actual:   {}",
                    hex(expected),
                    hex(actual)
                ))
            }
        }
        other => Err(format!("comparator for {other:?} is not part of this slice")),
    }
}

/// The op-named comparator refinements of §6.8-0005 that OVERRIDE the declared class under
/// §6.8-0008's precedence: the complex-transcendental ops take the split comparator, not their
/// declared class. Kept as a SET so a further refinement is a data change (the KISS #271 shape),
/// matching §6.5-0017's "a further comparator is admitted under §6.8-0008's precedence".
pub const OP_NAMED_REFINEMENT_OPS: &[&str] = &["carg", "clog", "csqrt", "cexp"];

/// The comparator selected for a vector under §6.8-0008's precedence (§6.5-0017).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Comparator {
    /// An op-named refinement (§6.8-0005) OVERRIDES the declared class.
    OpNamedRefinement(&'static str),
    /// No refinement applies; the declared determinism/fidelity class is the default (§6.8-0006).
    ClassDefault(DeterminismClass),
}

/// Select the comparator under §6.8-0008's PRECEDENCE (§6.5-0017): an op-named refinement
/// overrides, and the declared `class` is only the DEFAULT the precedence falls back to — never
/// the selector directly. A reader that applies a vector's `class` without this step mis-compares
/// exactly the §6.8-0005 ops (a NaN-expected `carg` row compared bit-exact false-reds a conformant
/// implementation). For the two committed corpus files every op falls to `ClassDefault(exact-byte)`,
/// so routing selection through here is a behaviour-preserving no-op today; it is correct the moment
/// a refinement op is added.
pub fn comparator_for(op: &str, declared_class: DeterminismClass) -> Comparator {
    if OP_NAMED_REFINEMENT_OPS.contains(&op) {
        Comparator::OpNamedRefinement("split") // §6.8-0005
    } else {
        Comparator::ClassDefault(declared_class)
    }
}

/// Compare one output value under the two comparator layers: §6.8-0008 precedence selects the
/// comparator from `op` and `class`, then §6.8-0010 refines it for a NaN expected value according
/// to how that NaN arose on THIS row (`nan`), whatever the class. `actual` and `expected` are the
/// value's bytes, most significant first. A region has no single op name: pass `""`.
pub fn compare_output(
    op: &str,
    class: DeterminismClass,
    dtype: &str,
    actual: &[u8],
    expected: &[u8],
    ulp_bound: u64,
    nan: Option<nan_provenance::NanProvenance>,
) -> Result<(), String> {
    if let Some(prov) = nan {
        return nan_provenance::compare_nan_output(dtype, actual, expected, prov);
    }
    if nan_provenance::is_nan(dtype, expected) {
        return Err(format!("a NaN expected value needs its provenance (§6.8-0010, {dtype})"));
    }
    match comparator_for(op, class) {
        Comparator::ClassDefault(DeterminismClass::UlpTolerance) => {
            compare_ulp_bytes(dtype, actual, expected, ulp_bound)
        }
        Comparator::ClassDefault(class) => compare(class, actual, expected),
        Comparator::OpNamedRefinement(name) => {
            Err(format!("op `{op}` needs the `{name}` comparator, not a single-value compare"))
        }
    }
}

/// The ULP arm of [`compare_output`] on raw bytes: a NaN actual has no ULP key and is a mismatch.
fn compare_ulp_bytes(dtype: &str, actual: &[u8], expected: &[u8], ulp_bound: u64) -> Result<(), String> {
    let width = nan_provenance::float_width(dtype).ok_or_else(|| format!("unknown dtype `{dtype}`"))?;
    if actual.len() != expected.len() || actual.len() as u32 * 8 != width {
        return Err(format!("{dtype}: a value of the wrong width"));
    }
    if nan_provenance::is_nan(dtype, actual) {
        return Err(format!("{dtype}: NaN where a non-NaN value is expected"));
    }
    let bits = |b: &[u8]| b.iter().fold(0u64, |acc, &x| (acc << 8) | u64::from(x));
    let distance = ulp_key(width, bits(actual)).abs_diff(ulp_key(width, bits(expected)));
    if distance <= ulp_bound {
        Ok(())
    } else {
        Err(format!("{dtype}: ULP distance {distance} exceeds declared bound {ulp_bound}"))
    }
}

/// Map an f32 to a sign-magnitude-monotone key so that adjacent representable
/// values differ by 1 — the basis for a ULP-distance comparator. NaN is out of
/// domain (it is excluded from ULP-tolerance tests).
fn total_order_f32(x: f32) -> u32 {
    let b = x.to_bits();
    if b & 0x8000_0000 == 0 {
        b | 0x8000_0000 // positives (incl +0) sort above the negatives
    } else {
        !b // negatives: flip so more-negative sorts lower
    }
}

/// The sign-magnitude total-order key of a `width`-bit binary float pattern (Conform §6.8-0002b):
/// `b | 2^(w-1)` when the sign bit is clear, `(!b) mod 2^w` when it is set.
pub fn ulp_key(width: u32, bits: u64) -> u64 {
    let sign = 1u64 << (width - 1);
    let mask = if width == 64 { u64::MAX } else { (1u64 << width) - 1 };
    if bits & sign == 0 {
        bits | sign
    } else {
        !bits & mask
    }
}

/// The ULP distance between two finite f32 values (Conform §6.8, ULP-tolerance).
pub fn ulp_distance_f32(a: f32, b: f32) -> u64 {
    (total_order_f32(a) as u64).abs_diff(total_order_f32(b) as u64)
}

/// Compare two f32 results under a determinism class (Conform §6.8). Exact-byte
/// compares raw bit patterns, so ±0 and NaN payloads are distinguished;
/// ULP-tolerance accepts a distance within `ulp_bound` (the clause's declared
/// ULP, e.g. a §6.8 transcendental ceiling).
pub fn compare_f32(class: DeterminismClass, actual: f32, expected: f32, ulp_bound: u64) -> Result<(), String> {
    match class {
        DeterminismClass::ExactByte => {
            if actual.to_bits() == expected.to_bits() {
                Ok(())
            } else {
                Err(format!(
                    "exact-byte f32 mismatch: actual {:#010X}, expected {:#010X}",
                    actual.to_bits(),
                    expected.to_bits()
                ))
            }
        }
        DeterminismClass::UlpTolerance => {
            // Computed-NaN result comparison (§6.8-0010 / §6.16-0010): under the value
            // comparator a computed NaN compares by NaN-**ness** AND — where the dtype admits a
            // signaling NaN (f32 does) — by QUIETNESS; payload and sign are uncompared, and a
            // one-sided NaN (NaN where a finite or infinite value is expected, or vice versa) is
            // a mismatch. Routed through the one provenance mechanism so this arm cannot be
            // quietness-blind (#434 site 1); the exact-byte arm above is the moved/POD domain and
            // still bit-compares. This arm is not reached by a live conformance run (corpus NaN
            // cells route to `compare_nan_output` first), but `compare_f32` is a public comparator
            // with this direct contract, kept consistent with `agree`/`compare_c32_transcendental`/
            // the reduction comparators.
            if actual.is_nan() || expected.is_nan() {
                return crate::nan_provenance::compare_nan_output(
                    "f32",
                    &actual.to_be_bytes(),
                    &expected.to_be_bytes(),
                    crate::nan_provenance::NanProvenance::Computed,
                );
            }
            let d = ulp_distance_f32(actual, expected);
            if d <= ulp_bound {
                Ok(())
            } else {
                Err(format!("ULP distance {d} exceeds declared bound {ulp_bound} (actual {actual}, expected {expected})"))
            }
        }
        DeterminismClass::OrderInvariant => {
            Err("order-invariant comparator applies to reductions, not scalar results".into())
        }
    }
}

/// The split comparator for the complex transcendental ops `carg` / `clog` /
/// `csqrt` / `cexp` (KISS-OPS-6.18-0017). These carry exact-signed-zero and ±π
/// branch-endpoint requirements (§6.18-0008/0009/0010/0011) yet are class
/// **ULP/tolerance** (§6.18-0014) — and a plain tolerance comparator cannot see
/// either, because `ulp_distance_f32(-0.0, +0.0) == 1` (so any bound ≥ 1 accepts a
/// wrong sign of zero) and it treats a ±π endpoint as an in-tolerance value.
///
/// So each `c64` (pair-of-`f32`) result component `[re, im]` is compared thus (§6.18-0017):
///   (a) a component whose **expected** value is zero MUST match its sign bit
///       **exactly** (a `+0.0` result where `-0.0` is pinned is a failure);
///   (b) a component whose expected magnitude is π (a ±π branch endpoint) MUST
///       match its **sign** exactly;
///   (c) any other component is compared under ULP-tolerance within `ulp_bound`.
///   (c') a component that is a NaN on either side is a COMPUTED NaN (a complex
///        transcendental mints NaNs at branch cuts/poles), routed through
///        `nan_provenance::compare_nan_output`: both-NaN match iff their QUIETNESS agrees
///        (§6.16-0010; payload+sign uncompared), a one-sided NaN is a mismatch.
///
/// NaN / signed-zero VERDICTS, stated (not left implied) so #20 can pin them — per
/// component; the pair verdict is their AND (any component's mismatch fails the pair):
///   - one-sided NaN  -> MISMATCH. AGREES with kiss-ref `diff.rs`'s ulp-distance choice
///     (one-NaN -> `u64::MAX` -> exceeds any bound). Two independent implementations
///     agreeing is evidence to PIN it (#20).
///   - both-NaN       -> match iff QUIETNESS agrees. This is the §6.16-0010 refinement;
///     `diff.rs`'s ulp-distance choice (both-NaN -> 0, an UNCONDITIONAL match) is
///     quietness-BLIND and predates it. kiss-ref's own NaN-provenance comparator (their
///     PR #39) compares quietness, so the divergence is with the ulp-distance FUNCTION,
///     not kiss-ref's NaN path.
///   - +/-0 component -> EXACT-BYTE (arm (a)): a sign-of-zero flip is a MISMATCH. This
///     DIVERGES from `diff.rs` choice 4 (+/-0 -> distance 1, which a >=1-ULP bound
///     ACCEPTS) and sides with §6.8-0010(a)/§6.16-0009 sign handling. A POLICY choice for
///     #20, not a corollary of total-order adjacency — recorded here, not ruled.
pub fn compare_c32_transcendental(
    actual: [f32; 2],
    expected: [f32; 2],
    ulp_bound: u64,
) -> Result<(), String> {
    for (lane, (&a, &e)) in ["re", "im"].iter().zip(actual.iter().zip(expected.iter())) {
        if e == 0.0 {
            // (a) exact sign of a zero-valued component.
            if a.to_bits() != e.to_bits() {
                return Err(format!(
                    "{lane}: signed-zero mismatch (actual {:#010X}, expected {:#010X})",
                    a.to_bits(),
                    e.to_bits()
                ));
            }
        } else if e.abs() == std::f32::consts::PI {
            // (b) exact sign of a ±π branch endpoint.
            if a.is_sign_negative() != e.is_sign_negative() || a.abs() != e.abs() {
                return Err(format!(
                    "{lane}: ±π branch-endpoint mismatch (actual {a}, expected {e})"
                ));
            }
        } else if a.is_nan() || e.is_nan() {
            // (c') Computed-NaN component (§6.8-0010 / §6.16-0010): a complex transcendental
            // MINTS NaNs at branch cuts and poles, so a NaN component is COMPUTED. It compares
            // by NaN-**ness** AND — where the dtype admits a signaling NaN (f32 does) — by
            // QUIETNESS; payload and sign stay uncompared. One-sided NaN is a mismatch. Routed
            // through the one provenance mechanism so no lane can be quietness-blind (#434); the
            // zero-sign and ±π arms above stay bit/sign-exact.
            crate::nan_provenance::compare_nan_output(
                "f32",
                &a.to_be_bytes(),
                &e.to_be_bytes(),
                crate::nan_provenance::NanProvenance::Computed,
            )
            .map_err(|why| format!("{lane}: {why}"))?;
        } else {
            // (c) ULP-tolerance on an ordinary component.
            let d = ulp_distance_f32(a, e);
            if d > ulp_bound {
                return Err(format!(
                    "{lane}: ULP distance {d} exceeds bound {ulp_bound} (actual {a}, expected {e})"
                ));
            }
        }
    }
    Ok(())
}

/// Render bytes as space-separated uppercase hex — the spec's "bytes on the wire,
/// left to right" convention (Ops Appendix E).
pub fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Parse a spec golden-vector hex string into bytes. Any non-hex separator
/// (spaces, and the `·` field-grouping mark used in Ops Appendix E) is ignored,
/// so a vector may be transcribed exactly as printed.
pub fn parse_hex(s: &str) -> Vec<u8> {
    let digits: Vec<char> = s.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    assert!(digits.len() % 2 == 0, "hex string has an odd number of digits: {s:?}");
    digits
        .chunks(2)
        .map(|pair| u8::from_str_radix(&pair.iter().collect::<String>(), 16).unwrap())
        .collect()
}

/// Assert a reference-encoder output matches a spec golden vector byte-for-byte,
/// citing the pinning clause in any failure. This is one golden-vector check of
/// KISS-Conform modality 1 (§6.4) under the exact-byte comparator (§6.8).
#[track_caller]
pub fn assert_golden(clause: &str, name: &str, actual: &[u8], golden_hex: &str) {
    let expected = parse_hex(golden_hex);
    if let Err(e) = compare(DeterminismClass::ExactByte, actual, &expected) {
        panic!("[{clause}] golden vector `{name}` FAILED\n    {e}");
    }
}

#[cfg(test)]
mod core_tests {
    use super::*;

    // harness-internal: tests the suite's own hex parser/formatter (parse_hex / hex)
    #[test]
    fn hex_roundtrip() {
        assert_eq!(parse_hex("01 FF FF 01"), vec![0x01, 0xFF, 0xFF, 0x01]);
        assert_eq!(hex(&[0x00, 0x02, 0x01, 0x02]), "00 02 01 02");
        // the `··` grouping marks used in Appendix E are ignored
        assert_eq!(parse_hex("02·03 00 00 00·03 00 00 00").len(), 9);
    }

    // harness-internal: unit test of the harness exact-byte comparator on one equal and one differing pair; too weak to back KISS-CONFORM-6.8-0001
    #[test]
    fn exact_byte_comparator() {
        assert!(compare(DeterminismClass::ExactByte, &[1, 2], &[1, 2]).is_ok());
        assert!(compare(DeterminismClass::ExactByte, &[1, 2], &[1, 3]).is_err());
    }
}
