// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reference codec for the KISS-Contract structured/text **document** framing
//! (Contract §6.11) and the transport hard-reject reader discipline (Contract
//! §6.1). A contract is a UTF-8 text document — a pinned header line followed by
//! seven section blocks under pinned heading lines — self-delimited by the inner
//! body length its header line declares and integrity-checked by that line's
//! CRC-32 (§6.11-0002/-0003). It is **not** a length-prefixed binary envelope.
//!
//! Every field of the framing is determinism-class exact-byte (§6.0-0001) **with
//! one exception**: the optional, non-normative Semantics `human_annotation`
//! (§6.4-0001) sits **outside** that scope and MUST NOT be byte-compared. So the
//! exact-byte comparator (Conform §6.8) applies to the framing throughout, but to
//! a contract only after the projection in [`exact_byte_scoped`] — which removes
//! that one field, and must be applied to the BODY before the header's `len=` /
//! `crc32=` are derived, or the excluded field leaks back in through the
//! checksum. The golden document
//! bytes are transcribed from Contract Appendix C (the §2.5 strided `add`
//! contract: header line + Identity block + Semantics block).
//!
//! `std` has no CRC, so [`crc32_ieee`] is implemented from scratch: the IEEE
//! 802.3 polynomial (reflected `0xEDB88320`), initial `0xFFFFFFFF`, final XOR
//! `0xFFFFFFFF` (§6.11-0003).

// ---------------------------------------------------------------------------
// CRC-32 (IEEE 802.3), from scratch — §6.11-0003.
// ---------------------------------------------------------------------------

/// CRC-32 over `data` per §6.11-0003: IEEE 802.3 polynomial, **reflected**
/// (`0xEDB88320`), initial value `0xFFFFFFFF`, final XOR `0xFFFFFFFF`. This is the
/// canonical CRC-32/ISO-HDLC whose check value over ASCII `"123456789"` is
/// `0xCBF43926`.
pub fn crc32_ieee(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            // branchless conditional XOR of the reflected polynomial.
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

// ---------------------------------------------------------------------------
// §6.11-0001 — per-type field-value encoding.
// ---------------------------------------------------------------------------

/// A typed field value under the §6.11-0001 text encoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// A string / enumerated token: verbatim UTF-8 to the line's LF (MUST NOT
    /// contain an LF).
    Str(String),
    /// A decimal-ASCII integer (a negative value carries a leading `-`).
    Int(i64),
    /// An array: `[` then elements separated by `, ` then `]`, in pinned order.
    Array(Vec<String>),
    /// An opaque byte blob: `<n>:<hex>` where `<n>` is the decimal byte count and
    /// `<hex>` is exactly `2·n` **lowercase** hex digits (empty blob is `0:`).
    Blob(Vec<u8>),
    /// A real (floating-point) value pinned by its IEEE-754 bit pattern (§6.11-0010).
    Real(Real),
}

/// A real value carried by its IEEE 754-2019 bit pattern in a KISS-Classify float
/// dtype (§6.11-0010). Pinned by bits, never a decimal spelling (umbrella §3.5), so
/// ±0, ±∞, and NaN payloads round-trip exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Real {
    /// `f32` (IEEE-754 binary32) bit pattern.
    F32(u32),
    /// `f64` (IEEE-754 binary64) bit pattern.
    F64(u64),
}

impl Real {
    /// The `f32` real with the given value's bit pattern.
    pub fn f32(v: f32) -> Real {
        Real::F32(v.to_bits())
    }
    /// The `f64` real with the given value's bit pattern.
    pub fn f64(v: f64) -> Real {
        Real::F64(v.to_bits())
    }

    /// Parse a real per §6.11-0010: `f32:<8 lowercase hex>` or `f64:<16 lowercase hex>`; any other dtype
    /// token, a decimal spelling, or a hex run of the wrong width or case is `None`.
    pub fn parse(s: &str) -> Option<Real> {
        let lower_hex = |h: &str, n: usize| h.len() == n && h.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        if let Some(h) = s.strip_prefix("f32:") {
            return if lower_hex(h, 8) { u32::from_str_radix(h, 16).ok().map(Real::F32) } else { None };
        }
        let h = s.strip_prefix("f64:")?;
        if lower_hex(h, 16) { u64::from_str_radix(h, 16).ok().map(Real::F64) } else { None }
    }

    /// Render as `<dtype>:<hex>` — the dtype token, then the bit pattern as
    /// most-significant-byte-first (big-endian) lowercase hex, zero-padded to the
    /// dtype width (8 digits for `f32`, 16 for `f64`).
    pub fn render(&self) -> String {
        match self {
            Real::F32(bits) => format!("f32:{bits:08x}"),
            Real::F64(bits) => format!("f64:{bits:016x}"),
        }
    }
}

impl Value {
    /// Render the value bytes per §6.11-0001 (the text right of `<key> = `).
    pub fn render(&self) -> String {
        match self {
            Value::Str(s) => {
                debug_assert!(!s.contains('\n'), "§6.11-0001: a string value MUST NOT contain LF");
                s.clone()
            }
            Value::Int(n) => n.to_string(),
            Value::Array(elems) => format!("[{}]", elems.join(", ")),
            Value::Blob(bytes) => {
                let mut s = format!("{}:", bytes.len());
                for b in bytes {
                    s.push_str(&format!("{b:02x}"));
                }
                s
            }
            Value::Real(r) => r.render(),
        }
    }
}

/// One field line: `<key> = <value>` — the key, one space, `=` (`0x3D`), one
/// space, the value, then a single LF (§6.11-0001).
pub fn field_line(key: &str, value: &Value) -> String {
    format!("{} = {}\n", key, value.render())
}

// ---------------------------------------------------------------------------
// §6.11-0007 — op_dag serialization in KISS-Grammar canonical node order.
// ---------------------------------------------------------------------------

/// A Semantics op node as a tree, for the canonical serializer. `op_attrs` is the
/// per-node `key=value` OpAttrs list (empty when the op carries none).
#[derive(Debug, Clone)]
pub struct OpTree {
    pub op_name: String,
    pub op_attrs: Vec<(String, String)>,
    pub children: Vec<OpTree>,
}

impl OpTree {
    /// A leaf op node with no attrs (e.g. the §2.5 `add` primitive).
    pub fn leaf(op_name: &str) -> OpTree {
        OpTree { op_name: op_name.into(), op_attrs: vec![], children: vec![] }
    }
}

/// Render one `Source` node in the §6.11-0007 text form `Source{<tag>; <source_attrs>}`
/// (KISS-GRAMMAR-6.4-0013 tags): `const` is `dtype=<token>, bits=0x<HEX>` with the exact bit
/// pattern upper-case and zero-padded to `2 * ceil(width_bits / 8)` digits (most significant
/// byte first), `param` `index=<u32>`, `coord` and `extent` `axis=<u8>`, `reduced`
/// `stage=<u32>`, and `reduced_count` an empty list (elided, as for `Op`).
pub fn render_source_node(leaf: &crate::grammar::SourceLeaf) -> String {
    use crate::grammar::SourceLeaf as S;
    let (tag, attrs) = match leaf {
        S::Const { dtype, bits } => {
            let hex: String = bits.iter().rev().map(|b| format!("{b:02X}")).collect();
            ("const", format!("dtype={dtype}, bits=0x{hex}"))
        }
        S::Param(i) => ("param", format!("index={i}")),
        S::Coord(a) => ("coord", format!("axis={a}")),
        S::Reduced(s) => ("reduced", format!("stage={s}")),
        S::Extent(a) => ("extent", format!("axis={a}")),
        S::ReducedCount => ("reduced_count", String::new()),
    };
    format!("Source{{{tag}; {attrs}}}")
}

/// Serialize an op DAG as the §6.11-0007 array of nodes in **KISS-Grammar
/// canonical node order**: every child strictly earlier than its parent, so each
/// node's `child_edges` reference **strictly-earlier** indices and the **root
/// appears last**. This is a post-order walk that assigns each node its array
/// index only after its children, so a child's index is always `<` its parent's.
pub fn serialize_op_dag(root: &OpTree) -> String {
    let mut flat: Vec<String> = Vec::new();
    fn visit(node: &OpTree, flat: &mut Vec<String>) -> usize {
        // children FIRST, so each child index is strictly earlier than this node.
        let mut edges: Vec<usize> = Vec::with_capacity(node.children.len());
        for c in &node.children {
            edges.push(visit(c, flat));
        }
        let attrs = node
            .op_attrs
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join(", ");
        let edges_s = edges.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(", ");
        let idx = flat.len();
        flat.push(format!("Op{{{}; {}; [{}]}}", node.op_name, attrs, edges_s));
        idx
    }
    let _root_idx = visit(root, &mut flat);
    format!("[{}]", flat.join(", "))
}

// ---------------------------------------------------------------------------
// Section blocks and the whole document — §6.11-0002/-0004/-0005.
// ---------------------------------------------------------------------------

/// Render a section block: the pinned heading line `[section:<id>:<name>]` and a
/// LF, then one field line per `(key, value)` in the given (schema) order
/// (§6.11-0004/-0005). Fields are emitted in the exact order supplied — this is
/// the ordered spine that a nondeterministic (HashMap-backed) emitter fails.
pub fn render_block(id: u8, name: &str, fields: &[(&str, Value)]) -> Vec<u8> {
    let mut s = format!("[section:{id}:{name}]\n");
    for (k, v) in fields {
        s.push_str(&field_line(k, v));
    }
    s.into_bytes()
}

/// The largest document body a header may declare (§6.11-0003a): 2^24 = 16 MiB, the same value as the
/// Announce contract-response payload cap (KISS-ANNOUNCE-6.4-0014). A placeholder, revisable before any freeze.
pub const MAX_DOCUMENT_BODY_LEN: u64 = 1 << 24;

/// A whole contract document = pinned header line + body (the section blocks).
#[derive(Debug, Clone)]
pub struct Document {
    pub contract_kind: String,
    pub contract_version: String,
    pub body: Vec<u8>,
}

impl Document {
    /// Serialize to the §6.11-0002 document bytes: the header line
    /// `KISC <kind> <version> len=<N> crc32=<HHHHHHHH>\n` (magic `0x4B 0x49 0x53
    /// 0x43`, single-space separators, `<N>` = decimal body length, `<HHHHHHHH>` =
    /// 8 lowercase hex CRC-32 of the body, then a single LF) followed by the body.
    pub fn encode(&self) -> Vec<u8> {
        let n = self.body.len();
        let crc = crc32_ieee(&self.body);
        let header = format!(
            "KISC {} {} len={} crc32={:08x}\n",
            self.contract_kind, self.contract_version, n, crc
        );
        let mut out = header.into_bytes();
        out.extend_from_slice(&self.body);
        out
    }
}

// ---------------------------------------------------------------------------
// §6.0-0001 — the exact-byte-scoped projection (the `human_annotation` exclusion).
// ---------------------------------------------------------------------------

