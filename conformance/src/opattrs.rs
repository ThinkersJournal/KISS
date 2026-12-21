// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reference encoder for the KISS-Ops OpAttrs canonical wire encoding (Ops §6.19).
//!
//! Design rules, verbatim from §6.19 (each field of every per-op schema is
//! emitted **explicitly at its resolved value** — no elision, R1):
//!   * enums are frozen little-endian `u8` ordinals, `0` reserved (§6.19.2);
//!   * `reduce_axes` is a `u16` LE multiplex with a rank-aware total precedence
//!     (§6.19-0020) — the operand rank is NOT in the blob, so the category is
//!     derived from the reduced-axis set and the rank;
//!   * window-parameter vectors are a `u8` count then that many `u32` LE
//!     elements in ascending spatial-axis order (§6.19-0023);
//!   * fields appear in the canonical per-op order (§6.19.3), names never on the
//!     wire — the embedding layer's `op_name` selects the schema.

use crate::eval_decline::EvalDecline;
use std::collections::BTreeSet;

// ---- §6.19.2 sub-vocabularies: frozen u8 ordinals, 0 reserved ----------------

macro_rules! ordinal_enum {
    ($(#[$m:meta])* $name:ident { $($variant:ident = $ord:literal),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name { $($variant),+ }
        impl $name {
            /// The frozen wire ordinal (§6.19.2).
            pub fn ordinal(self) -> u8 { match self { $($name::$variant => $ord),+ } }
        }
    };
}

ordinal_enum!(/// §6.19-0014 (the first four are the scalar folds of §6.11-0002; the last three are the tuple-state
    /// monoids of §6.11-0026 to §6.11-0029)
    Monoid { Sum = 1, Prod = 2, Max = 3, Min = 4, Welford = 5, OnlineSoftmax = 6, ArgMax = 7 });
ordinal_enum!(/// §6.19-0015
    OobPolicy { Skip = 1, Clamp = 2, ZeroFill = 3, Reject = 4 });
ordinal_enum!(/// §6.19-0016
    ScatterCombine { Assign = 1, AtomicAdd = 2, AtomicMax = 3, AtomicMin = 4 });
ordinal_enum!(/// §6.19-0017
    IndexDtype { U32 = 1, I32 = 2, I64 = 3 });
ordinal_enum!(/// §6.19-0018
    SortDirection { Ascending = 1, Descending = 2 });
ordinal_enum!(/// §6.19-0019
    ScanExclusivity { Inclusive = 1, Exclusive = 2 });
ordinal_enum!(/// §6.19-0021 (schema field `output_column_ordering`)
    ColumnOrdering { ChannelMajor = 1, TapMajor = 2 });
ordinal_enum!(/// §6.19.2 `math_fidelity` (schema field of `reduce`/`prefix_scan`, §6.19-0025/-0026): the
    /// §6.17-0001 MathFidelity members in their declared order; `0` reserved. NOT the `st`/`rm`
    /// structure_key spelling, which is a different channel.
    MathFidelityOrd { BitStable = 1, ReducedMantissa = 2, ContractionPermitted = 3 });

ordinal_enum!(/// §6.19-0041 (schema field `rounding` of `cast`, §6.21-0002)
    CastRounding { NearestEven = 1, TowardZero = 2, TowardNegInf = 3, TowardPosInf = 4 });
ordinal_enum!(/// §6.19-0041 (schema field `saturation` of `cast`, §6.21-0003)
    CastSaturation { None = 1, Clamp = 2 });

ordinal_enum!(/// §6.17-0011 (schema field `accuracy_kind` of `matmul`, 0.18.0): the kind of the requested accuracy bound,
    /// in the shape of the Contract tier (KISS-CONTRACT §6.8-0002). Replaces the 0.17.0 `precision_tag`, which
    /// named a kernel's internal strategy (board 443).
    AccuracyKind { None = 1, MaxUlp = 2, MaxRelative = 3, MaxAbsolute = 4 });

/// `accumulator` byte meaning "the compute dtype" (the §6.17-0005 diagonal, §6.19-0025).
pub const ACCUMULATOR_COMPUTE_DTYPE: u8 = 0x00;

// ---- §6.19-0020 reduce_axes multiplex ---------------------------------------

/// `reduce_axes` u16 for a reduction (`reduce`/`reduce_var`/`reduce_std`) over
/// `reduced` axes of an operand of rank `rank`, per the §6.19-0020 total
/// precedence: all-axes (0xFFFF) beats trailing-only (0xFFFE) beats subset mask.
/// A reduction never emits 0x0000 (§6.19-0038).
pub fn reduce_axes_reduction(reduced: &[usize], rank: usize) -> Result<u16, Decline> {
    check_rank(rank)?;
    let set: BTreeSet<usize> = reduced.iter().copied().collect();
    if set.is_empty() || set.iter().any(|&k| k >= rank) {
        return Err(Decline::Unencodable { field: "reduce_axes" });
    }
    let all: BTreeSet<usize> = (0..rank).collect();
    Ok(if set == all {
        0xFFFF
    } else if rank > 1 && set.len() == 1 && set.contains(&(rank - 1)) {
        0xFFFE
    } else {
        set.iter().fold(0u16, |m, &k| m | (1u16 << k)) // low-byte subset mask
    })
}

/// `reduce_axes` u16 for a `prefix_scan` folding over the single axis `axis`
/// (§6.19-0020 scan precedence): trailing axis of a rank>1 operand -> 0xFFFE,
/// otherwise the single-bit subset mask. Never 0xFFFF, never 0x0000.
pub fn reduce_axes_scan(axis: usize, rank: usize) -> Result<u16, Decline> {
    check_rank(rank)?;
    if axis >= rank {
        return Err(Decline::Unencodable { field: "reduce_axes" });
    }
    Ok(if rank > 1 && axis == rank - 1 { 0xFFFE } else { 1u16 << axis })
}

/// An operand rank outside `1..=MAX_RANK` has no `reduce_axes` word (§6.19-0050).
fn check_rank(rank: usize) -> Result<(), Decline> {
    if (1..=MAX_RANK as usize).contains(&rank) {
        Ok(())
    } else {
        Err(Decline::Unencodable { field: "rank" })
    }
}

/// A non-zero accumulator is only defined for `sum` and `prod` (§6.19-0025, §6.19-0026).
fn check_accumulator(monoid: Monoid, accumulator: u8) -> Result<(), Decline> {
    if accumulator == ACCUMULATOR_COMPUTE_DTYPE || matches!(monoid, Monoid::Sum | Monoid::Prod) {
        Ok(())
    } else {
        Err(Decline::Unencodable { field: "accumulator" })
    }
}

fn push_u16_le(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}

/// A window-parameter vector (§6.19-0023): `u8` count then count × `u32` LE, in
/// the given (ascending spatial-axis) order — never sorted.
pub fn window_param_vector(elems: &[u32]) -> Result<Vec<u8>, Decline> {
    if elems.len() > MAX_RANK as usize {
        return Err(Decline::Unencodable { field: "window_vector_len" });
    }
    let mut out = vec![elems.len() as u8];
    for &e in elems {
        out.extend_from_slice(&e.to_le_bytes());
    }
    Ok(out)
}

// ---- §6.19.3 per-op schemas (canonical field order = ABI) -------------------
//
// Every field is emitted explicitly at its resolved value. Callers pass resolved
// values; a "defaulted" and an "explicit-equal" field therefore produce the same
// bytes (§6.19-0005, Appendix E.3).

/// `reduce`: monoid, reduce_axes, keepdim, accumulator, math_fidelity (§6.19-0025, sk4).
///
/// `accumulator` is [`ACCUMULATOR_COMPUTE_DTYPE`] (`0x00`) or the 1-based §6.1-table dtype ordinal of
/// a float accumulator; it MUST be `0x00` for `max`/`min` (§6.19-0025).
pub fn encode_reduce(
    monoid: Monoid,
    reduced: &[usize],
    rank: usize,
    keepdim: bool,
    accumulator: u8,
    fidelity: MathFidelityOrd,
) -> Result<Vec<u8>, Decline> {
    check_accumulator(monoid, accumulator)?;
    let mut out = vec![monoid.ordinal()];
    push_u16_le(&mut out, reduce_axes_reduction(reduced, rank)?);
    out.push(keepdim as u8);
    out.push(accumulator);
    out.push(fidelity.ordinal());
    Ok(out)
}

/// `matmul`: accumulator, math_fidelity, accuracy_kind, accuracy_value (§6.19-0049; board 426 6 "A", board 443).
/// `accuracy_value` is a `u64` count under `max_ulp`, the IEEE 754 binary64 bits under `max_relative` and
/// `max_absolute`, and `0` under `none`. Eleven bytes.
/// `accumulator` is [`ACCUMULATOR_COMPUTE_DTYPE`] or the 1-based §6.1-table dtype ordinal (a float for a float
/// compute dtype, a signed 32- or 64-bit integer for an integer one, §6.17-0010; that legality needs the
/// operand's dtype and is `structural::matmul_attrs_check`'s).
pub fn encode_matmul(accumulator: u8, fidelity: MathFidelityOrd, kind: AccuracyKind, value: u64) -> Vec<u8> {
    let mut out = vec![accumulator, fidelity.ordinal(), kind.ordinal()];
    out.extend_from_slice(&value.to_le_bytes());
    out
}

/// Validate a decoded `matmul` blob `[accumulator, math_fidelity, accuracy_kind, accuracy_value u64 LE]`
/// (§6.19-0049): wrong length, a reserved `0` fidelity or kind, an out-of-table fidelity or kind, a non-zero value
/// under kind `none`, a NaN, infinite or negative `max_relative` / `max_absolute` value, and a reserved or
/// out-of-table accumulator ordinal are typed declines.
pub fn decode_matmul(blob: &[u8]) -> Result<(u8, MathFidelityOrd, AccuracyKind, u64), Decline> {
    use crate::structure_key::{DTYPES, RESERVED_DTYPES};
    if blob.len() != 11 {
        return Err(Decline::TruncatedBlob { need: 11, got: blob.len() });
    }
    let acc = blob[0];
    if acc != ACCUMULATOR_COMPUTE_DTYPE && DTYPES.get(acc as usize - 1).map_or(true, |d| RESERVED_DTYPES.contains(d)) {
        return Err(Decline::FieldOutOfRange { field: "accumulator", value: acc, max: DTYPES.len() as u8 });
    }
    let fid = match blob[1] {
        0 => return Err(Decline::ReservedZeroOrdinal { field: "math_fidelity" }),
        1 => MathFidelityOrd::BitStable,
        2 => MathFidelityOrd::ReducedMantissa,
        3 => MathFidelityOrd::ContractionPermitted,
        v => return Err(Decline::FieldOutOfRange { field: "math_fidelity", value: v, max: 3 }),
    };
    let kind = match blob[2] {
        0 => return Err(Decline::ReservedZeroOrdinal { field: "accuracy_kind" }),
        1 => AccuracyKind::None,
        2 => AccuracyKind::MaxUlp,
        3 => AccuracyKind::MaxRelative,
        4 => AccuracyKind::MaxAbsolute,
        v => return Err(Decline::FieldOutOfRange { field: "accuracy_kind", value: v, max: 4 }),
    };
    let mut raw = [0u8; 8];
    raw.copy_from_slice(&blob[3..11]);
    let value = u64::from_le_bytes(raw);
    match kind {
        AccuracyKind::None if value != 0 => return Err(Decline::AccuracyValue { kind: blob[2] }),
        AccuracyKind::MaxRelative | AccuracyKind::MaxAbsolute => {
            let f = f64::from_bits(value);
            // a sign bit with a zero magnitude is -0.0: not negative, but still not a bound a producer emits
            if !f.is_finite() || f.is_sign_negative() {
                return Err(Decline::AccuracyValue { kind: blob[2] });
            }
        }
        _ => {}
    }
    Ok((acc, fid, kind, value))
}

/// `prefix_scan`: monoid, reduce_axes, exclusivity, accumulator, math_fidelity (§6.19-0026, sk4).
pub fn encode_prefix_scan(
    monoid: Monoid,
    axis: usize,
    rank: usize,
    excl: ScanExclusivity,
    accumulator: u8,
    fidelity: MathFidelityOrd,
) -> Result<Vec<u8>, Decline> {
    check_accumulator(monoid, accumulator)?;
    let mut out = vec![monoid.ordinal()];
    push_u16_le(&mut out, reduce_axes_scan(axis, rank)?);
    out.push(excl.ordinal());
    out.push(accumulator);
    out.push(fidelity.ordinal());
    Ok(out)
}

/// `gather`: axis, oob_policy, index_operand, index_dtype (§6.19-0027).
pub fn encode_gather(axis: u8, oob: OobPolicy, index_operand: u8, index_dtype: IndexDtype) -> Vec<u8> {
    vec![axis, oob.ordinal(), index_operand, index_dtype.ordinal()]
}

/// `scatter`: axis, combine, oob_policy(=skip fixed), index_operand, index_dtype (§6.19-0028).
pub fn encode_scatter(
    axis: u8,
    combine: ScatterCombine,
    oob: OobPolicy,
    index_operand: u8,
    index_dtype: IndexDtype,
) -> Vec<u8> {
    vec![axis, combine.ordinal(), oob.ordinal(), index_operand, index_dtype.ordinal()]
}

/// `sort_network`: axis(=trailing r-1), direction, stability (§6.19-0029).
pub fn encode_sort_network(axis: u8, direction: SortDirection, stability: bool) -> Vec<u8> {
    vec![axis, direction.ordinal(), stability as u8]
}

/// `reduce_var` / `reduce_std`: reduce_axes, keepdim, bessel_correction (§6.19-0030).
pub fn encode_reduce_var(reduced: &[usize], rank: usize, keepdim: bool, bessel: bool) -> Result<Vec<u8>, Decline> {
    let mut out = Vec::new();
    push_u16_le(&mut out, reduce_axes_reduction(reduced, rank)?);
    out.push(keepdim as u8);
    out.push(bessel as u8);
    Ok(out)
}

/// `reduce_mean` / `reduce_norm2` / `logsumexp` / `any` / `all`: reduce_axes, keepdim (§6.19-0043).
pub fn encode_reduction_family(reduced: &[usize], rank: usize, keepdim: bool) -> Result<Vec<u8>, Decline> {
    let mut out = Vec::new();
    push_u16_le(&mut out, reduce_axes_reduction(reduced, rank)?);
    out.push(keepdim as u8);
    Ok(out)
}

/// `argmax` / `argmin`: keepdim, tie_rule (§6.19-0044, §6.19-0045).
pub fn encode_arg_reduce(keepdim: bool, tie_rule: crate::structural::TieRule) -> Vec<u8> {
    vec![keepdim as u8, tie_rule.ordinal()]
}

/// `softmax` / `log_softmax` / `rms_norm` / `layer_norm`: `norm_axes`, the §6.19-0020 `reduce_axes` word
/// for the normalized axis set of an operand of `rank` (§6.19-0031).
pub fn encode_norm_axes(axes: &[usize], rank: usize) -> Result<Vec<u8>, Decline> {
    let mut out = Vec::new();
    push_u16_le(&mut out, reduce_axes_reduction(axes, rank)?);
    Ok(out)
}

/// `index_select`: axis, index_operand, index_dtype (§6.19-0034).
pub fn encode_index_select(axis: u8, index_operand: u8, index_dtype: IndexDtype) -> Vec<u8> {
    vec![axis, index_operand, index_dtype.ordinal()]
}

/// `cast`: target_dtype (the 1-based §6.1 dtype ordinal), rounding, saturation (§6.19-0042).
pub fn encode_cast(target_dtype: u8, rounding: CastRounding, saturation: CastSaturation) -> Vec<u8> {
    vec![target_dtype, rounding.ordinal(), saturation.ordinal()]
}

/// `concat`: axis (§6.19-0042).
pub fn encode_concat(axis: u8) -> Vec<u8> {
    vec![axis]
}

/// `bitcast`: the destination `target_dtype` ordinal (§6.19-0048).
pub fn encode_bitcast(target_dtype: u8) -> Vec<u8> {
    vec![target_dtype]
}

/// `iota`: `target_dtype` ordinal, the `extents` vector (§6.19-0023 encoding, one extent per output axis), `axis`
/// (§6.19-0047).
pub fn encode_iota(target_dtype: u8, extents: &[u32], axis: u8) -> Result<Vec<u8>, Decline> {
    let mut out = vec![target_dtype];
    out.extend(window_param_vector(extents)?);
    out.push(axis);
    Ok(out)
}

/// `squeeze` / `unsqueeze`: the plain `u8` axes mask (§6.19-0046). `0x00` is reserved.
pub fn encode_axes_mask(mask: u8) -> Vec<u8> {
    vec![mask]
}

/// `avg_pool`: window_size, stride, dilation, padding_lo, padding_hi, count_include_pad (§6.19-0032).
pub fn encode_avg_pool(
    window: &[u32],
    stride: &[u32],
    dilation: &[u32],
    padding_lo: &[u32],
    padding_hi: &[u32],
    count_include_pad: bool,
) -> Result<Vec<u8>, Decline> {
    let mut out = Vec::new();
    for v in [window, stride, dilation, padding_lo, padding_hi] {
        out.extend(window_param_vector(v)?);
    }
    out.push(count_include_pad as u8);
    Ok(out)
}

/// `im2col`: window_size, stride, dilation, padding_lo, padding_hi, output_column_ordering (§6.19-0033).
pub fn encode_im2col(
    window: &[u32],
    stride: &[u32],
    dilation: &[u32],
    padding_lo: &[u32],
    padding_hi: &[u32],
    column_ordering: ColumnOrdering,
) -> Result<Vec<u8>, Decline> {
    let mut out = Vec::new();
    for v in [window, stride, dilation, padding_lo, padding_hi] {
        out.extend(window_param_vector(v)?);
    }
    out.push(column_ordering.ordinal());
    Ok(out)
}

// ---- Reader side: a typed decline, never a panic (Conform §6.7) --------------

/// A typed decline raised when a blob fails validation. A reader MUST refuse a
/// malformed OpAttrs blob with a decline of this shape, never a crash/panic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decline {
    /// An enum field carried the reserved `0` ordinal (§6.19.2).
    ReservedZeroOrdinal { field: &'static str },
    /// `reduce_axes` fell in the reserved band 0x0100..=0xFFFD (§6.19-0020).
    ReservedReduceAxes { value: u16 },
    /// The blob was shorter than the op's schema requires.
    TruncatedBlob { need: usize, got: usize },
    /// A bounded field exceeded its pinned maximum (§6.19-0027, §6.19-0037):
    /// `axis` must be < MAX_RANK, `index_operand` < MAX_OPERANDS.
    FieldOutOfRange { field: &'static str, value: u8, max: u8 },
    /// A `matmul` `accuracy_value` that its `accuracy_kind` forbids (§6.19-0049): non-zero under `none`, or NaN,
    /// infinite or negative under `max_relative` / `max_absolute`. `kind` is the wire ordinal.
    AccuracyValue { kind: u8 },
    /// An encoder was asked for a blob it cannot write (§6.19-0050). `field` names the refused input.
    /// Raised by the encoding side only; the names are this crate's, not a KISS decline-code set.
    Unencodable { field: &'static str },
}

impl Decline {
    /// The §6.22 code for a window/permutation vector longer than `MAX_RANK` (§6.19-0037). `None` for
    /// every other decline: this crate does not yet map them.
    pub fn window_vector_code(&self) -> Option<EvalDecline> {
        match self {
            Decline::Unencodable { field: "window_vector_len" }
            | Decline::FieldOutOfRange { field: "window_vector_len", .. } => Some(EvalDecline::RankExceeded),
            _ => None,
        }
    }
}

/// Read a window/permutation parameter vector (§6.19-0023): `u8` count then count x `u32` LE. A count
/// above `MAX_RANK` is a typed decline, never a panic or an over-read (§6.19-0037: "a reader MUST
/// reject any such out-of-range field with a typed decline"); a blob shorter than its count declares
/// is `TruncatedBlob`. Bytes after the last element are not inspected.
pub fn decode_window_param_vector(blob: &[u8]) -> Result<Vec<u32>, Decline> {
    let Some(&count) = blob.first() else {
        return Err(Decline::TruncatedBlob { need: 1, got: 0 });
    };
    if count > MAX_RANK {
        return Err(Decline::FieldOutOfRange { field: "window_vector_len", value: count, max: MAX_RANK });
    }
    let need = 1 + 4 * count as usize;
    if blob.len() < need {
        return Err(Decline::TruncatedBlob { need, got: blob.len() });
    }
    Ok(blob[1..need].chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect())
}

/// The pinned shared-anchor bounds for the OpAttrs channel of this op-set
/// version (§6.19-0037), co-versioned with KISS-Classify (§2.8). Inlined as
/// concrete values so the range MUSTs of §6.19 are verifiable from KISS-Ops plus
/// the umbrella alone.
pub const MAX_RANK: u8 = 8;
pub const MAX_OPERANDS: u8 = 16;

/// Validate a decoded `gather` blob (`[axis, oob, index_operand, index_dtype]`),
/// returning a typed decline for a malformed one. Demonstrates modality 4.
pub fn decode_gather(blob: &[u8]) -> Result<(u8, OobPolicy, u8, IndexDtype), Decline> {
    if blob.len() != 4 {
        return Err(Decline::TruncatedBlob { need: 4, got: blob.len() });
    }
    let oob = match blob[1] {
        0 => return Err(Decline::ReservedZeroOrdinal { field: "oob_policy" }),
        1 => OobPolicy::Skip,
        2 => OobPolicy::Clamp,
        3 => OobPolicy::ZeroFill,
        4 => OobPolicy::Reject,
        _ => return Err(Decline::ReservedZeroOrdinal { field: "oob_policy" }),
    };
    let idt = match blob[3] {
        0 => return Err(Decline::ReservedZeroOrdinal { field: "index_dtype" }),
        1 => IndexDtype::U32,
        2 => IndexDtype::I32,
        3 => IndexDtype::I64,
        _ => return Err(Decline::ReservedZeroOrdinal { field: "index_dtype" }),
    };
    // §6.19-0027: axis is range 0..MAX_RANK-1, index_operand 0..MAX_OPERANDS-1.
    // An out-of-range field would index a nonexistent axis/operand downstream, so
    // a reader MUST reject it rather than pass it through (§6.19-0037 pins the
    // bounds). The previous decoder returned both fields unchecked.
    if blob[0] >= MAX_RANK {
        return Err(Decline::FieldOutOfRange { field: "axis", value: blob[0], max: MAX_RANK });
    }
    if blob[2] >= MAX_OPERANDS {
        return Err(Decline::FieldOutOfRange { field: "index_operand", value: blob[2], max: MAX_OPERANDS });
    }
    Ok((blob[0], oob, blob[2], idt))
}

/// Validate a decoded `cast` blob (`[target_dtype, rounding, saturation]`, §6.19-0042): a `target_dtype`
/// of `0x00` (a cast has no compute-dtype diagonal), one past the §6.1 table, or naming a reserved dtype,
/// and an enum field that is `0` or outside its set, are typed declines, never a panic.
pub fn decode_cast(blob: &[u8]) -> Result<(u8, CastRounding, CastSaturation), Decline> {
    use crate::structure_key::{DTYPES, RESERVED_DTYPES};
    if blob.len() != 3 {
        return Err(Decline::TruncatedBlob { need: 3, got: blob.len() });
    }
    if blob[0] == 0 {
        return Err(Decline::ReservedZeroOrdinal { field: "target_dtype" });
    }
    let named = DTYPES.get(blob[0] as usize - 1);
    if named.map_or(true, |d| RESERVED_DTYPES.contains(d)) {
        return Err(Decline::FieldOutOfRange { field: "target_dtype", value: blob[0], max: DTYPES.len() as u8 });
    }
    let rounding = match blob[1] {
        1 => CastRounding::NearestEven,
        2 => CastRounding::TowardZero,
        3 => CastRounding::TowardNegInf,
        4 => CastRounding::TowardPosInf,
        _ => return Err(Decline::ReservedZeroOrdinal { field: "rounding" }),
    };
    let saturation = match blob[2] {
        1 => CastSaturation::None,
        2 => CastSaturation::Clamp,
        _ => return Err(Decline::ReservedZeroOrdinal { field: "saturation" }),
    };
    Ok((blob[0], rounding, saturation))
}

/// Validate a decoded `bitcast` blob (`[target_dtype]`, §6.19-0048): a zero, out-of-table or reserved ordinal is a
/// typed decline. Whether the destination is legal for the operand's dtype is the op's rule (§6.21-0005).
pub fn decode_bitcast(blob: &[u8]) -> Result<u8, Decline> {
    use crate::structure_key::{DTYPES, RESERVED_DTYPES};
    if blob.len() != 1 {
        return Err(Decline::TruncatedBlob { need: 1, got: blob.len() });
    }
    if blob[0] == 0 {
        return Err(Decline::ReservedZeroOrdinal { field: "target_dtype" });
    }
    if DTYPES.get(blob[0] as usize - 1).map_or(true, |d| RESERVED_DTYPES.contains(d)) {
        return Err(Decline::FieldOutOfRange { field: "target_dtype", value: blob[0], max: DTYPES.len() as u8 });
    }
    Ok(blob[0])
}

/// Validate a decoded `iota` blob (`[target_dtype, extents…, axis]`, §6.19-0047): a zero or reserved dtype ordinal,
/// an empty or over-long extent vector, a zero extent and an `axis` at or above the extent count are typed
/// declines. Which dtypes may hold the count is the op's rule (§6.11-0025), not the blob reader's.
pub fn decode_iota(blob: &[u8]) -> Result<(u8, Vec<u32>, u8), Decline> {
    use crate::structure_key::{DTYPES, RESERVED_DTYPES};
    let Some(&dt) = blob.first() else {
        return Err(Decline::TruncatedBlob { need: 1, got: 0 });
    };
    if dt == 0 {
        return Err(Decline::ReservedZeroOrdinal { field: "target_dtype" });
    }
    if DTYPES.get(dt as usize - 1).map_or(true, |d| RESERVED_DTYPES.contains(d)) {
        return Err(Decline::FieldOutOfRange { field: "target_dtype", value: dt, max: DTYPES.len() as u8 });
    }
    let extents = decode_window_param_vector(&blob[1..])?;
    if extents.is_empty() || extents.contains(&0) {
        return Err(Decline::ReservedZeroOrdinal { field: "extents" });
    }
    let end = 1 + 1 + 4 * extents.len();
    let Some(&axis) = blob.get(end) else {
        return Err(Decline::TruncatedBlob { need: end + 1, got: blob.len() });
    };
    if axis as usize >= extents.len() {
        return Err(Decline::FieldOutOfRange { field: "axis", value: axis, max: extents.len() as u8 });
    }
    Ok((dt, extents, axis))
}

/// Validate a decoded `concat` blob (`[axis]`, range `0..MAX_RANK-1`, §6.19-0042).
pub fn decode_concat(blob: &[u8]) -> Result<u8, Decline> {
    if blob.len() != 1 {
        return Err(Decline::TruncatedBlob { need: 1, got: blob.len() });
    }
    if blob[0] >= MAX_RANK {
        return Err(Decline::FieldOutOfRange { field: "axis", value: blob[0], max: MAX_RANK });
    }
    Ok(blob[0])
}

/// Validate a decoded `squeeze` / `unsqueeze` blob (`[axes]`, a plain `u8` mask, §6.19-0046). The empty mask
/// `0x00` is reserved and a typed decline; a bit at or above the rank it applies to needs that rank, so the
/// op declines it (§6.11-0022, §6.11-0023), not the blob reader.
pub fn decode_axes_mask(blob: &[u8]) -> Result<u8, Decline> {
    if blob.len() != 1 {
        return Err(Decline::TruncatedBlob { need: 1, got: blob.len() });
    }
    if blob[0] == 0 {
        return Err(Decline::ReservedZeroOrdinal { field: "axes" });
    }
    Ok(blob[0])
}

/// Validate a `reduce_axes` u16 on a carrier OpAttrs blob (§6.19-0020, §6.19-0038).
///
/// The reserved band `0x0100..=0xFFFD` is malformed (§6.19-0020). So is `0x0000`:
/// it is the none/not-a-reduction sentinel whose sole role is the Classify
/// `structure_key` `-` token reconciliation (§6.19-0035), and every carrier op
/// that owns this field is a reduction or a scan, so `0x0000` is unreachable on
/// the OpAttrs channel and a reader MUST reject it as malformed (§6.19-0038).
pub fn validate_reduce_axes(value: u16) -> Result<(), Decline> {
    match value {
        0x0000 => Err(Decline::ReservedReduceAxes { value }),
        0x0100..=0xFFFD => Err(Decline::ReservedReduceAxes { value }),
        _ => Ok(()),
    }
}