/// The pinned Semantics section heading line (§6.11-0004; section id 2).
const SEMANTICS_HEADING: &[u8] = b"[section:2:semantics]\n";

/// The pinned field-line prefix of the one field outside the exact-byte scope.
/// `<key>`, one space, `=`, one space (§6.11-0001) — matched at a line start, so
/// a *value* that merely mentions the key is never mistaken for the field.
const BLURB_LINE_PREFIX: &[u8] = b"human_annotation = ";

/// Project a contract **body** onto the bytes KISS-Conform may byte-compare: the
/// body verbatim, minus the Semantics `human_annotation` field line.
///
/// `human_annotation` is the sole optional Semantics field (§6.4-0001) and the
/// sole field the contract text places **outside** the exact-byte determinism
/// scope (§6.0-0001). A comparator that includes it calls two contracts with
/// identical machine-checkable content different because a human edited a
/// comment.
///
/// The projection is deliberately narrow in two ways, both load-bearing:
///
/// * It strips the field **only inside the Semantics block**. `human_annotation`
///   is defined only there; the same key in any other block is an *unknown
///   field*, which a reader MUST decline (§6.11-0005). Stripping it document-wide
///   would hide that decline behind this exclusion.
/// * It matches the pinned line form anchored at a line start, never a substring,
///   so an `op_dag` or blurb value containing the text `human_annotation` is
///   untouched.
///
/// Note this operates on the **body**, before the header line is derived. The
/// §6.11-0002 header carries `len=` and `crc32=` computed over the body, so a
/// blurb edit changes them; projecting first and deriving the header from the
/// projection is what keeps the excluded field from leaking back in through the
/// checksum.
pub fn exact_byte_scoped(body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(body.len());
    let mut in_semantics = false;
    for line in body.split_inclusive(|&b| b == b'\n') {
        if line.starts_with(b"[section:") {
            in_semantics = line == SEMANTICS_HEADING;
        } else if in_semantics && line.starts_with(BLURB_LINE_PREFIX) {
            continue; // outside the exact-byte scope (§6.0-0001, §6.4-0001)
        }
        out.extend_from_slice(line);
    }
    out
}

// ---------------------------------------------------------------------------
// §6.1 — transport reader, hard-reject discipline (typed decline, never panic).
// ---------------------------------------------------------------------------

/// A typed decline from the contract transport reader (§6.1 hard-reject). Never a
/// panic, abort, crash, hang, or out-of-bounds read (§6.1-0004).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContractDecline {
    /// The document does not begin with the pinned magic `KISC` (§6.11-0002).
    NoMagic,
    /// The header line is absent (no LF) or does not match the pinned form
    /// (§6.11-0002) — includes a CR (CRLF is not the LF-only convention).
    MalformedHeader,
    /// The `contract_kind` is not the recognized token `kiss-contract` (§6.1-0007).
    UnknownKind { got: String },
    /// The `contract_version` is not `8` (§6.1-0008).
    UnknownVersion { got: String },
    /// The declared body length does not equal the actual body byte count
    /// (§6.11-0003). Carries the declared length as a `u64` — it is never used to
    /// size an allocation before this check (§6.1-0004).
    BadLength { declared: u64, actual: usize },
    /// The declared CRC-32 does not match the body's computed CRC-32 (§6.11-0003).
    BadChecksum { declared: u32, computed: u32 },
    /// The body does not begin with the first pinned section heading
    /// `[section:1:identity]` — a headingless block MUST NOT be imported
    /// (§6.11-0004, §6.1-0002).
    Headingless,
    /// The Guarantees block has no `determinism_class` field (§6.8-0003).
    MissingGuaranteesClass,
    /// The `determinism_class` token is not a member of the canonical KISS-Ops
    /// §6.0-0001 enum — a re-forked/unknown class (§6.8-0003, KISS-OPS §7.4-0001).
    UnknownDeterminismClass { got: String },
}

impl ContractDecline {
    /// The STABLE wire spelling of this decline's CATEGORY — the token a foreign reader (§6.5,
    /// KISS-CONTRACT-8-0005) diffs against in `contract_vectors.json`. It MUST NOT be the Rust
    /// `Debug` form (`{:?}`): that couples the artifact's schema to internal identifiers and silently
    /// re-spells when a variant gains a field (`MalformedHeader` → `MalformedHeader { .. }`). The
    /// wire format of this artifact is a DECISION, pinned here and by `test_contract_decline_wire_tags`,
    /// not a side effect of the type. The match is wildcard-free on purpose: a new variant fails to
    /// compile until it is given a spelling. The payload (`got`/`declared`/`computed`) is
    /// impl-derivable and intentionally omitted — the interop contract is the category, and every
    /// decline vector is already keyed by its `name` and `doc_hex`.
    pub fn wire_tag(&self) -> &'static str {
        match self {
            ContractDecline::NoMagic => "no-magic",
            ContractDecline::MalformedHeader => "malformed-header",
            ContractDecline::UnknownKind { .. } => "unknown-kind",
            ContractDecline::UnknownVersion { .. } => "unknown-version",
            ContractDecline::BadLength { .. } => "bad-length",
            ContractDecline::BadChecksum { .. } => "bad-checksum",
            ContractDecline::Headingless => "headingless",
            ContractDecline::MissingGuaranteesClass => "missing-guarantees-class",
            ContractDecline::UnknownDeterminismClass { .. } => "unknown-determinism-class",
        }
    }
}

/// The header-line essentials a successful read yields (§6.11-0002/-0003).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractHeader {
    pub contract_kind: String,
    pub contract_version: String,
    pub body_len: usize,
    pub crc32: u32,
}

/// Read the transport framing of a contract document with the §6.1 hard-reject
/// discipline: validate magic, header line, kind, version, the self-declared
/// inner length, the CRC-32, and the first section heading — returning a typed
/// [`ContractDecline`] on any malformation and **never** panicking, reading out
/// of bounds, or allocating on an unchecked declared length (§6.1-0002/-0004).
///
/// This validates the *transport* framing only (the header + inner
/// length/checksum + presence of the first heading). Full seven-section schema
/// validation is §6.11-0004 / §6.2-0001, out of this function's scope.
pub fn read_document(doc: &[u8]) -> Result<ContractHeader, ContractDecline> {
    // (1) Magic. Bounds-checked: a short buffer never reads out of range.
    if doc.len() < 4 || &doc[0..4] != b"KISC" {
        return Err(ContractDecline::NoMagic);
    }
    // (2) Header line = bytes up to the first LF. Absent LF => malformed.
    let lf = match doc.iter().position(|&b| b == b'\n') {
        Some(i) => i,
        None => return Err(ContractDecline::MalformedHeader),
    };
    let header = &doc[..lf];
    // LF-only: a CR anywhere in the header (a CRLF emitter) is a malformed header.
    if header.contains(&b'\r') {
        return Err(ContractDecline::MalformedHeader);
    }
    let header_str = match std::str::from_utf8(header) {
        Ok(s) => s,
        Err(_) => return Err(ContractDecline::MalformedHeader),
    };
    // Pinned form: `KISC <kind> <version> len=<N> crc32=<H>` — five space-joined
    // fields, single-space separators.
    let parts: Vec<&str> = header_str.split(' ').collect();
    if parts.len() != 5 || parts[0] != "KISC" {
        return Err(ContractDecline::MalformedHeader);
    }
    // (3) Recognized kind (§6.1-0007).
    let kind = parts[1];
    if kind != "kiss-contract" {
        return Err(ContractDecline::UnknownKind { got: kind.to_string() });
    }
    // (4) Supported version (§6.1-0008).
    let version = parts[2];
    if version != "8" {
        return Err(ContractDecline::UnknownVersion { got: version.to_string() });
    }
    // (5) `len=<N>` — body byte count in canonical decimal (§6.11-0001).
    let declared_len: u64 = match parts[3].strip_prefix("len=").and_then(parse_canonical_u64) {
        Some(n) => n,
        None => return Err(ContractDecline::MalformedHeader),
    };
    // (6) `crc32=<HHHHHHHH>` — exactly 8 lowercase hex digits.
    let declared_crc: u32 = match parts[4].strip_prefix("crc32=").and_then(parse_crc_hex) {
        Some(c) => c,
        None => return Err(ContractDecline::MalformedHeader),
    };
    // Body = bytes after the header LF. This is a slice of the *actual* input; no
    // allocation is keyed on `declared_len`.
    let body = &doc[lf + 1..];
    // §6.1-0004: validate the declared length against the ACTUAL buffer BEFORE
    // any work keyed on it. A huge declared_len against a short buffer declines
    // here — it is never handed to `Vec::with_capacity`.
    // §6.11-0003a: a declared length above the cap is refused whatever the buffer holds.
    if declared_len > MAX_DOCUMENT_BODY_LEN || declared_len != body.len() as u64 {
        return Err(ContractDecline::BadLength { declared: declared_len, actual: body.len() });
    }
    // §6.11-0003: integrity. CRC is computed over the actual (now length-checked)
    // body only.
    let computed = crc32_ieee(body);
    if computed != declared_crc {
        return Err(ContractDecline::BadChecksum { declared: declared_crc, computed });
    }
    // §6.11-0004 / §6.1-0002: the body MUST begin under the first pinned heading;
    // a headingless block MUST NOT be silently imported.
    if !body.starts_with(b"[section:1:identity]\n") {
        return Err(ContractDecline::Headingless);
    }
    Ok(ContractHeader {
        contract_kind: kind.to_string(),
        contract_version: version.to_string(),
        body_len: body.len(),
        crc32: declared_crc,
    })
}

// ---------------------------------------------------------------------------
// §6.8-0003 / KISS-OPS §7.4-0001 — Guarantees `determinism_class` advertisement.
// ---------------------------------------------------------------------------

/// Read the Guarantees block's `determinism_class` from a contract `body` and map
/// the canonical KISS-Ops §6.0-0001 token to [`crate::DeterminismClass`]. Locates
/// the `[section:6:guarantees]` heading (§6.11-0004) and reads *that block's*
/// `determinism_class = <token>` field line (§6.8-0003) — scoped to the
/// Guarantees block specifically, since a full seven-section document also
/// carries a same-named field in Capabilities (§6.7-0004) earlier in the body.
/// An absent block/field or an off-enum token is a typed [`ContractDecline`] —
/// never a panic, never a re-forked class (KISS-OPS §7.4-0001).
pub fn parse_guarantees_class(body: &[u8]) -> Result<crate::DeterminismClass, ContractDecline> {
    let text = std::str::from_utf8(body).map_err(|_| ContractDecline::MalformedHeader)?;
    // Line-anchored scan of a line-structured format: the heading is matched as a
    // FULL LINE (`line == HEADING`), never a substring — so a heading string that
    // appeared inside a field value cannot false-open the block. Read this block's
    // field lines from the heading line up to the next `[section:` heading line
    // (or EOF); a same-named field in an earlier section (e.g. Capabilities
    // §6.7-0004) is outside the block and never seen.
    const HEADING: &str = "[section:6:guarantees]";
    let mut in_block = false;
    for line in text.lines() {
        if line == HEADING {
            in_block = true;
            continue;
        }
        if line.starts_with("[section:") {
            if in_block {
                break; // reached the next section; the Guarantees block ended
            }
            continue;
        }
        if in_block {
            if let Some(token) = line.strip_prefix("determinism_class = ") {
                // The canonical KISS-Ops §6.0-0001 enum, spelled verbatim
                // (KISS-CONTRACT §6.8-0003): `exact-byte`, `ULP/tolerance`,
                // `order-invariant/nondeterministic`.
                return match token {
                    "exact-byte" => Ok(crate::DeterminismClass::ExactByte),
                    "ULP/tolerance" => Ok(crate::DeterminismClass::UlpTolerance),
                    "order-invariant/nondeterministic" => Ok(crate::DeterminismClass::OrderInvariant),
                    other => Err(ContractDecline::UnknownDeterminismClass { got: other.to_string() }),
                };
            }
        }
    }
    Err(ContractDecline::MissingGuaranteesClass)
}

// ---------------------------------------------------------------------------
// Per-section field-schema readers (§6.5-0001 / §6.7-0001 / §6.9-0001).
//
// These sections' field-line schemas were verified only as PROSE (a spec-text test reads the
// clause and checks its field list) and no test ever built one of these blocks and parsed it —
// their byte form fell through because the golden rendered 3 of 7 blocks (#365; all 7 since #496). These readers add
// the missing production parse path (the established per-section shape, cf. parse_guarantees_class),
// and the byte tests exercise THESE, never a test-only parser.
// ---------------------------------------------------------------------------

/// A typed decline from validating a contract section's field schema. Never a panic. Deliberately
/// NOT part of the foreign-reader [`ContractDecline`] / `wire_tag` set — so `contract_vectors.json`
/// (#365) and its interop surface are untouched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SectionDecline {
    /// The block does not begin with `[section:<id>:<name>]`.
    BadHeading,
    /// A line that is not a `key = value` field line (§6.11-0001).
    MalformedLine(String),
    /// A required field is absent (§6.x-0001 "MUST carry exactly the fields …").
    MissingField(String),
    /// A field not in the section's schema (§6.x-0001 "exactly the fields …").
    UnknownField(String),
    /// The fields are present but not in the pinned §6.11-0005 order.
    WrongOrder,
    /// A field the section MUST NOT carry (an independent `target` in Interface §6.5-0001; a
    /// `count_unit`/`in_place`/`alignment_bytes` in Capabilities §6.5-0001; `audited_status` in
    /// Provenance §6.9-0001) — the section-specific misplacement each clause forbids.
    ForbiddenField(String),
    /// A field value outside its pinned spelling (`in_place` is `none` or `input:<k>`, §6.5-0009).
    BadFieldValue { field: &'static str, got: String },
    /// The block's bytes are not UTF-8 (§6.11-0001: a contract document is UTF-8 text).
    NotUtf8,
    /// A field key occurs more than once in the block (§6.x-0001: "exactly the fields", each once).
    DuplicateField(String),
}

impl SectionDecline {
    /// The stable kebab-case category tag a foreign reader matches in `contract_vectors.json`
    /// (`section_decline_vectors[].expect`): pinned per variant, never a Rust `Debug` string; the
    /// payload is intentionally omitted (as for [`ContractDecline::wire_tag`]).
    pub fn wire_tag(&self) -> &'static str {
        match self {
            SectionDecline::BadHeading => "bad-heading",
            SectionDecline::MalformedLine(_) => "malformed-line",
            SectionDecline::MissingField(_) => "missing-field",
            SectionDecline::UnknownField(_) => "unknown-field",
            SectionDecline::WrongOrder => "out-of-order",
            SectionDecline::ForbiddenField(_) => "forbidden-field",
            SectionDecline::BadFieldValue { .. } => "bad-field-value",
            SectionDecline::NotUtf8 => "not-utf8",
            SectionDecline::DuplicateField(_) => "duplicate-field",
        }
    }
}

/// The Interface `in_place` value (§6.5-0009): the output aliases no input, or the input operand `k` (0-based among
/// the INPUT operands in the canonical order, KISS-CLASSIFY §6.6-0014).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InPlace {
    None,
    Input(usize),
}

/// Read an `in_place` value: exactly `none` or `input:<k>`, `<k>` decimal with no leading zeros and no sign. Any other
/// spelling (`false`, `true`, empty, `input:`, `input:01`, `input:-1`) is a typed decline.
pub fn parse_in_place(value: &str) -> Result<InPlace, SectionDecline> {
    let bad = || SectionDecline::BadFieldValue { field: "in_place", got: value.to_string() };
    if value == "none" {
        return Ok(InPlace::None);
    }
    let k = value.strip_prefix("input:").ok_or_else(bad)?;
    let well_formed = !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()) && (k == "0" || !k.starts_with('0'));
    if !well_formed {
        return Err(bad());
    }
    k.parse::<usize>().map(InPlace::Input).map_err(|_| bad())
}

/// Whether an `in_place` value names an operand that exists: `input:<k>` needs `k < n_inputs`.
pub fn in_place_names_an_input(ip: InPlace, n_inputs: usize) -> bool {
    match ip {
        InPlace::None => true,
        InPlace::Input(k) => k < n_inputs,
    }
}

/// The Interface `count_unit` value (§6.5-0008): elements, or vectors of width `w >= 1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CountUnit {
    Elements,
    Vectors(u64),
}

/// Read a `count_unit` value: exactly `elements` or `vectors_x<w>`, `<w>` canonical decimal of at least 1 with no
/// delimiter. Any other spelling (`vectors_x0`, `vectors_x04`, `vectors_x`, `vectors_x_4`) is a typed decline.
pub fn parse_count_unit(value: &str) -> Result<CountUnit, SectionDecline> {
    let bad = || SectionDecline::BadFieldValue { field: "count_unit", got: value.to_string() };
    if value == "elements" {
        return Ok(CountUnit::Elements);
    }
    let w = value.strip_prefix("vectors_x").ok_or_else(bad)?;
    if w.is_empty() || !w.bytes().all(|b| b.is_ascii_digit()) || w.starts_with('0') {
        return Err(bad());
    }
    w.parse::<u64>().map(CountUnit::Vectors).map_err(|_| bad())
}

/// Validate a single section block's field lines against a pinned schema: exactly `expected` keys,
/// in that order, and none from `forbidden`. Line-anchored heading (a heading string inside a
/// field value cannot false-open the block); stops at the next `[section:` heading if a whole body
/// is passed. Shared by the per-section readers below.
fn parse_section_block(
    block: &[u8],
    id: u8,
    name: &str,
    expected: &[&str],
    optional: &[&str],
    forbidden: &[&str],
) -> Result<Vec<(String, String)>, SectionDecline> {
    let text = std::str::from_utf8(block).map_err(|_| SectionDecline::NotUtf8)?;
    // LF is the only line terminator (§6.11-0001): split on LF, never `lines()`, which would
    // silently strip a CR and accept a CRLF document.
    let mut lines = text.strip_suffix('\n').unwrap_or(text).split('\n');
    match lines.next() {
        Some(h) if h == format!("[section:{id}:{name}]") => {}
        _ => return Err(SectionDecline::BadHeading),
    }
    let mut fields: Vec<(String, String)> = Vec::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        if line.starts_with("[section:") {
            break; // next section — this block ended
        }
        match line.split_once(" = ") {
            Some((k, v)) if !line.contains('\r') => fields.push((k.to_string(), v.to_string())),
            _ => return Err(SectionDecline::MalformedLine(line.to_string())),
        }
    }
    // A MUST-NOT field is the section-specific misplacement (checked before "unknown" so it gets
    // its own decline), then any other out-of-schema key, then completeness, then order.
    for (k, _) in &fields {
        if forbidden.contains(&k.as_str()) {
            return Err(SectionDecline::ForbiddenField(k.clone()));
        }
        if !expected.contains(&k.as_str()) && !optional.contains(&k.as_str()) {
            return Err(SectionDecline::UnknownField(k.clone()));
        }
    }
    let keys: Vec<&str> = fields.iter().map(|(k, _)| k.as_str()).collect();
    if let Some(dup) = keys.iter().enumerate().find(|(i, k)| keys[..*i].contains(k)).map(|(_, k)| *k) {
        return Err(SectionDecline::DuplicateField(dup.to_string()));
    }
    for e in expected {
        if !keys.contains(e) {
            return Err(SectionDecline::MissingField((*e).to_string()));
        }
    }
    // An optional field (§6.11-0005) MAY be absent; when present it occupies its pinned
    // position, after every required field, in the schema's optional order.
    let mut want: Vec<&str> = expected.to_vec();
    want.extend(optional.iter().filter(|o| keys.contains(o)));
    if keys != want {
        return Err(SectionDecline::WrongOrder);
    }
    Ok(fields)
}

/// The Interface section's field schema (§6.5-0001), in the pinned §6.11-0005 order.
pub const INTERFACE_FIELDS: [&str; 7] = [
    "entry_point",
    "rank",
    "positional_signature",
    "launch_scalars",
    "count_unit",
    "in_place",
    "alignment_bytes",
];
/// The Interface section's optional trailing fields, pinned after `alignment_bytes`: `output_layouts`
/// (§6.5-0014), then `output_extents` (§6.5-0021).
pub const INTERFACE_OPTIONAL_FIELDS: [&str; 2] = ["output_layouts", "output_extents"];
/// The Capabilities section's field schema (§6.7-0001), in the pinned §6.11-0005 order.
pub const CAPABILITIES_FIELDS: [&str; 8] = [
    "accept_predicate",
    "supported_dtype_set",
    "awkward_layout_strategy",
    "in_place_eligible_variants",
    "index_width",
    "determinism_class",
    "precision_class",
    "cost",
];
/// The Capabilities section's optional trailing field (§6.7-0007), pinned after `cost`.
pub const CAPABILITIES_OPTIONAL_FIELDS: [&str; 1] = ["requires_co_resident_launch"];
/// The Guarantees section's optional trailing fields, pinned after `cost_provenance`:
/// `entry_exit_visibility` (§6.8-0014), then `accumulation_k` (§6.8-0015), then `numerics_assumptions`
/// (§6.8-0016).
pub const GUARANTEES_OPTIONAL_FIELDS: [&str; 3] = ["entry_exit_visibility", "accumulation_k", "numerics_assumptions"];
/// The canonical KISS-Ops determinism enum, as Capabilities spells it (§6.7-0004).
pub const DETERMINISM_CLASS_TOKENS: [&str; 3] =
    ["exact-byte", "ULP/tolerance", "order-invariant/nondeterministic"];
/// The two values of the Guarantees `cost_provenance` (§6.8-0006).
pub const COST_PROVENANCE_TOKENS: [&str; 2] = ["declared", "measured"];
/// The two values of `entry_exit_visibility` (§6.8-0014); an absent field means the first.
pub const ENTRY_EXIT_VISIBILITY_TOKENS: [&str; 2] = ["caller-ordered", "visible-at-exit"];
/// The Provenance section's field schema (§6.9-0001), in the pinned §6.11-0005 order.
pub const PROVENANCE_FIELDS: [&str; 5] = [
    "kernel_source",
    "revision_base",
    "revision_hash",
    "cost_provenance",
    "negotiation_metadata",
];

/// Read + validate an Interface section block (§6.5-0001). Forbids an independent `target` field
/// (the target is the Identity `target_capability`, §6.3-0007 / §6.5-0003).
pub fn parse_interface_block(block: &[u8]) -> Result<Vec<(String, String)>, SectionDecline> {
    let fields = parse_section_block(block, 3, "interface", &INTERFACE_FIELDS, &INTERFACE_OPTIONAL_FIELDS, &["target"])?;
    if let Some((_, v)) = fields.iter().find(|(k, _)| k == "in_place") {
        parse_in_place(v)?;
    }
    if let Some((_, v)) = fields.iter().find(|(k, _)| k == "count_unit") {
        parse_count_unit(v)?;
    }
    // §6.5-0021: `output_extents` is an array of `-` / `extents(...)` elements with `rank` expressions.
    if let Some((_, v)) = fields.iter().find(|(k, _)| k == "output_extents") {
        let rank = field(&fields, "rank").parse::<usize>().unwrap_or(usize::MAX);
        if !crate::wire_fields::output_extents_well_shaped(v, rank) {
            return Err(SectionDecline::BadFieldValue { field: "output_extents", got: v.clone() });
        }
    }
    Ok(fields)
}

/// Read + validate a Capabilities section block (§6.7-0001). Forbids the Interface-only fields
/// `count_unit` / `in_place` / `alignment_bytes` (§6.5-0001: they MUST NOT live in Capabilities).
pub fn parse_capabilities_block(block: &[u8]) -> Result<Vec<(String, String)>, SectionDecline> {
    let fields = parse_section_block(
        block,
        5,
        "capabilities",
        &CAPABILITIES_FIELDS,
        &CAPABILITIES_OPTIONAL_FIELDS,
        &["count_unit", "in_place", "alignment_bytes"],
    )?;
    // §6.7-0004: `determinism_class` is one of the canonical tokens, spelled verbatim.
    if let Some((_, v)) = fields.iter().find(|(k, _)| k == "determinism_class") {
        if !DETERMINISM_CLASS_TOKENS.contains(&v.as_str()) {
            return Err(SectionDecline::BadFieldValue { field: "determinism_class", got: v.clone() });
        }
    }
    // §6.7-0007: the optional `requires_co_resident_launch` is exactly `true` or `false`.
    if let Some((_, v)) = fields.iter().find(|(k, _)| k == "requires_co_resident_launch") {
        if v != "true" && v != "false" {
            return Err(SectionDecline::BadFieldValue { field: "requires_co_resident_launch", got: v.clone() });
        }
    }
    Ok(fields)
}

/// Read + validate a Provenance section block (§6.9-0001). Forbids `audited_status` (a derived
/// Guarantees field, §6.8-0001/-0008 — it MUST NOT live in Provenance).
pub fn parse_provenance_block(block: &[u8]) -> Result<Vec<(String, String)>, SectionDecline> {
    let fields = parse_section_block(block, 7, "provenance", &PROVENANCE_FIELDS, &[], &["audited_status"])?;
    // §6.9-0009 (board 677 item 887 "a"): `revision_base` is the four-field array, never a bare string.
    if let Some((_, v)) = fields.iter().find(|(k, _)| k == "revision_base") {
        if crate::bundle_envelope::RevisionBase::parse(v).is_none() {
            return Err(SectionDecline::BadFieldValue { field: "revision_base", got: v.clone() });
        }
    }
    Ok(fields)
}

// ---------------------------------------------------------------------------
// Record consistency — the cross-section equalities of a live contract record.
// ---------------------------------------------------------------------------

/// The Identity section's field schema (§6.3-0001), in the pinned §6.11-0005 order.
pub const IDENTITY_FIELDS: [&str; 7] = [
    "contract_kind",
    "contract_version",
    "kernel_name",
    "revision_hash",
    "accept_predicate",
    "op_identity",
    "target_capability",
];
/// The Guarantees section's field schema (§6.8-0001), in the pinned §6.11-0005 order.
pub const GUARANTEES_FIELDS: [&str; 8] = [
    "reference_function",
    "per_backend_ulp_tiers",
    "determinism_class",
    "math_fidelity",
    "accumulation_type",
    "bit_stability",
    "audited_status",
    "cost_provenance",
];

/// The Semantics section's required fields (§6.4-0001), in the pinned §6.11-0005 order.
pub const SEMANTICS_FIELDS: [&str; 2] = ["semantics_kind", "op_dag"];
/// The Semantics section's optional trailing field (§6.4-0001), pinned last.
pub const SEMANTICS_OPTIONAL_FIELDS: [&str; 2] = ["lift_residue", "human_annotation"];

/// Read + validate a Semantics section block (§6.4-0001): `{semantics_kind, op_dag, human_annotation?}`.
pub fn parse_semantics_block(block: &[u8]) -> Result<Vec<(String, String)>, SectionDecline> {
    let fields = parse_section_block(block, 2, "semantics", &SEMANTICS_FIELDS, &SEMANTICS_OPTIONAL_FIELDS, &[])?;
    // §6.4-0012: `lift_residue` is present iff `semantics_kind = declared-op-tag`, and reads as residue entries.
    let tagged = field(&fields, "semantics_kind") == "declared-op-tag";
    match fields.iter().find(|(k, _)| k == "lift_residue") {
        Some((_, v)) if !tagged || crate::lift_residue::parse_lift_residue(v).is_err() => {
            return Err(SectionDecline::BadFieldValue { field: "lift_residue", got: v.clone() });
        }
        None if tagged => return Err(SectionDecline::MissingField("lift_residue".into())),
        _ => {}
    }
    Ok(fields)
}

/// Read + validate an Identity section block (§6.3-0001).
pub fn parse_identity_block(block: &[u8]) -> Result<Vec<(String, String)>, SectionDecline> {
    parse_section_block(block, 1, "identity", &IDENTITY_FIELDS, &[], &[])
}

/// §6.8-0004/-0004a: `math_fidelity` is a KISS-Ops MathFidelity declaration, never a dtype.
fn check_math_fidelity(fields: &[(String, String)]) -> Result<(), SectionDecline> {
    let value = field(fields, "math_fidelity");
    match crate::fidelity::parse_math_fidelity(value) {
        Ok(_) => Ok(()),
        Err(_) => Err(SectionDecline::BadFieldValue { field: "math_fidelity", got: value.to_string() }),
    }
}

/// Read + validate a Guarantees section block (§6.8-0001).
pub fn parse_guarantees_block(block: &[u8]) -> Result<Vec<(String, String)>, SectionDecline> {
    let fields = parse_section_block(block, 6, "guarantees", &GUARANTEES_FIELDS, &GUARANTEES_OPTIONAL_FIELDS, &[])?;
    check_math_fidelity(&fields)?;
    // §6.8-0006: `cost_provenance` is one of the two pinned tokens.
    if let Some((_, v)) = fields.iter().find(|(k, _)| k == "cost_provenance") {
        if !COST_PROVENANCE_TOKENS.contains(&v.as_str()) {
            return Err(SectionDecline::BadFieldValue { field: "cost_provenance", got: v.clone() });
        }
    }
    // §6.8-0014: the optional `entry_exit_visibility` is one of the two pinned tokens.
    if let Some((_, v)) = fields.iter().find(|(k, _)| k == "entry_exit_visibility") {
        if !ENTRY_EXIT_VISIBILITY_TOKENS.contains(&v.as_str()) {
            return Err(SectionDecline::BadFieldValue { field: "entry_exit_visibility", got: v.clone() });
        }
    }
    // §6.8-0015: the optional `accumulation_k` is an ascending array of `<S>/<A>{k=<real>}`.
    if let Some((_, v)) = fields.iter().find(|(k, _)| k == "accumulation_k") {
        if crate::wire_fields::parse_accumulation_k(v).is_err() {
            return Err(SectionDecline::BadFieldValue { field: "accumulation_k", got: v.clone() });
        }
    }
    // §6.8-0016: the optional `numerics_assumptions` is a closed-set ascending array.
    if let Some((_, v)) = fields.iter().find(|(k, _)| k == "numerics_assumptions") {
        if crate::wire_fields::parse_numerics_assumptions(v, field(&fields, "math_fidelity")).is_err() {
            return Err(SectionDecline::BadFieldValue { field: "numerics_assumptions", got: v.clone() });
        }
    }
    Ok(fields)
}

/// A typed decline from [`check_record_consistency`]. Never a panic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordDecline {
    /// The transport framing was malformed.
    Framing(ContractDecline),
    /// A section the check needs is absent from the body.
    MissingSection(&'static str),
    /// A section's field schema was violated.
    Section { section: &'static str, decline: SectionDecline },
    /// An Identity `contract_kind` / `contract_version` disagrees with the transport header (§6.3-0009).
    IdentityHeaderMismatch { field: &'static str, identity: String, header: String },
    /// The Capabilities `accept_predicate` differs from the Identity one (§6.7-0002).
    AcceptPredicateMismatch { identity: String, capabilities: String },
    /// The Capabilities `determinism_class` differs from the Guarantees one (§6.7-0004).
    DeterminismClassMismatch { guarantees: String, capabilities: String },
    /// The Provenance `revision_hash` differs from the Identity one (§6.9-0003).
    RevisionHashMismatch { identity: String, provenance: String },
    /// The Provenance `cost_provenance` differs from the Guarantees one (§6.9-0006).
    CostProvenanceMismatch { guarantees: String, provenance: String },
    /// An accumulator-keyed cell (§6.8-0012) whose Guarantees carries no `accumulation_k` (§6.8-0015).
    AccumulationKMissing { accept_predicate: String },
}

fn field<'a>(fields: &'a [(String, String)], key: &str) -> &'a str {
    // parse_section_block guarantees every schema key is present exactly once.
    fields.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str()).unwrap_or("")
}

/// The block of the section with heading `[section:<id>:<name>]`, up to the next heading.
pub(crate) fn section_block<'a>(body: &'a [u8], id: u8, name: &str) -> Option<&'a [u8]> {
    let heading = format!("[section:{id}:{name}]\n").into_bytes();
    let mut start = None;
    let mut off = 0;
    for line in body.split_inclusive(|&b| b == b'\n') {
        if let Some(s) = start {
            if line.starts_with(b"[section:") {
                return Some(&body[s..off]);
            }
        } else if line == heading.as_slice() {
            start = Some(off);
        }
        off += line.len();
    }
    start.map(|s| &body[s..])
}

/// §6.7-0004: the Capabilities `determinism_class` equals the Guarantees one.
fn check_determinism_class(
    guarantees: &[(String, String)],
    capabilities: &[(String, String)],
) -> Result<(), RecordDecline> {
    let (a, b) = (field(guarantees, "determinism_class"), field(capabilities, "determinism_class"));
    if a != b {
        return Err(RecordDecline::DeterminismClassMismatch { guarantees: a.into(), capabilities: b.into() });
    }
    Ok(())
}

/// Check the cross-section equalities a live contract record must satisfy, after the §6.1
/// transport framing has read cleanly: the Identity `contract_kind`/`contract_version` equal the
/// header's (§6.3-0009); the Capabilities `accept_predicate` equals the Identity one (§6.7-0002);
/// the Capabilities `determinism_class` equals the Guarantees one (§6.7-0004);
/// the Provenance `revision_hash` equals the Identity one (§6.9-0003); the Provenance
/// `cost_provenance` equals the Guarantees one (§6.9-0006). Values are compared as their
/// serialized text, byte for byte. A typed decline on the first disagreement; never a panic.
pub fn check_record_consistency(doc: &[u8]) -> Result<(), RecordDecline> {
    let header = read_document(doc).map_err(RecordDecline::Framing)?;
    // read_document succeeded, so the header line ends in an LF and the body follows it.
    let lf = doc.iter().position(|&b| b == b'\n').unwrap_or(0);
    let body = &doc[lf + 1..];
    let get = |id: u8, name: &'static str| section_block(body, id, name).ok_or(RecordDecline::MissingSection(name));
    let wrap = |section: &'static str| move |decline| RecordDecline::Section { section, decline };

    let identity = parse_identity_block(get(1, "identity")?).map_err(wrap("identity"))?;
    let guarantees = parse_guarantees_block(get(6, "guarantees")?).map_err(wrap("guarantees"))?;
    let capabilities = parse_capabilities_block(get(5, "capabilities")?).map_err(wrap("capabilities"))?;
    let provenance = parse_provenance_block(get(7, "provenance")?).map_err(wrap("provenance"))?;

    for (key, header_value) in [
        ("contract_kind", header.contract_kind.as_str()),
        ("contract_version", header.contract_version.as_str()),
    ] {
        let id_value = field(&identity, key);
        if id_value != header_value {
            return Err(RecordDecline::IdentityHeaderMismatch {
                field: if key == "contract_kind" { "contract_kind" } else { "contract_version" },
                identity: id_value.to_string(),
                header: header_value.to_string(),
            });
        }
    }
    let (a, b) = (field(&identity, "accept_predicate"), field(&capabilities, "accept_predicate"));
    if a != b {
        return Err(RecordDecline::AcceptPredicateMismatch { identity: a.into(), capabilities: b.into() });
    }
    check_determinism_class(&guarantees, &capabilities)?;
    // §6.8-0015: `accumulation_k` absent on an accumulator-keyed cell is a typed decline.
    if crate::wire_fields::accumulator_keyed_by_key(a) && !guarantees.iter().any(|(k, _)| k == "accumulation_k") {
        return Err(RecordDecline::AccumulationKMissing { accept_predicate: a.to_string() });
    }
    let (a, b) = (field(&identity, "revision_hash"), field(&provenance, "revision_hash"));
    if a != b {
        return Err(RecordDecline::RevisionHashMismatch { identity: a.into(), provenance: b.into() });
    }
    let (a, b) = (field(&guarantees, "cost_provenance"), field(&provenance, "cost_provenance"));
    if a != b {
        return Err(RecordDecline::CostProvenanceMismatch { guarantees: a.into(), provenance: b.into() });
    }
    Ok(())
}

/// Parse an unsigned number in the §6.11-0001 canonical decimal form: `0`, or a
/// non-zero digit followed by digits. A leading zero or a `+` is refused.
pub(crate) fn parse_canonical_u64(s: &str) -> Option<u64> {
    let digits = !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if digits && (s == "0" || !s.starts_with('0')) {
        s.parse().ok()
    } else {
        None
    }
}

/// Parse exactly 8 lowercase-hex digits into a `u32` (the `crc32=` field form).
fn parse_crc_hex(s: &str) -> Option<u32> {
    if s.len() == 8 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        u32::from_str_radix(s, 16).ok()
    } else {
        None
    }
}
// ---------------------------------------------------------------------------
// §6.8-0008/-0009/-0010 — the `audited_status` DERIVATION.
// ---------------------------------------------------------------------------

/// A per-backend **accuracy tier** (§6.8-0002): a tagged quantity carrying at
/// least one of `{max_ulp, max_relative, max_absolute}` against a named
/// reference. A tier carrying none of the three declares no bound.
///
/// The `correctly-rounded` and `bit-reproducible` precision classes are carried
/// here as `max_ulp = 0`, which is the §6.7-0005 (KISS-OPS-6.8-0009) precision-class↔tier
/// correspondence ("MUST map to tier 0"), not a separate representation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DeclaredAccuracyTier {
    pub max_ulp: Option<u32>,
    /// Bit pattern of the declared relative bound, if any (§6.11-0010 real form).
    pub max_relative: Option<Real>,
    /// Bit pattern of the declared absolute bound, if any.
    pub max_absolute: Option<Real>,
}

impl DeclaredAccuracyTier {
    /// The §6.8-0008 tier kind (the input of the precision-class derivation).
    pub fn kind(&self) -> crate::accuracy::TierKind {
        crate::accuracy::TierKind::of(
            self.max_ulp.map(f64::from),
            self.max_relative.is_some() || self.max_absolute.is_some(),
        )
    }

    /// A tier declares a bound iff it carries at least one of the three tagged
    /// quantities (§6.8-0002).
    pub fn is_bounded(&self) -> bool {
        self.max_ulp.is_some() || self.max_relative.is_some() || self.max_absolute.is_some()
    }
}

/// Why a Guarantees accuracy-tier entry is not a tier (§6.8-0002, board 677 item 889 "a").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TierDecline {
    /// Not of the form `<target>{<quantity>[,<quantity>...]}`.
    MalformedEntry,
    /// The braces carry no quantity (`cuda:sm89{}`): an entry with none of the three is not a tier.
    NoQuantity,
    /// A quantity name outside `{max_ulp, max_relative, max_absolute}`.
    UnknownQuantity(String),
    /// A quantity written twice, or out of the pinned order `max_ulp`, `max_relative`, `max_absolute`.
    OutOfOrderOrDuplicate(String),
    /// A quantity value that is not its pinned form: `max_ulp` is a canonical decimal (§6.11-0001), the
    /// other two a real (§6.11-0010). An empty value, `abc` and `007` are each this.
    BadQuantityValue(String),
}

/// Parse one `per_backend_ulp_tiers` element, `<target>{max_ulp=<n>,max_relative=<real>,max_absolute=<real>}`
/// with each quantity optional but at least one present, in that order, at most once (§6.8-0002). An
/// entry with no quantity is **rejected**, never read as an absent tier.
pub fn parse_tier_entry(entry: &str) -> Result<(String, DeclaredAccuracyTier), TierDecline> {
    let open = entry.find('{').ok_or(TierDecline::MalformedEntry)?;
    let body = entry[open + 1..].strip_suffix('}').ok_or(TierDecline::MalformedEntry)?;
    let target = &entry[..open];
    if target.is_empty() || body.contains('{') || body.contains('}') {
        return Err(TierDecline::MalformedEntry);
    }
    if body.is_empty() {
        return Err(TierDecline::NoQuantity);
    }
    const ORDER: [&str; 3] = ["max_ulp", "max_relative", "max_absolute"];
    let mut tier = DeclaredAccuracyTier::default();
    let mut last = None::<usize>;
    for q in body.split(',') {
        let (name, value) = q.split_once('=').ok_or(TierDecline::MalformedEntry)?;
        let idx = ORDER.iter().position(|n| *n == name).ok_or_else(|| TierDecline::UnknownQuantity(name.to_string()))?;
        if last.is_some_and(|l| idx <= l) {
            return Err(TierDecline::OutOfOrderOrDuplicate(name.to_string()));
        }
        last = Some(idx);
        let bad = || TierDecline::BadQuantityValue(name.to_string());
        match idx {
            0 => tier.max_ulp = Some(parse_canonical_u64(value).and_then(|n| u32::try_from(n).ok()).ok_or_else(bad)?),
            1 => tier.max_relative = Some(Real::parse(value).ok_or_else(bad)?),
            _ => tier.max_absolute = Some(Real::parse(value).ok_or_else(bad)?),
        }
    }
    Ok((target.to_string(), tier))
}

/// The `audited_status` value set. §6.8-0010 forbids producing a value neither
/// §6.8-0009 nor §6.8-0010 yields, so the derivation is TOTAL over exactly these
/// two — there is no third variant and no "unknown".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditedStatus {
    Audited,
    Unaudited,
}

/// The Guarantees `bit_stability` field (KISS-CONTRACT-6.8-0005 / 6.8-0013): the kernel's
/// **reproducibility scope**, an axis orthogonal to the determinism class. The closed set is
/// `{portable, same-hardware, none}`, spelled verbatim on the wire; the former two-value
/// `bit-stable` / `bit-unstable` spelling is withdrawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BitStability {
    /// Bit-identical on any compatible hardware.
    Portable,
    /// Bit-identical on the same hardware; MAY differ across hardware.
    SameHardware,
    /// Run-to-run variation is possible.
    None,
}

impl BitStability {
    /// The wire spelling (§6.8-0013).
    pub fn token(self) -> &'static str {
        match self {
            BitStability::Portable => "portable",
            BitStability::SameHardware => "same-hardware",
            BitStability::None => "none",
        }
    }

    /// Parse the wire spelling; anything outside the closed set (including the withdrawn
    /// `bit-stable` / `bit-unstable`) is `None` (the Option), i.e. rejected.
    pub fn from_token(t: &str) -> Option<BitStability> {
        match t {
            "portable" => Some(BitStability::Portable),
            "same-hardware" => Some(BitStability::SameHardware),
            "none" => Some(BitStability::None),
            _ => None,
        }
    }

    /// §6.8-0013 consistency with the determinism class: `exact-byte` and `ULP/tolerance`
    /// may carry any value (a claim, subject to verification); `order-invariant/
    /// nondeterministic` is capped at `same-hardware` / `none` (never `portable`).
    pub fn consistent_with(self, class: crate::DeterminismClass) -> bool {
        !(self == BitStability::Portable && class == crate::DeterminismClass::OrderInvariant)
    }
}

/// The Guarantees fields the derivation reads, plus the one field it MUST NOT
/// read. `bit_stability` is present deliberately: §6.8-0009 forbids the rule
/// setting it (that field is owned by §6.8-0005), and a rule that cannot see the
/// field cannot be shown not to use it.
#[derive(Debug, Clone)]
pub struct Guarantees {
    /// The NAMED KISS-Ops function precision is measured against (§6.8-0002).
    /// `None` — or a name that is empty/whitespace — is "no reference named".
    pub reference_function: Option<String>,
    /// Per target backend, the declared accuracy tier (§6.8-0002). Empty means
    /// no tier is declared for any backend.
    pub per_backend_ulp_tiers: Vec<(String, DeclaredAccuracyTier)>,
    pub determinism_class: crate::DeterminismClass,
    /// Owned by §6.8-0005. The derivation MAY read it — §6.8-0005 says it does —
    /// but MUST NOT set it, which the shared borrow below makes structural.
    pub bit_stability: BitStability,
}

impl Guarantees {
    /// The `precision_class` these Guarantees DERIVE (KISS-OPS-6.8-0008): the loosest declared
    /// tier kind crossed with `bit_stability`. The Capabilities field is a label over this,
    /// never an authored fact (KISS-CONTRACT-6.7-0005).
    pub fn derived_precision_class(&self) -> crate::accuracy::PrecisionClass {
        crate::accuracy::derive_precision_class(
            self.per_backend_ulp_tiers.iter().map(|(_, t)| t.kind()),
            self.bit_stability,
        )
    }


    /// Whether the Guarantees declare a **bounded precision against a named
    /// reference function** — the single predicate §6.8-0009 and §6.8-0010
    /// partition on.
    fn declares_bounded_precision(&self) -> bool {
        let named = self
            .reference_function
            .as_deref()
            .is_some_and(|r| !r.trim().is_empty());
        named && self.per_backend_ulp_tiers.iter().any(|(_, t)| t.is_bounded())
    }
}

/// Why a declared Capabilities `precision_class` is refused (KISS-CONTRACT-6.7-0005).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrecisionClassDecline {
    /// The spelling is outside the closed KISS-OPS-6.8-0007 set (e.g. the withdrawn `bit-reproducible`).
    NotInClosedSet(String),
    /// A member of the set, but not the label the Guarantees derive (KISS-OPS-6.8-0008).
    ContradictsGuarantees { declared: crate::accuracy::PrecisionClass, derived: crate::accuracy::PrecisionClass },
}

/// KISS-CONTRACT-6.7-0005: accept a declared `precision_class` only if it is a member of the
/// closed set and equals the label the Guarantees derive.
pub fn verify_precision_class(g: &Guarantees, declared: &str) -> Result<(), PrecisionClassDecline> {
    let class = crate::accuracy::PrecisionClass::from_token(declared)
        .ok_or_else(|| PrecisionClassDecline::NotInClosedSet(declared.to_string()))?;
    let derived = g.derived_precision_class();
    if class == derived {
        Ok(())
    } else {
        Err(PrecisionClassDecline::ContradictsGuarantees { declared: class, derived })
    }
}

/// Derive `audited_status` from the Guarantees (§6.8-0008): `audited` when the
/// Guarantees declare a bounded precision against a named `reference_function`
/// (§6.8-0009), `unaudited` when they do not (§6.8-0010).
///
/// The determinism class does **not** gate the result. §6.8-0009 says the
/// `audited` arm **includes** an `order-invariant/nondeterministic` kernel whose
/// nondeterminism is declared against a named reference under a stated tolerance
/// — so "nondeterministic therefore unaudited" is the wrong rule, not a
/// conservative one.
///
/// `bit_stability` is owned by §6.8-0005, which states that this derivation takes
/// no input from that field and MUST NOT **set** it. Taking `&Guarantees` makes the
/// no-write half structural; the no-input half is asserted in
/// `test_contract_audited_derivation_rule`.
pub fn derive_audited_status(g: &Guarantees) -> AuditedStatus {
    if g.declares_bounded_precision() {
        AuditedStatus::Audited
    } else {
        AuditedStatus::Unaudited
    }
}

/// A declared `audited_status` that disagrees with the value the rule derives —
/// i.e. an authored constant (§6.8-0008).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuditedStatusMismatch {
    pub declared: AuditedStatus,
    pub derived: AuditedStatus,
}

/// The KISS-Conform check (§6.13-0021): a contract's **declared**
/// `audited_status` MUST equal the value derived from its own Guarantees.
/// A mismatch is the observable signature of a hardcoded field.
pub fn verify_audited_status(
    declared: AuditedStatus,
    g: &Guarantees,
) -> Result<(), AuditedStatusMismatch> {
    let derived = derive_audited_status(g);
    if declared == derived {
        Ok(())
    } else {
        Err(AuditedStatusMismatch { declared, derived })
    }
}
// ---------------------------------------------------------------------------
// §6.2-0005 / §6.1-0004 — the malformed-contract NEGATIVE VECTOR set.
// ---------------------------------------------------------------------------

/// One negative vector: a document malformed in exactly **one** way, paired with
/// the **exact** typed decline a reader must return for it.
///
/// The pairing is the point. A vector that only demands "some error" cannot tell
/// a reader that classified the fault correctly from one that declined for an
/// unrelated reason, so a decline taxonomy checked that way is untested — the
/// codes are free to drift into each other and every assertion still passes.
pub struct NegativeVector {
    /// What is wrong with this document.
    pub name: &'static str,
    /// The malformed bytes, as they would arrive over the transport.
    pub doc: Vec<u8>,
    /// The one decline a conforming reader MUST return. Not "an error".
    pub expect: ContractDecline,
}

/// The body of the positive control: one well-formed Identity block.
fn well_formed_body() -> Vec<u8> {
    render_block(
        1,
        "identity",
        &[
            ("contract_kind", Value::Str("kiss-contract".into())),
            ("contract_version", Value::Str("8".into())),
        ],
    )
}

/// A well-formed minimal contract document — the **positive control** the
/// negative vectors are corruptions of. A corpus in which everything declines
/// proves nothing, so this must read cleanly.
pub fn well_formed_document() -> Vec<u8> {
    let body = well_formed_body();
    Document {
        contract_kind: "kiss-contract".into(),
        contract_version: "8".into(),
        body,
    }
    .encode()
}

// --- Contract Appendix C golden document (§2.5 strided `add`), PROMOTED from the test crate (#349).
//     The golden document must be generated by the LIBRARY, not a test helper: its authority belongs
//     to the codec, not conformance/tests (§6.5-0002 — the eval_minmax/#354 shape). contract_framing.rs
//     now calls these, so the test and the emitted artifact provably share ONE builder. Appendix C
//     SHOWS three of the document's seven blocks (header line + Identity + Semantics); these render
//     all seven. Builders for blocks 3-7 landed in #496; `appendix_c_body` renders them in order.

/// Appendix C Identity block (heading id 1) as transcribed text, for asserting the codec's rendering
/// against the appendix (§6.11-0004/-0005; fields in §6.3-0001 order; `revision_hash` as `<n>:<hex>`).
pub const APPENDIX_C_IDENTITY_GOLDEN: &str = "\
[section:1:identity]
contract_kind = kiss-contract
contract_version = 8
kernel_name = add_f32_strided_sm89
revision_hash = 4:deadbeef
accept_predicate = sk8|ew2|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;st/00/v1/d16/f/f32;co/00/v4/d16/f/f32|-
op_identity = add
target_capability = cuda:sm89
";

/// The Appendix C Identity block, rendered from field data in §6.3-0001 order via `render_block`.
pub fn appendix_c_identity_block() -> Vec<u8> {
    render_block(
        1,
        "identity",
        &[
            ("contract_kind", Value::Str("kiss-contract".into())),
            ("contract_version", Value::Str("8".into())),
            ("kernel_name", Value::Str("add_f32_strided_sm89".into())),
            ("revision_hash", Value::Blob(vec![0xde, 0xad, 0xbe, 0xef])),
            ("accept_predicate", Value::Str("sk8|ew2|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;st/00/v1/d16/f/f32;co/00/v4/d16/f/f32|-".into())),
            ("op_identity", Value::Str("add".into())),
            ("target_capability", Value::Str("cuda:sm89".into())),
        ],
    )
}

/// Appendix C Semantics block (heading id 2) as transcribed text, for asserting the codec's
/// rendering against the appendix (§6.11-0004/-0007): a one-node `machine-checkable-IR` DAG whose
/// `op_dag` is `[Op{add; ; []}]`.
pub const APPENDIX_C_SEMANTICS_GOLDEN: &str = "\
[section:2:semantics]
semantics_kind = machine-checkable-IR
op_dag = [Op{add; ; []}]
";

/// The Appendix C Semantics block (heading id 2); `op_dag` rendered by the canonical serializer.
pub fn appendix_c_semantics_block() -> Vec<u8> {
    render_block(
        2,
        "semantics",
        &[
            ("semantics_kind", Value::Str("machine-checkable-IR".into())),
            ("op_dag", Value::Str(serialize_op_dag(&OpTree::leaf("add")))),
        ],
    )
}

/// The Appendix C Interface block (heading id 3), fields in KISS-CONTRACT-6.5-0001 order.
///
/// Values promoted from the #495 byte-form fixture in `contract_section_schemas.rs` rather than
/// re-authored: that test BYTE-PINS this exact block, so a second set of canonical values here
/// would make two goldens for one section, and the disagreement would surface as a test failure
/// whose cause is "which one is canonical" rather than a defect.
pub fn appendix_c_interface_block() -> Vec<u8> {
    render_block(
        3,
        "interface",
        &[
            ("entry_point", Value::Str("k".into())),
            ("rank", Value::Str("2".into())),
            ("positional_signature", Value::Str("[]".into())),
            ("launch_scalars", Value::Str("[]".into())),
            ("count_unit", Value::Str("elements".into())),
            ("in_place", Value::Str("none".into())),
            ("alignment_bytes", Value::Str("1".into())),
        ],
    )
}

/// The Appendix C Dispatch block (heading id 4) - the §6.6-0007 carried sentinel.
///
/// THE SECTION IS PRESENT AND ITS CONTENT IS THE SENTINEL. §6.6-0007 states this in the sentence
/// written to prevent the opposite reading: "The Dispatch section is still present - §6.11-0004
/// requires all seven section blocks - so it is the section's content that is the sentinel, never
/// the section that is absent."
///
/// THE SENTINEL IS FORCED HERE, NOT PREFERRED. §6.6-0005 requires the geometry derivations to
/// reference exactly the launch scalars declared in the Interface `positional_signature`, and this
/// document's Interface block declares `positional_signature = []` and `launch_scalars = []`. A
/// five-field geometry block would have no launch scalars to reference, so rendering the
/// `Declared` alternative would require re-authoring the Interface values that #495 byte-pins.
///
/// AND THE COST IS STATED RATHER THAN LEFT TO BE DISCOVERED: a foreign reader reproducing this
/// golden never exercises the five-field geometry path, the more complex of the two §6.6-0001
/// alternatives. The golden covers the alternative this contract actually has.
pub fn appendix_c_dispatch_block() -> Vec<u8> {
    render_block(4, "dispatch", &[("dispatch_model", Value::Str("geometry-agnostic".into()))])
}

/// The Appendix C Capabilities block (heading id 5), fields in KISS-CONTRACT-6.7-0001 order.
/// Values promoted from the #495 byte-form fixture, for the reason on the Interface block.
pub fn appendix_c_capabilities_block() -> Vec<u8> {
    render_block(
        5,
        "capabilities",
        &[
            ("accept_predicate", Value::Str("sk8|ew2|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;st/00/v1/d16/f/f32;co/00/v4/d16/f/f32|-".into())),
            ("supported_dtype_set", Value::Str("[f32]".into())),
            ("awkward_layout_strategy", Value::Str("decline".into())),
            ("in_place_eligible_variants", Value::Str("[]".into())),
            ("index_width", Value::Str("ix32".into())),
            ("determinism_class", Value::Str("exact-byte".into())),
            ("precision_class", Value::Str(appendix_c_guarantees_inputs().derived_precision_class().token().into())),
            ("cost", Value::Str("1".into())),
        ],
    )
}

/// The Guarantees inputs this document declares - the derivation's subject (§6.8-0008).
///
/// Split out so `audited_status` is DERIVED from these rather than sitting beside them as a ninth
/// authored string. §6.8-0008: an implementation MUST NOT hardcode `audited_status` independently
/// of the Guarantees fields it is derived from.
pub fn appendix_c_guarantees_inputs() -> Guarantees {
    Guarantees {
        reference_function: Some("add".into()),
        per_backend_ulp_tiers: vec![(
            "cuda:sm89".into(),
            // §6.7-0005 (KISS-OPS-6.8-0009): a `strict` precision class maps to tier 0, carried as `max_ulp = 0` -
            // not a separate representation. Consistent with `determinism_class = exact-byte`.
            DeclaredAccuracyTier { max_ulp: Some(0), ..DeclaredAccuracyTier::default() },
        )],
        determinism_class: crate::DeterminismClass::ExactByte,
        bit_stability: BitStability::Portable,
    }
}

/// The Appendix C Guarantees block (heading id 6), fields in KISS-CONTRACT-6.8-0001 order.
///
/// `audited_status` IS COMPUTED, NOT WRITTEN. It calls `derive_audited_status` over
/// [`appendix_c_guarantees_inputs`], so the golden cannot drift from the §6.8-0009/-0010
/// derivation: change the reference function or the tier and this byte changes with it. An
/// authored constant would satisfy the field list and violate §6.8-0008 silently, and no schema
/// check could tell the two apart.
///
/// `math_fidelity` IS THE WIRE FIELD NAME FROM `contract_version` 3 (§6.8-0001). #478 renamed the
/// KISS-Ops ATTRIBUTE `MathPrecision` to `MathFidelity`; the KISS-Contract Guarantees wire field
/// kept `math_precision` until the §8-0002 wire change filed as #477 landed with `contract_version`
/// 3. Its value is the MathFidelity attribute (§6.8-0004), so the golden carries `bit-stable` — at
/// `contract_version` 2 the golden carried the dtype token `f32` there, which §6.8-0004 forbids.
///
/// `cost_provenance` MUST EQUAL the Provenance block's (§6.8-0007 / §6.9-0006), which is why both
/// are `measured` and why neither may be changed alone.
pub fn appendix_c_guarantees_block() -> Vec<u8> {
    // ⚠️ EVERY FIELD THE STRUCT OWNS IS RENDERED FROM THE STRUCT. The first version derived
    // `audited_status` and then RE-TYPED `reference_function` and the tier as string literals
    // beside it — so changing the inputs would have re-derived the status while the two fields
    // it was derived FROM kept their old text, and the block would have claimed a reference
    // function the derivation never saw.
    //
    // ⚠️ The doc comment above already promised this ("change the reference function or the
    // tier and this byte changes with it") and only ONE of the three bytes actually moved. A
    // partial derivation is the worst shape available here: the one derived field makes the
    // hand-set ones LOOK derived, and the comment is what a reader checks instead of the code.
    let g = appendix_c_guarantees_inputs();
    let audited = match derive_audited_status(&g) {
        AuditedStatus::Audited => "audited",
        AuditedStatus::Unaudited => "unaudited",
    };
    let reference_function = g.reference_function.clone().unwrap_or_default();
    let tiers = g
        .per_backend_ulp_tiers
        .iter()
        .map(|(backend, tier)| match tier.max_ulp {
            Some(u) => format!("{backend}{{max_ulp={u}}}"),
            None => format!("{backend}{{}}"),
        })
        .collect::<Vec<_>>()
        .join(", ");
    let determinism = match g.determinism_class {
        crate::DeterminismClass::ExactByte => "exact-byte",
        crate::DeterminismClass::UlpTolerance => "ULP/tolerance",
        crate::DeterminismClass::OrderInvariant => "order-invariant/nondeterministic",
    };
    let bit_stability = g.bit_stability.token();
    render_block(
        6,
        "guarantees",
        &[
            ("reference_function", Value::Str(reference_function)),
            ("per_backend_ulp_tiers", Value::Str(format!("[{tiers}]"))),
            ("determinism_class", Value::Str(determinism.into())),
            ("math_fidelity", Value::Str("bit-stable".into())),
            ("accumulation_type", Value::Str("f32".into())),
            ("bit_stability", Value::Str(bit_stability.into())),
            ("audited_status", Value::Str(audited.into())),
            ("cost_provenance", Value::Str("measured".into())),
        ],
    )
}

/// The Appendix C Provenance block (heading id 7), fields in KISS-CONTRACT-6.9-0001 order.
///
/// Carries `cost_provenance` and NOT `audited_status`: §6.9-0001 forbids the latter here (a
/// derived Guarantees field) while §6.9-0006 REQUIRES the former to equal the Guarantees value.
/// The two fields look alike and their rules are opposites.
pub fn appendix_c_provenance_block() -> Vec<u8> {
    render_block(
        7,
        "provenance",
        &[
            ("kernel_source", Value::Str("authored".into())),
            ("revision_base", Value::Str("[r0, r0, r0, r0]".into())),
            ("revision_hash", Value::Blob(vec![0xde, 0xad, 0xbe, 0xef])),
            ("cost_provenance", Value::Str("measured".into())),
            ("negotiation_metadata", Value::Str("0:".into())),
        ],
    )
}

/// The Appendix C document BODY - all seven section blocks in §6.11-0005 order (#496).
///
/// Was three (header + Identity + Semantics). §6.11-0004 requires all seven blocks and Appendix
/// C's own preamble promises "the complete document (all seven blocks)" in the machine-readable
/// file, so the artifact was under-fulfilling a promise the appendix makes. KISS-CONTRACT-8-0004
/// and -0005 name Appendix C as the target a foreign reader reproduces, so the artifact's SIZE is
/// load-bearing for two freeze conditions even though the appendix prose is informative.
pub fn appendix_c_body() -> Vec<u8> {
    let mut body = appendix_c_identity_block();
    body.extend_from_slice(&appendix_c_semantics_block());
    body.extend_from_slice(&appendix_c_interface_block());
    body.extend_from_slice(&appendix_c_dispatch_block());
    body.extend_from_slice(&appendix_c_capabilities_block());
    body.extend_from_slice(&appendix_c_guarantees_block());
    body.extend_from_slice(&appendix_c_provenance_block());
    body
}

/// The Appendix C GOLDEN DOCUMENT: header line + the two shown blocks, `len`/`crc32` made
/// self-consistent by `Document::encode`. All SEVEN section blocks (#496) — Appendix C's preamble
/// promises "the complete document (all seven blocks)" in the machine-readable file, and this now
/// delivers it. §8-0004 and §8-0005 name Appendix C as the target a foreign reader reproduces.
pub fn appendix_c_golden_document() -> Vec<u8> {
    Document {
        contract_kind: "kiss-contract".into(),
        contract_version: "8".into(),
        body: appendix_c_body(),
    }
    .encode()
}

/// Emit `conformance/corpus/contract_vectors.json` — the machine-readable golden CONTRACT vector set,
/// generated from the codec (this module), mirroring `emit_structure_key_vectors` →
/// `reference_vectors::emit_reference_vectors_json` (a LIBRARY generator, never a test helper). The
/// committed artifact is byte-identical to this output (the #161 freshness pattern).
///
/// Carries the Appendix C golden document (all seven blocks, codec-rendered) + the single-fault
/// decline set. **DIFFABLE, not COVERED**: it lets a foreign reader byte-diff the document and each
/// decline; it does NOT cover the untested KISS-Contract clauses.
///
/// **What remains PARTIAL is STATED here, not left to be discovered (the 16(d) principle).**
/// All seven blocks are rendered (#496). Two limits survive and both are named in the emitted
/// `coverage_note_496` so a foreign reader meets them in the artifact, not only in this comment:
///   (i)  the Dispatch block carries the §6.6-0007 geometry-agnostic sentinel, so a reader
///        reproducing this golden never exercises the five-field geometry alternative;
///   (ii) §8-0004/§8-0005 name Appendix C but are AUDIT-role checklist gates whose §9-named
///        tests do not exist — `UNBACKED.tsv` records both as `untested`, so the gap is
///        DECLARED and no coverage figure is overstated by it.
/// One golden vector per `output_layouts` form (KISS-Contract §6.5-0014 to §6.5-0019, board 378):
/// `(name, element text, Interface block bytes)`. The block is the §6.5-0001 Interface section of a
/// rank-2 contract with one output, `output_layouts = [<text>]` pinned last; the text is the
/// canonical spelling of §6.5-0016. A foreign reader parses the block, then the element under the
/// context [`OUTPUT_LAYOUT_VECTOR_CONTEXT`], and byte-diffs its own render of the block.
/// Every form of the closed set is present (`nested` and `nested_swizzled` are the two spellings
/// of the one nested form), plus the literal `-`.
pub fn output_layout_vectors() -> Vec<(&'static str, &'static str, Vec<u8>)> {
    const FORMS: [(&str, &str); 9] = [
        ("supplied", "-"),
        ("dense", "dense"),
        ("dense_order", "dense_order(1,0)"),
        ("same_as", "same_as(0)"),
        ("strided", "strided(strides0[0],1)"),
        ("nested", "(2,2):(1,2)"),
        ("nested_swizzled", "swz(2,3,-3)((8,8):(8,1))"),
        ("bundle", "bundle(a:f32[n,4]=dense@0,b:bf16[4,n]=dense_order(1,0)@ceil_div(n*4,16)*16)"),
        ("none", "none"),
    ];
    FORMS
        .iter()
        .map(|&(name, text)| {
            let layouts = format!("[{text}]");
            let fields: Vec<(&str, Value)> = [
                ("entry_point", "k"),
                ("rank", "2"),
                ("positional_signature", "[]"),
                ("launch_scalars", "[]"),
                ("count_unit", "elements"),
                ("in_place", "none"),
                ("alignment_bytes", "16"),
                ("output_layouts", layouts.as_str()),
            ]
            .iter()
            .map(|&(k, v)| (k, Value::Str(v.to_string())))
            .collect();
            (name, text, render_block(3, "interface", &fields))
        })
        .collect()
}

/// The reader context the [`output_layout_vectors`] elements are parsed under.
pub const OUTPUT_LAYOUT_VECTOR_CONTEXT: &str = "n_inputs=2 n_outputs=1 rank=2";

pub fn emit_contract_vectors_json() -> String {
    // ⚠️ `crate::hex`, not a private re-implementation of it. This function was byte-for-byte
    // the same as the public helper — same {b:02X}, same join(" ") — so it was a THIRD copy of a
    // format the crate already owns (#466 found g1_region defined three times for the same
    // reason). Removing it changes no emitted byte, which is asserted below by regenerating the
    // artifact rather than inferred from the tests passing.
    let hex = crate::hex;
    // ⚠️ ONE escaper, in `json`, not a private copy per generator — see json::escape_string for
    // why: the private copies had already diverged, and neither escaped the C0 controls RFC 8259
    // requires.
    let jstr = crate::json::escape_string;

    let doc = appendix_c_golden_document();
    let negatives = malformed_contract_vectors();
    let mut s = String::new();
    s.push_str("{\n");
    s.push_str("  \"schema\": \"kiss-contract-vectors-v1.json\",\n");
    s.push_str("  \"generated_from\": \"conformance/src/contract.rs::emit_contract_vectors_json (the reference codec)\",\n");
    s.push_str("  \"spec_reference\": \"spec/contract.md Appendix C (informative) — the \u{00a7}2.5 strided add golden document under the \u{00a7}6.11 structured/text framing\",\n");
    s.push_str("  \"scope_note\": \"DIFFABLE, not COVERED: a foreign reader byte-diffs the golden document and each single-fault decline; this does NOT cover the untested KISS-Contract clauses.\",\n");
    // The 16(d) PARTIAL note is gone because the partiality is gone: this artifact now
    // renders all seven blocks. It is replaced rather than annotated -- a correction that
    // leaves the old text in place leaves it where readers read. What REMAINS partial is
    // stated in its own key below, because an absence must be declared, never inferred.
    s.push_str("  \"coverage_note_496\": \"This artifact renders all SEVEN section blocks (header line + Identity + Semantics + Interface + Dispatch + Capabilities + Guarantees + Provenance), codec-generated, fulfilling Appendix C's preamble promise of the complete document. Two limits are STATED rather than left to be discovered. (i) The Dispatch block carries the SS6.6-0007 geometry-agnostic sentinel, not the five-field geometry alternative: SS6.6-0005 requires the geometry derivations to reference exactly the Interface positional_signature, and this document declares that empty. A foreign reader reproducing this golden therefore does not exercise the five-field path HERE; the section_vectors key below carries it (the five-field-dispatch accept vector and its declines). The golden's `positional_signature = []` at rank 2 is INTENTIONAL: the #495 byte-pinned values are kept, and the section_vectors strided document carries a complete signature. (ii) KISS-CONTRACT-8-0004 and -0005 name Appendix C as their target but are AUDIT-role checklist gates: their SS9-named tests do not exist and UNBACKED.tsv records both as untested. Widening this artifact closes no red and inflates no coverage figure -- it makes the artifact an AUDIT sign-off attests actually contain what the sign-off claims.\",\n");
    s.push_str("  \"expect_encoding\": \"each decline_vectors[].expect is the decline's STABLE category tag (kebab-case), pinned per variant by ContractDecline::wire_tag — NOT a Rust Debug string. A foreign reader matches the category; the impl-derived payload (declared/computed/got) is intentionally omitted.\",\n");
    s.push_str("  \"golden_document\": {\n");
    s.push_str("    \"blocks_shown\": 7,\n");
    s.push_str("    \"blocks_promised_by_appendix\": 7,\n");
    s.push_str(&format!("    \"byte_length\": {},\n", doc.len()));
    s.push_str(&format!("    \"bytes_hex\": {}\n", jstr(&hex(&doc))));
    s.push_str("  },\n");
    s.push_str("  \"output_layout_vectors\": {\n");
    s.push_str("    \"spec_reference\": \"spec/contract.md 6.5-0014 to 6.5-0019: one Interface block per layout form, output_layouts pinned last\",\n");
    s.push_str(&format!("    \"context\": {},\n", jstr(OUTPUT_LAYOUT_VECTOR_CONTEXT)));
    s.push_str("    \"vectors\": [\n");
    let forms = output_layout_vectors();
    for (i, (name, text, block)) in forms.iter().enumerate() {
        let comma = if i + 1 < forms.len() { "," } else { "" };
        s.push_str(&format!(
            "      {{\"name\": {}, \"element\": {}, \"interface_hex\": {}}}{comma}\n",
            jstr(name),
            jstr(text),
            jstr(&hex(block))
        ));
    }
    s.push_str("    ]\n");
    s.push_str("  },\n");
    s.push_str(&crate::section_vectors::emit_section_vectors_json());
    s.push_str(&crate::op_dag_vectors::emit_op_dag_vectors_json());
    s.push_str("  \"decline_vectors\": [\n");
    for (i, nv) in negatives.iter().enumerate() {
        let comma = if i + 1 < negatives.len() { "," } else { "" };
        s.push_str("    {\n");
        s.push_str(&format!("      \"name\": {},\n", jstr(nv.name)));
        s.push_str(&format!("      \"doc_hex\": {},\n", jstr(&hex(&nv.doc))));
        s.push_str(&format!("      \"expect\": {}\n", jstr(nv.expect.wire_tag())));
        s.push_str(&format!("    }}{comma}\n"));
    }
    s.push_str("  ]\n");
    s.push_str("}\n");
    s
}

/// The KISS-Conform negative/decline vector set for malformed contracts
/// (§6.13-0023): each entry corrupts [`well_formed_document`] in exactly one way
/// and pins the exact typed decline the §6.1 hard-reject reader must return.
///
/// Every entry is a **single-fault** corruption. A document broken two ways can
/// be declined for either reason, so it cannot pin one code and would silently
/// admit a reader that checks in the wrong order.
pub fn malformed_contract_vectors() -> Vec<NegativeVector> {
    // The control's header fields are CONSTRUCTED here, not re-parsed out of its
    // own header. Re-parsing meant `split(' ')` plus unchecked `f[1]..f[4]`, so a
    // change to the header encoding — an extra separator, a field added — would
    // panic while BUILDING the corpus, surfacing as a harness crash rather than as
    // the framing change it is.
    let owned_body = well_formed_body();
    let body = &owned_body[..];
    let kind = "kiss-contract";
    let version = "8";
    let len_owned = format!("len={}", body.len());
    let crc_owned = format!("crc32={:08x}", crc32_ieee(body));
    let (len_f, crc_f) = (len_owned.as_str(), crc_owned.as_str());
    let header = format!("KISC {kind} {version} {len_f} {crc_f}");

    // Rebuild a document from a (possibly corrupted) header line + body.
    let with_header = |h: &str| -> Vec<u8> {
        let mut v = h.as_bytes().to_vec();
        v.push(b'\n');
        v.extend_from_slice(body);
        v
    };

    let mut out = vec![
        NegativeVector {
            name: "magic replaced",
            doc: with_header(&header.replacen("KISC", "XXXX", 1)),
            expect: ContractDecline::NoMagic,
        },
        NegativeVector {
            name: "input shorter than the magic",
            doc: b"KIS".to_vec(),
            expect: ContractDecline::NoMagic,
        },
        NegativeVector {
            name: "header line never terminated (no LF anywhere)",
            doc: header.as_bytes().to_vec(),
            expect: ContractDecline::MalformedHeader,
        },
        NegativeVector {
            name: "CRLF header (LF-only is pinned)",
            doc: with_header(&format!("{header}\r")),
            expect: ContractDecline::MalformedHeader,
        },
        NegativeVector {
            name: "header field dropped",
            doc: with_header(&format!("KISC {kind} {version} {len_f}")),
            expect: ContractDecline::MalformedHeader,
        },
        NegativeVector {
            name: "len= is not decimal",
            doc: with_header(&format!("KISC {kind} {version} len=abc {crc_f}")),
            expect: ContractDecline::MalformedHeader,
        },
        NegativeVector {
            name: "crc32= is uppercase hex",
            doc: with_header(&format!("KISC {kind} {version} {len_f} crc32=DEADBEEF")),
            expect: ContractDecline::MalformedHeader,
        },
        NegativeVector {
            name: "unrecognized contract_kind",
            doc: with_header(&format!("KISC kiss-kontract {version} {len_f} {crc_f}")),
            expect: ContractDecline::UnknownKind { got: "kiss-kontract".into() },
        },
        NegativeVector {
            name: "unsupported contract_version",
            doc: with_header(&format!("KISC {kind} 2 {len_f} {crc_f}")),
            expect: ContractDecline::UnknownVersion { got: "2".into() },
        },
        NegativeVector {
            name: "declared length overstates the body",
            doc: with_header(&format!(
                "KISC {kind} {version} len={} {crc_f}",
                body.len() as u64 + 1
            )),
            expect: ContractDecline::BadLength {
                declared: body.len() as u64 + 1,
                actual: body.len(),
            },
        },
    ];

    // A hostile length: declared far beyond any real buffer. §6.1-0004 forbids
    // allocating on it, so this must decline on the comparison, not on memory.
    out.push(NegativeVector {
        name: "declared length is hostile (u64 near-max)",
        doc: with_header(&format!(
            "KISC {kind} {version} len=18446744073709551615 {crc_f}"
        )),
        expect: ContractDecline::BadLength {
            declared: u64::MAX,
            actual: body.len(),
        },
    });

    // Body byte flipped, length untouched: the CRC is what must catch it.
    let mut flipped_body = body.to_vec();
    flipped_body[0] ^= 0x20;
    let mut flipped = header.as_bytes().to_vec();
    flipped.push(b'\n');
    flipped.extend_from_slice(&flipped_body);
    out.push(NegativeVector {
        name: "body byte flipped, declared length still correct",
        doc: flipped,
        expect: ContractDecline::BadChecksum {
            declared: crc32_ieee(body),
            computed: crc32_ieee(&flipped_body),
        },
    });

    // A headingless body: well-framed, correct length and CRC, no first heading.
    let headless_body = b"contract_kind = kiss-contract\n".to_vec();
    out.push(NegativeVector {
        name: "headingless body (framing valid, no first section heading)",
        doc: Document {
            contract_kind: "kiss-contract".into(),
            contract_version: "8".into(),
            body: headless_body,
        }
        .encode(),
        expect: ContractDecline::Headingless,
    });

    out
}
