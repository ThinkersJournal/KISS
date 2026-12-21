// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reference codec for the KISS-Classify `structure_key` token (Classify §6.7).
//!
//! The token is the sole normative wire form of a specialization-cell identity
//! (§6.7-0011), a `|`-separated string:
//! ```text
//!   sk<ver> | <cell_class> | <dtype> | <target> | <index_width> | <work_class>
//!           | r<rank> | <op0>;<op1>;… | <reduce>
//!           [ | <precision-field> ]                       (optional-trailing, sk4)
//! ```
//! where `<precision-field>` is **either** the dense-contraction group
//! `c<m><n><k>/<kdiv>[/b<class>]/<wdt>/<acc>/<out>/<mp>` (`ctr` cells only, §6.7-0006)
//! **or** the non-contraction precision field `<acc>/<mp>` (non-`ctr` cells,
//! §6.7-0013): the two occupy the same optional-trailing slot and never coexist, so
//! the nine-or-ten-field parse is dispatched by the cell-class code. Each `<opI>` is
//! `<contig>/<bcasthex>/<vec>/<div>/<flip>/<dtype>[/<dq>]` (`<dtype>` — that operand's own dtype, mandatory
//! from `sk8`, §6.6-0007; `<dq>` — `dl`/`dc` — iff the operand carries a `quant` record, §6.3-0009a). `to_token`
//! and `from_token` round-trip byte-identically (§6.7-0008); every hex mask is
//! lowercase, zero-padded to two digits (§6.7-0010); a producer emits `rall` /
//! `rlast` for the all-axes / trailing cases, never the equivalent `x<hh>`
//! (§6.7-0005). A malformed token is rejected with a typed decline (§6.7-0009).

pub const SCHEMA_VERSION: u32 = 8;

/// The closed cell-class set at this schema version — exactly the seven codes of
/// Classify §6.5-0006. A token whose class field is outside this set is rejected (a
/// reader must not silently encode an "unknown" class). The class is **derived**
/// (§6.5-0015, [`derive_cell_class`]), never a caller-chosen label.
pub const CELL_CLASSES: [&str; 7] = ["ctr", "ndx", "rdc", "ew1", "ew2", "ew3", "oth"];

/// The closed dtype-token set — the 27 tokens of Classify §6.1 (24 at sk4, plus the three MX element
/// rows appended after `c128` so no §6.19-0025 ordinal moves), in §6.1-table
/// order (the index is the 1-based ordinal §6.19-0025's accumulator field references).
/// Integers are uniform `i`-prefixed (`i8`/`i16`/`i4`); FP8 carries the `f8` width prefix
/// + mandatory variant suffix (`f8e4m3fn` OCP finite/no-inf max 448; `f8e4m3fnuz` AMD
/// reserved; `f8e5m2` IEEE inf/NaN max 57344; `f8e5m2fnuz` AMD reserved); the MX
/// shared-exponent scale `f8e8m0` is additive and `f8e6m2` is additive but reserved (§6.1-0013); complex is named by
/// TOTAL width (`c64` = pair-of-`f32`, `c128` = pair-of-`f64` — the sk3→sk4 meaning-flip,
/// §6.1-0012, made loud by the version prefix).
pub const DTYPES: [&str; 39] = [
    "f16", "bf16", "f32", "f64", "i8", "i16", "u8", "u16", "i32", "i64", "u32", "u64", "bool",
    "f8e4m3fn", "f8e4m3fnuz", "f8e5m2", "f8e5m2fnuz", "f8e8m0", "f8e6m2", "i4", "u4", "b1", "c64", "c128",
    "f4e2m1", "f6e2m3", "f6e3m2",
    "f128", "i128", "u128", "i256", "u256", "f8e3m4", "f8ue4m3",
    "f8e4m3b15",
    "f8ue5m3",
    "i2", "u2",
    "s1z4m11",
];

/// The seven dtype tokens added by union batch 1 (§6.1-0017..-0020; CireSnave board 501 "A"), appended after
/// the earlier twenty-seven so no §6.19-0025 ordinal moves. None is reserved; `f8ue4m3` is a scale type.
pub const UNION_BATCH1_DTYPES: [&str; 7] = ["f128", "i128", "u128", "i256", "u256", "f8e3m4", "f8ue4m3"];

/// The four **reserved** members of [`DTYPES`] (Classify §6.1-0001): part of the
/// closed vocabulary so the spellings are pinned now, but with **no computation
/// semantics at this schema version** — a `structure_key` using one in any dtype
/// position is answered with the typed [`KeyDecline::ReservedDtype`], distinct
/// from the unknown-token decline. Activation is a future additive schema event.
pub const RESERVED_DTYPES: [&str; 4] = ["f8e4m3fnuz", "f8e5m2fnuz", "f8e6m2", "f8e4m3b15"];

/// The three MX **element** dtypes (Classify §6.1-0014/-0015). Storage and operand dtypes only: usable in
/// the `dtype` field and the `<wdt>`/`<out>`/`<sdt>` coordinates, never as an accumulator (§6.1-0016).
pub const MX_ELEMENT_DTYPES: [&str; 3] = ["f4e2m1", "f6e2m3", "f6e3m2"];

// ---- small enum codecs -------------------------------------------------------

macro_rules! code_enum {
    ($name:ident { $($variant:ident = $code:literal),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name { $($variant),+ }
        impl $name {
            pub fn code(self) -> &'static str { match self { $($name::$variant => $code),+ } }
            pub fn parse(s: &str) -> Option<Self> { match s { $($code => Some($name::$variant),)+ _ => None } }
        }
    };
}

code_enum!(Contig { Contiguous = "co", InnerContiguous = "ic", Strided = "st", Broadcast = "br" });
code_enum!(VecWidth { V1 = "v1", V2 = "v2", V4 = "v4", V8 = "v8" });
code_enum!(DivBucket { D16 = "d16", D8 = "d8", D4 = "d4", D2 = "d2", Da = "da" });
code_enum!(WorkClass { Warp = "warp", Block = "block", Grid = "grid" });
code_enum!(SizeClass { Tiny = "t", Small = "s", Medium = "m", Large = "l" });
// sk3: the math-precision code in the gem contraction field. Codes never begin with
// `b` — that prefix is reserved for the conditionally-present batch coordinate — so
// the geometry and precision groups never collide in spelling.
code_enum!(MathFidelity { Stable = "st", ReducedMantissa = "rm", ContractionPermitted = "fc" });
// sk5: the operand's `dequant_form` (§6.3-0009a), the optional last sub-key component.
code_enum!(DequantForm { Linear = "dl", Codebook = "dc" });
// sk8: the block length of a block-scaled contraction (§6.6-0022, §6.7-0006), a closed set. The group axis is
// implied (the contraction axis, else the innermost) and is not keyed.
code_enum!(BlockLen { L16 = "g16", L32 = "g32" });

impl BlockLen {
    /// The number of elements that share one scale.
    pub fn elems(self) -> u32 {
        match self {
            BlockLen::L16 => 16,
            BlockLen::L32 => 32,
        }
    }
    /// The closed-set member for `elems`, or `None` outside `{16, 32}`.
    pub fn from_elems(elems: u64) -> Option<Self> {
        match elems {
            16 => Some(BlockLen::L16),
            32 => Some(BlockLen::L32),
            _ => None,
        }
    }
}

/// Derive an operand's vector-access width from its innermost-active-axis facts
/// per KISS-Classify §6.5-0009(c) and the §6.5-0013 forward-unit-stride
/// precondition. This is the reference derivation for the non-reduction,
/// non-broadcast branch: parts (a)/(b) of §6.5-0009 (broadcast `layout_tag`,
/// reduced innermost axis of an `rdc` cell; a scan cell takes this ladder) are decided by the caller and reach this function
/// only as `any_axis_broadcast` or by not being called.
///
/// Arguments are the innermost active axis's signed stride (§6.3-0003, elements)
/// and extent (elements), the dtype's storage width in bytes (`None` for a
/// sub-byte dtype, which derives `v1`), the operand's base-pointer `alignment` in
/// bytes, and whether any axis of the operand broadcasts.
///
/// §6.5-0013: `vL` with `L > 1` requires a **forward-unit** innermost stride
/// (`stride == +1`) and no broadcast axis; a flipped (`stride == -1`) or strided
/// (`|stride| > 1`) innermost axis derives `v1`. §6.5-0009(c): the alignment gate
/// is **exact-modulo** (`alignment mod (L · bytes) == 0`), not a power-of-two
/// floor; an `alignment` of `0` (unspecified) cannot honor a packed load and
/// derives `v1`.
#[must_use]
pub fn derive_vec_width(
    inner_stride: i64,
    inner_extent: i64,
    dtype_storage_bytes: Option<u32>,
    alignment: u32,
    any_axis_broadcast: bool,
) -> VecWidth {
    derive_vec_width_capped(
        inner_stride,
        inner_extent,
        dtype_storage_bytes,
        alignment,
        any_axis_broadcast,
        DEFAULT_VEC_ACCESS_CAP_BYTES,
    )
}

/// The vector-access byte cap a target is treated as declaring when its namespace document declares
/// none (§6.5-0009(c), §6.8-0018): 16 bytes.
pub const DEFAULT_VEC_ACCESS_CAP_BYTES: u32 = 16;

/// [`derive_vec_width`] with the target's declared vector-access byte cap (§6.5-0009(c), §6.8-0018)
/// in place of the fixed 16: the largest `L ∈ {8, 4, 2, 1}` with `L · bytes ≤ cap_bytes`. The token set
/// stays `{v1, v2, v4, v8}` whatever the cap.
#[must_use]
pub fn derive_vec_width_capped(
    inner_stride: i64,
    inner_extent: i64,
    dtype_storage_bytes: Option<u32>,
    alignment: u32,
    any_axis_broadcast: bool,
    cap_bytes: u32,
) -> VecWidth {
    // Sub-byte dtype: storage under one byte never vectorizes (§6.5-0009(c)).
    let Some(dsz) = dtype_storage_bytes else {
        return VecWidth::V1;
    };
    // §6.5-0013 precondition: forward-unit inner stride, no broadcast, else v1.
    if inner_stride != 1 || any_axis_broadcast {
        return VecWidth::V1;
    }
    // §6.5-0009(c): an unspecified (0) base-pointer alignment cannot honor a
    // packed load.
    if alignment == 0 {
        return VecWidth::V1;
    }
    let ext = inner_extent.max(0) as u64;
    // §6.5-0009(c): a zero-extent innermost axis derives `v1`. The divisibility
    // test below is VACUOUSLY true at E=0 (every L divides 0), which would elect
    // the largest L the byte cap and alignment allow — but a zero-length run has
    // nothing to load. Consistent with §6.5-0012 bucketing E=0 as `da`.
    if ext == 0 {
        return VecWidth::V1;
    }
    let dsz = u64::from(dsz);
    let align = u64::from(alignment);
    for (l, w) in [(8u64, VecWidth::V8), (4, VecWidth::V4), (2, VecWidth::V2)] {
        let vbytes = l * dsz;
        // byte cap, exact-modulo alignment gate, extent divisibility.
        if vbytes <= u64::from(cap_bytes) && align % vbytes == 0 && ext % l == 0 {
            return w;
        }
    }
    VecWidth::V1
}

/// The `<flip>` code: `f` (natural) or `r` (flipped) — §6.7 grammar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperandSubKey {
    pub contig: Contig,
    pub bcast_mask: u8,
    pub vec: VecWidth,
    pub div: DivBucket,
    pub flipped: bool,
    /// sk8 (§6.6-0007): this operand's own dtype token, mandatory in every sub-key; spelled as the sixth
    /// component, before the optional `<dq>`.
    pub dtype: &'static str,
    /// sk5 (§6.3-0009a, §6.6-0007): the operand's `dequant_form`, present iff the
    /// operand carries a `quant` record; spelled as the optional sixth component.
    pub dequant: Option<DequantForm>,
}

/// Field 8, the four distinctly-encoded reduce values (§6.7-0005).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reduce {
    None,
    All,
    Trailing,
    Subset(u8),
}

/// The optional dense-contraction field (§6.7-0006), present IFF `cell_class == ctr`.
/// sk3 grows it from `c<m><n><k>/<kdiv>` to
/// `c<m><n><k>/<kdiv>[/b<class>]/<wdt>/<acc>/<out>/<mp>`: a geometry group
/// (`m`/`n`/`k`, `k_div`, and the conditionally-present `batch` size-class) followed
/// by a precision group (weight / accumulator / output dtypes + the MathFidelity
/// code, in input→compute→output dataflow order). `batch` is present IFF the cell is
/// batched — a non-batched cell omits it entirely, so a non-batched token carries no
/// batch coordinate at all (the general optional-coordinate rule).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contraction {
    pub m: SizeClass,
    pub n: SizeClass,
    pub k: SizeClass,
    pub k_div: DivBucket,
    /// Conditionally present: `Some(class)` iff batched (serialized `b<class>`).
    pub batch: Option<SizeClass>,
    /// Weight dtype token, from the closed §6.1 set: the dtype of the
    /// caller-designated weight operand (§6.6-0019), never a fixed operand position.
    pub wdt: String,
    /// Accumulator / compute dtype token, from the closed §6.1 set.
    pub acc: String,
    /// Output dtype token, from the closed §6.1 set.
    pub out: String,
    /// Math-precision code (`st` bit-stable / `rm` reduced-mantissa).
    pub mp: MathFidelity,
    /// sk6 (§6.6-0015, §6.7-0006, #222 candidate 1): the dtype token of the
    /// caller-designated **scale operand** (§6.6-0022) of a quantized contraction, from
    /// the closed §6.1 set. `Some` iff the caller designates a scale operand; serialized
    /// as the optional trailing component `q<dtype>`. An `f8e8m0` and an `f16` scale are
    /// different cells.
    pub sdt: Option<String>,
    /// sk8 (§6.6-0022, §6.7-0006): the block length of the weight's `quant` record, a closed set `{16, 32}`,
    /// spelled `g16` / `g32` directly after `q<sdt>`. `Some` **iff** `sdt` is `Some`.
    pub block: Option<BlockLen>,
}

/// The **default** math-precision of a non-contraction cell (§6.7-0013): the value
/// the pre-sk4 non-contraction key collapsed to. `<mp>` deviates from it only for
/// `rm` (reduced-mantissa), so an absent `(acc+mp)` field means bit-stable `st`.
pub const ACC_MP_DEFAULT_MP: MathFidelity = MathFidelity::Stable;

/// The optional **non-contraction** precision field (§6.7-0013, sk4), realizing the
/// §6.7-0012 forward requirement. Present at most for a **non-`ctr`** cell whose
/// accumulator dtype or math-precision deviates from the cell default; spelled
/// contraction-symmetrically as `<acc>/<mp>`. It occupies the same optional-trailing token
/// slot the [`Contraction`] group occupies for `ctr`, and the two **never coexist**
/// (a cell carries at most one precision field). Rules a–e:
/// (a) emitted IFF at least one of {accumulator ≠ compute dtype, `<mp>` ≠ default}
///     holds; (b) when emitted, **both** slots are spelled explicitly, including a
///     slot equal to its default; (c) when neither deviates it is **omitted
///     entirely** — never `-`, never empty; (d) the all-default form is a forbidden
///     redundant emission and MUST be rejected on read; (e) omitted-when-absent, in
///     deliberate contrast to the mandatory reduce field's `-` (§6.6-0009).
/// This field **declares** the accumulator/precision coordinate for identity; it
/// does not pin bit-level determinism (§6.17-0007).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccMp {
    /// Accumulator dtype token, from the closed §6.1 set. Its default (field absent)
    /// is the cell **compute dtype** (§6.17-0005 accumulator == compute diagonal).
    pub acc: String,
    /// Math-precision code, extending the §6.7-0006 strict-vs-TF32 axis to the
    /// non-contraction key. Its default is [`ACC_MP_DEFAULT_MP`] (`st`).
    pub mp: MathFidelity,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructureKey {
    pub cell_class: String,
    pub dtype: String,
    pub target: String,
    pub index_width: String,
    pub work_class: WorkClass,
    pub rank: u32,
    pub operands: Vec<OperandSubKey>,
    pub reduce: Reduce,
    pub contraction: Option<Contraction>,
    /// The non-contraction `(acc+mp)` precision field (§6.7-0013): present at most
    /// for a non-`ctr` cell that deviates from default, mutually exclusive with
    /// `contraction` (they share the one optional-trailing slot).
    pub acc_mp: Option<AccMp>,
}

/// A typed decline from `from_token` (§6.7-0009): never a panic or OOB read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyDecline {
    WrongFieldCount { got: usize },
    /// The version field is **malformed** — no `sk` prefix, a non-numeric remainder,
    /// or a non-canonical leading-zero spelling (`sk04`): the "not a token" wall,
    /// distinct from [`KeyDecline::UnsupportedSchemaVersion`] (§6.7-0015).
    BadVersionPrefix,
    /// The version field is a **well-formed canonical** version that this build does
    /// not accept — a *recognized token from another schema* (§6.7-0015). The
    /// "re-derive" signpost: distinct from `BadVersionPrefix` on the §6.1-0001
    /// reserved-vs-unknown model, so a consumer can tell "real token, wrong schema —
    /// re-derive it" from "this isn't a token". A build MAY ship a bounded decoder
    /// arm for the previous version through the `sk8` series (§6.7-0014); this reference
    /// build ships none and so declines every non-`sk8` version here.
    UnsupportedSchemaVersion { got: u32 },
    BadRank,
    BadWorkClass,
    BadOperandSubKey,
    BadReduceField,
    BadContractionField,
    UppercaseOrWidthHex,
    /// Cell-class code outside the closed §6.5-0006 set (this includes every retired
    /// sk4 op-family code, e.g. `gem`).
    UnknownCellClass,
    /// Dtype token outside the closed §6.1 set.
    UnknownDtype,
    /// Dtype token inside the closed §6.1 vocabulary but **reserved** at this
    /// schema version (`f8e4m3fnuz` / `f8e5m2fnuz`): recognized on parse — a reader
    /// distinguishes it from an unknown token — but its use MUST typed-decline
    /// until a future schema version activates it (§6.1-0001).
    ReservedDtype,
    /// Token length is `0` or exceeds `MAX_STRUCTURE_KEY_LEN` (§6.4-0004).
    TokenLengthOutOfBound { len: usize },
    /// More than `MAX_OPERANDS` per-operand sub-keys (§6.4-0002).
    TooManyOperands { got: usize },
    /// `target_capability` is not `<namespace>:<capability-set>` (§6.8-0001).
    BadTargetGrammar,
    /// `target_capability` contains a byte outside the §6.8-0005 charset — a
    /// `structure_key` field separator (`;` or `/`), a whitespace/control byte
    /// (`0x00`–`0x20`, `0x7f`), or a non-ASCII byte (`>= 0x80`) — so it could not
    /// embed in the token as one unambiguous field.
    BadTargetCharset,
    /// The contraction field's presence does not match `cell_class` (§6.6-0010):
    /// present IFF `cell_class == ctr`.
    ContractionPresenceMismatch,
    /// The reduce field is non-`-` for a `cell_class` other than `rdc` (§6.6-0017).
    ReduceNotGatedToRdc,
    /// The cell class is `rdc` but the reduce field is `-`: the empty reduced set is the
    /// not-a-reduction case (§6.6-0009), so no `rdc` cell can carry it (§6.6-0017).
    RdcWithoutReduce,
    /// An operand sub-key's seventh component is not `dl` / `dc` (§6.7-0004).
    BadDequantForm,
    /// The first sub-key's dtype differs from field 2, the primary dtype (§6.6-0005, §6.6-0007; `sk8`).
    PrimaryDtypeMismatch,
    /// A contraction coordinate `<wdt>`, `<out>` or `q<sdt>` names a dtype that no operand sub-key carries
    /// (§6.6-0015, §6.7-0006; `sk8`).
    OperandDtypeDisagrees,
    /// The block-length coordinate is missing beside `q<sdt>`, present without it, or outside the closed set
    /// `{g16, g32}` (§6.6-0022, §6.7-0006; `sk8`).
    BadBlockLength,
    /// The non-contraction `(acc+mp)` field (§6.7-0013) is malformed — not exactly
    /// two `/`-parts, or an unrecognized math-precision code.
    BadAccMpField,
    /// The non-contraction `(acc+mp)` field (§6.7-0013) was spelled in its forbidden
    /// **all-default** form (accumulator == compute dtype **and** `<mp>` == the
    /// default `st`): a redundant emission, invalid per rule (d) — a canonical
    /// producer omits the field entirely, so a reader rejects the redundant spelling.
    RedundantAccMpField,
    /// Field 8 is an `x<hh>` bitmask (§6.7-0005) whose reduced-axis set has a **canonical
    /// non-bitmask encoding** for the cell's rank — the empty set (spelled `-`), all axes
    /// (`rall`), or the lone innermost axis (`rlast`) — so the `x<hh>` spelling overloads a
    /// sentinel case, which §6.6-0009 forbids. Distinct from a garbage field so a reader can
    /// tell "you used the bitmask for a sentinel case" (a fixable producer bug in an otherwise
    /// conforming impl) from "your field is malformed". Mirrors [`KeyDecline::RedundantAccMpField`]
    /// for §6.7-0013(d): one question, one answer. (An `x<hh>` bit set for a non-existent axis
    /// — index ≥ `rank` — is an out-of-range mask and declines with `BadReduceField`, §6.7-0009.)
    NonCanonicalReduceField,
    /// An MX element dtype (`f4e2m1`, `f6e2m3`, `f6e3m2`) in an **accumulator** position — the
    /// contraction `<acc>` or the non-contraction `(acc+mp)` field's accumulator (§6.1-0016). Recognized
    /// and usable elsewhere, so distinct from [`KeyDecline::UnknownDtype`] and [`KeyDecline::ReservedDtype`].
    ElementDtypeAsAccumulator,
}

/// The pinned closed-set bounds (§6.4). Named so a reader can reject an
/// over-large key without allocating on the unchecked length.
pub const MAX_OPERANDS: usize = 16;
pub const MAX_STRUCTURE_KEY_LEN: usize = 4096;
/// The pinned rank bound (§6.4-0001): `rank` is the inclusive range `0..=MAX_RANK`.
pub const MAX_RANK: u32 = 8;

// ---- serialize (to_token) ---------------------------------------------------

fn hex2(v: u8) -> String {
    format!("{v:02x}") // lowercase, 2 digits (§6.7-0010)
}

impl OperandSubKey {
    fn to_field(self) -> String {
        let base = format!(
            "{}/{}/{}/{}/{}",
            self.contig.code(),
            hex2(self.bcast_mask),
            self.vec.code(),
            self.div.code(),
            if self.flipped { "r" } else { "f" }
        );
        let base = format!("{base}/{}", self.dtype);
        match self.dequant {
            Some(dq) => format!("{base}/{}", dq.code()),
            None => base,
        }
    }
}

impl Reduce {
    fn to_field(self) -> String {
        match self {
            Reduce::None => "-".to_string(),
            Reduce::All => "rall".to_string(),
            Reduce::Trailing => "rlast".to_string(),
            Reduce::Subset(mask) => format!("x{}", hex2(mask)),
        }
    }
}

impl StructureKey {
    /// Serialize to the canonical `structure_key` token (§6.7).
    pub fn to_token(&self) -> String {
        let operands = self
            .operands
            .iter()
            .map(|o| o.to_field())
            .collect::<Vec<_>>()
            .join(";");
        let mut token = format!(
            "sk{}|{}|{}|{}|{}|{}|r{}|{}|{}",
            SCHEMA_VERSION,
            self.cell_class,
            self.dtype,
            self.target,
            self.index_width,
            self.work_class.code(),
            self.rank,
            operands,
            self.reduce.to_field(),
        );
        if let Some(c) = &self.contraction {
            // geometry group, then the conditionally-present batch coordinate, then
            // the precision group — joined by `/` (§6.7-0006, sk3).
            let mut parts = vec![
                format!("c{}{}{}", c.m.code(), c.n.code(), c.k.code()),
                c.k_div.code().to_string(),
            ];
            if let Some(cls) = c.batch {
                parts.push(format!("b{}", cls.code()));
            }
            parts.push(c.wdt.clone());
            parts.push(c.acc.clone());
            parts.push(c.out.clone());
            parts.push(c.mp.code().to_string());
            if let Some(sdt) = &c.sdt {
                parts.push(format!("q{sdt}"));
            }
            if let Some(block) = c.block {
                parts.push(block.code().to_string());
            }
            token.push('|');
            token.push_str(&parts.join("/"));
        } else if let Some(am) = &self.acc_mp {
            // §6.7-0013: the non-contraction precision field takes the *same*
            // optional-trailing slot as the gem contraction group (`else if`: the
            // two never coexist), spelled `<acc>/<mp>`. A canonical producer sets
            // `Some` only when a coordinate deviates (rules a/c); the all-default
            // form round-trips to a token `from_token` rejects (rule d).
            token.push('|');
            token.push_str(&am.acc);
            token.push('/');
            token.push_str(am.mp.code());
        }
        token
    }
}

// ---- parse (from_token) -----------------------------------------------------

fn parse_hex2(s: &str) -> Result<u8, KeyDecline> {
    // exactly two lowercase hex digits (§6.7-0010)
    if s.len() != 2 || !s.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()) {
        return Err(KeyDecline::UppercaseOrWidthHex);
    }
    u8::from_str_radix(s, 16).map_err(|_| KeyDecline::UppercaseOrWidthHex)
}

fn parse_operand(s: &str) -> Result<OperandSubKey, KeyDecline> {
    let p: Vec<&str> = s.split('/').collect();
    // sk8: six parts (the mandatory dtype is the sixth), seven when the operand carries a `quant` record.
    if p.len() != 6 && p.len() != 7 {
        return Err(KeyDecline::BadOperandSubKey);
    }
    let contig = Contig::parse(p[0]).ok_or(KeyDecline::BadOperandSubKey)?;
    let bcast_mask = parse_hex2(p[1])?;
    let vec = VecWidth::parse(p[2]).ok_or(KeyDecline::BadOperandSubKey)?;
    let div = DivBucket::parse(p[3]).ok_or(KeyDecline::BadOperandSubKey)?;
    let flipped = match p[4] {
        "f" => false,
        "r" => true,
        _ => return Err(KeyDecline::BadOperandSubKey),
    };
    // sk8: the operand's own dtype, mandatory. Reserved before unknown (§6.1-0001), at every operand position.
    if RESERVED_DTYPES.contains(&p[5]) {
        return Err(KeyDecline::ReservedDtype);
    }
    let dtype = DTYPES.iter().copied().find(|d| *d == p[5]).ok_or(KeyDecline::UnknownDtype)?;
    // sk5: the optional last component, the operand's dequant_form (§6.3-0009a).
    let dequant = match p.get(6) {
        None => None,
        Some(&c) => Some(DequantForm::parse(c).ok_or(KeyDecline::BadDequantForm)?),
    };
    Ok(OperandSubKey { contig, bcast_mask, vec, div, flipped, dtype, dequant })
}

fn parse_reduce(s: &str) -> Result<Reduce, KeyDecline> {
    match s {
        "-" => Ok(Reduce::None),
        "rall" => Ok(Reduce::All),
        "rlast" => Ok(Reduce::Trailing),
        _ => {
            let rest = s.strip_prefix('x').ok_or(KeyDecline::BadReduceField)?;
            Ok(Reduce::Subset(parse_hex2(rest).map_err(|_| KeyDecline::BadReduceField)?))
        }
    }
}

/// §6.6-0009 / §6.7-0005: a reduce field's `x<hh>` bitmask MUST be a valid value-(4) subset
/// for the cell's `rank` — a non-empty reduced-axis set that is **neither all axes nor the
/// lone innermost axis**, and sets no bit for a non-existent axis. The canonical encoding of a
/// reduced set is a pure function of `(rank, mask)`: the empty set is `-`, the full set is
/// `rall`, the singleton innermost axis is `rlast`, and any other non-empty proper subset is
/// `x<hh>`. So a bitmask whose canonical form is `-`/`rall`/`rlast` **overloads a sentinel
/// case** and declines with [`KeyDecline::NonCanonicalReduceField`]; a bit at index ≥ `rank`
/// reduces a non-existent axis and is the out-of-range malformed reject
/// ([`KeyDecline::BadReduceField`], §6.7-0009). `-`/`rall`/`rlast` are not bitmasks and are not
/// checked here (this is only called for `Reduce::Subset`). At rank 1 the full set and the lone
/// innermost axis coincide (`x01`), which §6.6-0009 pins as `rall`, so `x01` declines; at rank 0
/// the full and empty sets coincide (the empty mask), so no `x<hh>` is valid.
fn validate_reduce_mask(reduce: &Reduce, rank: u32) -> Result<(), KeyDecline> {
    let Reduce::Subset(mask) = reduce else {
        return Ok(());
    };
    let mask = u32::from(*mask);
    // §6.7-0009: a bit set for an axis index ≥ rank reduces a non-existent axis.
    let in_range: u32 = if rank >= 32 { u32::MAX } else { (1u32 << rank) - 1 };
    if mask & !in_range != 0 {
        return Err(KeyDecline::BadReduceField);
    }
    // §6.6-0009: the three sentinel cases MUST use `-`/`rall`/`rlast`, never a bitmask.
    let empty = mask == 0;
    let all_axes = rank >= 1 && mask == in_range;
    let lone_trailing = rank >= 1 && mask == (1u32 << (rank - 1));
    if empty || all_axes || lone_trailing {
        return Err(KeyDecline::NonCanonicalReduceField);
    }
    Ok(())
}

fn parse_contraction(s: &str) -> Result<Contraction, KeyDecline> {
    // sk3: c<m><n><k>/<kdiv>[/b<class>]/<wdt>/<acc>/<out>/<mp>
    // 6 `/`-parts when non-batched, 7 when batched (the batch coordinate is the only
    // conditionally-present one; its presence is unambiguous by part count + the `b`
    // prefix, which no dtype token or `<mp>` code shares).
    // sk6: an optional trailing `q<dtype>` scale-dtype component (§6.7-0006). `q` is
    // unambiguous: no dtype token, `<mp>` code or size class begins with it.
    let body = s.strip_prefix('c').ok_or(KeyDecline::BadContractionField)?;
    let mut parts: Vec<&str> = body.split('/').collect();
    // sk8: the block length `g16`/`g32` is the last coordinate and exists only beside `q<sdt>`.
    let block = match parts.last().filter(|l| l.starts_with('g')) {
        Some(&g) => {
            let b = BlockLen::parse(g).ok_or(KeyDecline::BadBlockLength)?;
            parts.pop();
            Some(b)
        }
        None => None,
    };
    let sdt = match parts.last().and_then(|l| l.strip_prefix('q')) {
        Some(dt) => {
            if RESERVED_DTYPES.contains(&dt) {
                return Err(KeyDecline::ReservedDtype);
            }
            if !DTYPES.contains(&dt) {
                return Err(KeyDecline::UnknownDtype);
            }
            parts.pop();
            Some(dt.to_string())
        }
        None => None,
    };
    if sdt.is_some() != block.is_some() {
        return Err(KeyDecline::BadBlockLength);
    }
    if parts.len() != 6 && parts.len() != 7 {
        return Err(KeyDecline::BadContractionField);
    }
    // geometry: <m><n><k> (exactly 3 size-class chars) then <kdiv>.
    let sc: Vec<char> = parts[0].chars().collect();
    if sc.len() != 3 {
        return Err(KeyDecline::BadContractionField);
    }
    let m = SizeClass::parse(&sc[0].to_string()).ok_or(KeyDecline::BadContractionField)?;
    let n = SizeClass::parse(&sc[1].to_string()).ok_or(KeyDecline::BadContractionField)?;
    let k = SizeClass::parse(&sc[2].to_string()).ok_or(KeyDecline::BadContractionField)?;
    let k_div = DivBucket::parse(parts[1]).ok_or(KeyDecline::BadContractionField)?;
    // conditionally-present batch coordinate `b<class>` (present iff 7 parts).
    let (batch, rest) = if parts.len() == 7 {
        let cls = parts[2]
            .strip_prefix('b')
            .and_then(SizeClass::parse)
            .ok_or(KeyDecline::BadContractionField)?;
        (Some(cls), 3usize)
    } else {
        (None, 2usize)
    };
    // precision group: <wdt> <acc> <out> from the closed dtype set, then <mp>.
    let wdt = parts[rest];
    let acc = parts[rest + 1];
    let out = parts[rest + 2];
    for dt in [wdt, acc, out] {
        // reserved before unknown: RESERVED_DTYPES ⊂ DTYPES, and the two
        // declines are distinct — recognized-reserved vs unknown token.
        if RESERVED_DTYPES.contains(&dt) {
            return Err(KeyDecline::ReservedDtype);
        }
        if !DTYPES.contains(&dt) {
            return Err(KeyDecline::UnknownDtype);
        }
    }
    if MX_ELEMENT_DTYPES.contains(&acc) {
        return Err(KeyDecline::ElementDtypeAsAccumulator);
    }
    let mp = MathFidelity::parse(parts[rest + 3]).ok_or(KeyDecline::BadContractionField)?;
    Ok(Contraction {
        m,
        n,
        k,
        k_div,
        batch,
        wdt: wdt.to_string(),
        acc: acc.to_string(),
        out: out.to_string(),
        mp,
        sdt,
        block,
    })
}

/// Parse the non-contraction `(acc+mp)` precision field `<acc>/<mp>` (§6.7-0013).
/// `compute_dtype` is the cell dtype (field 2), the accumulator's default. The
/// **all-default** spelling (accumulator == compute dtype AND `<mp>` == the default
/// `st`) is a forbidden redundant emission (rule d) and is rejected, so a redundant
/// field can never round-trip. Reserved-before-unknown, matching the contraction
/// precision group.
fn parse_acc_mp(field: &str, compute_dtype: &str) -> Result<AccMp, KeyDecline> {
    let parts: Vec<&str> = field.split('/').collect();
    if parts.len() != 2 {
        return Err(KeyDecline::BadAccMpField);
    }
    let acc = parts[0];
    if RESERVED_DTYPES.contains(&acc) {
        return Err(KeyDecline::ReservedDtype);
    }
    if !DTYPES.contains(&acc) {
        return Err(KeyDecline::UnknownDtype);
    }
    if MX_ELEMENT_DTYPES.contains(&acc) {
        return Err(KeyDecline::ElementDtypeAsAccumulator);
    }
    let mp = MathFidelity::parse(parts[1]).ok_or(KeyDecline::BadAccMpField)?;
    // rule (d): reject the all-default form — a canonical producer omits the field
    // entirely (rule c), so its presence with both slots at default is invalid.
    if acc == compute_dtype && mp == ACC_MP_DEFAULT_MP {
        return Err(KeyDecline::RedundantAccMpField);
    }
    Ok(AccMp { acc: acc.to_string(), mp })
}

/// Parse the version field's numeric part as a **canonical** decimal (§6.7-0002):
/// `0` or `[1-9][0-9]*`, within `u32`. Returns `None` for a non-canonical spelling —
/// a leading zero (`04`), an empty string, a non-digit byte, or an over-`u32` value
/// — so a caller distinguishes a well-formed-but-other version from a malformed one.
/// The leading-zero guard runs BEFORE the parse (a bare `parse::<u32>()` would accept
/// `04` as 4); this is load-bearing for version-prefix exactness — see `from_token`.
fn parse_canonical_version(s: &str) -> Option<u32> {
    if s.is_empty() || (s.len() > 1 && s.starts_with('0')) {
        return None;
    }
    if !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse::<u32>().ok()
}

/// Parse a token into a `StructureKey`, rejecting a malformed one with a typed
/// decline (§6.7-0009). Round-trips with `to_token` byte-for-byte (§6.7-0008).
pub fn from_token(token: &str) -> Result<StructureKey, KeyDecline> {
    // §6.4-0004: reject an out-of-bound length FIRST, on the O(1) byte length,
    // before the split allocates — "without allocating on the unchecked length".
    if token.is_empty() || token.len() > MAX_STRUCTURE_KEY_LEN {
        return Err(KeyDecline::TokenLengthOutOfBound { len: token.len() });
    }
    let f: Vec<&str> = token.split('|').collect();
    if f.len() != 9 && f.len() != 10 {
        return Err(KeyDecline::WrongFieldCount { got: f.len() });
    }
    // field 0: `sk` + the canonical decimal version (§6.7-0002).
    //
    // LOAD-BEARING — do NOT loosen this to a bare `parse::<u32>()` (§6.7-0015): the
    // version prefix carries dtype SEMANTICS, not just a format tag. `c64` decodes
    // under the sk3 vocabulary as pair-of-`f64` (128-bit total) and under sk4 as
    // pair-of-`f32` (64-bit) — the §6.1-0012 meaning-flip — so a token's prefix is
    // the only thing that disambiguates which vocabulary its dtype tokens speak. A
    // reader that accepted a leading-zero `sk04` as 4 (what a bare `parse::<u32>()`
    // does) would also, one loosening later, accept a cross-vocabulary token under
    // the wrong dtype meaning. The leading-zero guard below therefore runs BEFORE the
    // parse and MUST stay there.
    //
    // The decline splits, on the §6.1-0001 reserved-vs-unknown model (§6.7-0015):
    //   * a CANONICAL decimal version that simply isn't this build's (e.g. a real
    //     persisted `sk3` token) is a *recognized token from another schema* —
    //     `UnsupportedSchemaVersion` (the "re-derive" signpost). This build ships no
    //     `sk3` decoder arm (the §6.7-0014 arm is a MAY, not a mandate), so it
    //     declines — but names the cause rather than pretending the bytes are garbage.
    //   * a malformed field — no `sk`, non-numeric, or a non-canonical leading zero —
    //     is `BadVersionPrefix` (the "not a token" wall).
    let ver = f[0].strip_prefix("sk").ok_or(KeyDecline::BadVersionPrefix)?;
    match parse_canonical_version(ver) {
        Some(v) if v == SCHEMA_VERSION => {}
        Some(v) => return Err(KeyDecline::UnsupportedSchemaVersion { got: v }),
        None => return Err(KeyDecline::BadVersionPrefix),
    }
    // field 1/2: cell class and dtype must be in their closed sets (§6.5-0006, §6.1)
    if !CELL_CLASSES.contains(&f[1]) {
        return Err(KeyDecline::UnknownCellClass);
    }
    if RESERVED_DTYPES.contains(&f[2]) {
        return Err(KeyDecline::ReservedDtype);
    }
    if !DTYPES.contains(&f[2]) {
        return Err(KeyDecline::UnknownDtype);
    }
    // field 3: target_capability = <namespace>:<capability-set>, exactly one `:`,
    // both parts non-empty (§6.8-0001).
    {
        let parts: Vec<&str> = f[3].split(':').collect();
        if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
            return Err(KeyDecline::BadTargetGrammar);
        }
        // §6.8-0005: a target_capability MUST be case-sensitive ASCII and MUST NOT
        // contain a structure_key field separator (`;` or `/`; `|` can never appear
        // here — it is the field delimiter this token was split on), any whitespace
        // or control byte (`0x00`–`0x20`, `0x7f`), or a non-ASCII byte, so it embeds
        // as one unambiguous field. The colon (`0x3a`, required above) and `.`
        // (`0x2e`, e.g. `spirv1.6` — cited here only as a dot-bearing string, not
        // as a capability recommendation) stay legal — neither is in the forbidden
        // set.
        if f[3]
            .bytes()
            .any(|b| b == b';' || b == b'/' || b <= 0x20 || b == 0x7f || b >= 0x80)
        {
            return Err(KeyDecline::BadTargetCharset);
        }
    }
    let work_class = WorkClass::parse(f[5]).ok_or(KeyDecline::BadWorkClass)?;
    let rank = f[6]
        .strip_prefix('r')
        .and_then(|r| r.parse::<u32>().ok())
        .ok_or(KeyDecline::BadRank)?;
    // §6.4-0001: `rank` is the inclusive range `0..=MAX_RANK`; a greater rank is a
    // typed decline (§7.1-0002), never a panic.
    if rank > MAX_RANK {
        return Err(KeyDecline::BadRank);
    }
    let operands = f[7]
        .split(';')
        .map(parse_operand)
        .collect::<Result<Vec<_>, _>>()?;
    // §6.4-0002: no more than MAX_OPERANDS per-operand sub-keys.
    if operands.len() > MAX_OPERANDS {
        return Err(KeyDecline::TooManyOperands { got: operands.len() });
    }
    // sk8 (§6.6-0005, §6.6-0007): field 2 is operand 0's dtype, so the first sub-key's dtype MUST equal it.
    if operands.first().map(|o| o.dtype) != Some(f[2]) {
        return Err(KeyDecline::PrimaryDtypeMismatch);
    }
    let reduce = parse_reduce(f[8])?;
    // §6.6-0017: a non-`-` reduce field is valid IFF the cell is a reduction cell
    // (`cell_class == rdc`); reject any other class carrying one, and an `rdc` cell
    // carrying none (the empty reduced set is the not-a-reduction case, §6.6-0009).
    // This class GATE precedes mask validation below: a non-`rdc` cell that carries ANY
    // non-`-` value is a gating violation regardless of whether that value would be a
    // well-formed mask, so it reports ReduceNotGatedToRdc, not a mask-shape decline.
    if f[1] != "rdc" && reduce != Reduce::None {
        return Err(KeyDecline::ReduceNotGatedToRdc);
    }
    if f[1] == "rdc" && reduce == Reduce::None {
        return Err(KeyDecline::RdcWithoutReduce);
    }
    // §6.6-0009 / §6.7-0005: for a cell that legitimately reduces, an `x<hh>` bitmask
    // whose reduced set has a canonical `-`/`rall`/`rlast` encoding for this `rank`
    // overloads a sentinel and MUST decline (NonCanonicalReduceField); a bit ≥ rank is
    // out-of-range (BadReduceField, §6.7-0009). Runs AFTER the gate so a non-`rdc` cell
    // reports the gating decline rather than a mask-shape decline.
    validate_reduce_mask(&reduce, rank)?;
    // §6.6-0009: a rank-0 (scalar) cell has no iteration-frame axis to reduce, so it admits
    // ONLY `-`. `validate_reduce_mask` above already rejects every `x<hh>` at rank 0, but the
    // `rall`/`rlast` SENTINELS are not `Reduce::Subset` and bypass it — reject them here. They
    // split on §6.6-0009's real-set-vs-cannot-exist axis, NOT to the same code:
    //   * `rall` = the full set of ZERO axes, which *is* the empty set — a real set spelled
    //     wrong that `-` owns → NonCanonicalReduceField (exactly `x00`'s shape);
    //   * `rlast` = a lone innermost axis that does not exist at rank 0 — a set that cannot
    //     exist for the rank → BadReduceField (exactly `x04@r2`'s out-of-range shape).
    // (Placed after the §6.6-0017 class gate, so a non-`rdc` cell still reports the gating
    // decline, and after `validate_reduce_mask`, so an `x<hh>` keeps its mask-specific code.)
    if rank == 0 {
        match reduce {
            Reduce::All => return Err(KeyDecline::NonCanonicalReduceField),
            Reduce::Trailing => return Err(KeyDecline::BadReduceField),
            // `None` is the one valid rank-0 reduce; `Subset` was already resolved by
            // `validate_reduce_mask` above (it never reaches here at rank 0).
            Reduce::None | Reduce::Subset(_) => {}
        }
    }
    // §6.6-0009 (CireSnave 2026-12-17, board 677 item 894 "A"): at rank 1 the lone innermost axis IS
    // the full set, and `rall` owns it, so `rlast` there is a real set spelled wrong, the same
    // sentinel overload as `x01` at rank 1: NonCanonicalReduceField.
    if rank == 1 && reduce == Reduce::Trailing {
        return Err(KeyDecline::NonCanonicalReduceField);
    }
    // The optional-trailing field 9 (present iff 10 fields) is dispatched by the
    // cell class (§6.7-0013): a `ctr` cell spells the dense-contraction group, any
    // other cell the non-contraction `(acc+mp)` precision field. The two never
    // coexist, so the nine-or-ten-field count is resolved unambiguously by f[1].
    let mut contraction = None;
    let mut acc_mp = None;
    if f.len() == 10 {
        if f[1] == "ctr" {
            contraction = Some(parse_contraction(f[9])?);
        } else {
            acc_mp = Some(parse_acc_mp(f[9], f[2])?);
        }
    }
    // §6.6-0010: the contraction field is present IFF the cell is a dense-contraction
    // cell (`cell_class == ctr`). A `ctr` cell missing field 9 is caught here (the
    // dispatch above left `contraction == None`); a non-`ctr` cell never sets it.
    if (f[1] == "ctr") != contraction.is_some() {
        return Err(KeyDecline::ContractionPresenceMismatch);
    }
    // sk8 (§6.6-0015): the contraction coordinates restate dtypes the sub-keys carry, so each of `<wdt>`,
    // `<out>` and `<sdt>` MUST be the dtype of some operand sub-key. (`<acc>` is not an operand dtype.)
    if let Some(c) = &contraction {
        let carried = |d: &str| operands.iter().any(|o| o.dtype == d);
        if !carried(&c.wdt) || !carried(&c.out) || c.sdt.as_deref().is_some_and(|d| !carried(d)) {
            return Err(KeyDecline::OperandDtypeDisagrees);
        }
    }
    Ok(StructureKey {
        cell_class: f[1].to_string(),
        dtype: f[2].to_string(),
        target: f[3].to_string(),
        index_width: f[4].to_string(),
        work_class,
        rank,
        operands,
        reduce,
        contraction,
        acc_mp,
    })
}

// ---- reference derivations: layout / divisibility / index-width / axis order ----
// These are the from-scratch reference derivations for the cell-level facts that
// feed the per-operand sub-key (§6.5) under the outermost-first axis convention
// (§6.3-0011). They take raw `extents` (elements) and signed `strides`
// (§6.3-0003) and reproduce the spec-pinned classification.

/// §6.3-0011: axes are ordered **outermost-first** — axis `0` is outermost and
/// axis `rank-1` is innermost. The innermost active axis is therefore the highest
/// active axis index. Returns `None` for a rank-0 (scalar) operand, which has no
/// axis. A column-major reader that treats axis `0` as innermost returns `Some(0)`
/// and is caught here.
#[must_use]
pub fn innermost_active_axis(rank: usize) -> Option<usize> {
    rank.checked_sub(1)
}

/// §6.5-0012: the inner-extent divisibility bucket from the innermost active axis
/// (§6.3-0011) extent `E` (in **elements**). `d16` iff `E >= 16 && E % 16 == 0`;
/// else `d8` iff `E >= 8 && E % 8 == 0`; else `d4` iff `E >= 4 && E % 4 == 0`;
/// else `d2` iff `E >= 2 && E % 2 == 0`; else `da` (odd `E`, `E == 1`, `E == 0`).
/// The `E >= N` guard is load-bearing: without it `E == 0` (`0 % 16 == 0`) would
/// mis-bucket a zero-extent axis as `d16`.
#[must_use]
pub fn derive_div_bucket(inner_extent: i64) -> DivBucket {
    let e = inner_extent;
    if e >= 16 && e % 16 == 0 {
        DivBucket::D16
    } else if e >= 8 && e % 8 == 0 {
        DivBucket::D8
    } else if e >= 4 && e % 4 == 0 {
        DivBucket::D4
    } else if e >= 2 && e % 2 == 0 {
        DivBucket::D2
    } else {
        DivBucket::Da
    }
}

/// §6.5-0012 applied over an operand's `extents`: buckets the innermost active
/// axis, i.e. axis `rank-1` = the **last** extent (§6.3-0011). A column-major
/// reader that buckets `extents[0]` disagrees on any non-square extent tuple. A
/// rank-0 operand (empty `extents`) has no inner axis and buckets `da`.
#[must_use]
pub fn derive_div_bucket_of(extents: &[i64]) -> DivBucket {
    match extents.last() {
        Some(&e) => derive_div_bucket(e),
        None => DivBucket::Da,
    }
}

/// §6.5-0011: the maximum touched element offset of a **single** operand — the sum
/// over its active non-broadcast axes of `|stride| * (extent - 1)`, in element
/// units. A broadcast axis (stride `0`) contributes `0`. The `(extent - 1)` term
/// is load-bearing: `(extent)` would over-count by `|stride|` per axis and can push
/// a boundary operand from `ix32` to `ix64`.
#[must_use]
pub fn operand_touched_offset(extents: &[i64], strides: &[i64]) -> i64 {
    extents
        .iter()
        .zip(strides.iter())
        .map(|(&e, &s)| if s == 0 { 0 } else { s.abs() * (e - 1) })
        .sum()
}

/// §6.5-0011 + §6.5-0005: the maximum touched element offset over **all** operands,
/// then the index-width token — `ix32` iff that maximum is `< 2^31`, else `ix64`
/// (the boundary is exclusive: exactly `2^31` is `ix64`).
#[must_use]
pub fn derive_index_width(operands: &[(&[i64], &[i64])]) -> &'static str {
    let max_off = operands
        .iter()
        .map(|&(e, s)| operand_touched_offset(e, s))
        .max()
        .unwrap_or(0);
    if max_off < (1i64 << 31) {
        "ix32"
    } else {
        "ix64"
    }
}

/// §6.6-0019: the weight dtype of a dense-contraction (`ctr`) cell — the `<wdt>`
/// contraction coordinate (§6.7-0006). The weight operand is identified by the
/// caller's role hint (§6.6-0012), NEVER by operand position (§6.6-0014's canonical
/// order is call order, not a semantic role assignment) and never by an operand's
/// dtype: an operand order such as `[weight, weight_scale, activation]` puts a scale
/// at position 1, so a fixed-position read would name the wrong type (`f8e8m0` where
/// `i4` is meant). `weight_slot` is the caller-hinted index into `operand_dtypes`.
#[must_use]
pub fn derive_weight_dtype<'a>(operand_dtypes: &[&'a str], weight_slot: usize) -> &'a str {
    operand_dtypes.get(weight_slot).copied().unwrap_or_else(|| {
        panic!(
            "§6.6-0019: weight-role hint slot {weight_slot} is out of range for {} \
             operand(s) — the caller's role hint must name an existing operand",
            operand_dtypes.len()
        )
    })
}

/// §6.6-0022: the scale dtype of a quantized dense-contraction (`ctr`) cell — the
/// optional `q<dtype>` contraction coordinate (§6.7-0006). The scale operand is identified
/// by the caller's role hint (§6.6-0012), never by position or by dtype (as for the weight,
/// §6.6-0019). `None` (no scale operand designated) derives a key with no `q` component.
/// `scale_slot` is the caller-hinted index into `operand_dtypes`.
#[must_use]
pub fn derive_scale_dtype<'a>(operand_dtypes: &[&'a str], scale_slot: Option<usize>) -> Option<&'a str> {
    scale_slot.map(|slot| {
        operand_dtypes.get(slot).copied().unwrap_or_else(|| {
            panic!(
                "§6.6-0022: scale-role hint slot {slot} is out of range for {} operand(s) —                  the caller's role hint must name an existing operand",
                operand_dtypes.len()
            )
        })
    })
}

/// §6.5-0008: the contraction size class of one extent (`≤ 8` tiny, `9..=128` small,
/// `129..=2048` mid, `> 2048` large).
#[must_use]
pub fn size_class_of(extent: i64) -> SizeClass {
    match extent {
        ..=8 => SizeClass::Tiny,
        9..=128 => SizeClass::Small,
        129..=2048 => SizeClass::Medium,
        _ => SizeClass::Large,
    }
}

/// A typed decline from [`derive_batch_class`] (§6.6-0023, §7.1-0002): a malformed batch-axis
/// role hint is never silently ignored or dropped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatchRoleDecline {
    /// A batch axis is not an iteration-frame axis.
    AxisOutOfRange,
    /// The same axis is listed twice in the batch set.
    DuplicateAxis,
    /// A batch axis is also an M, N or K axis.
    OverlapsContractionRole,
    /// A batch axis is absent from the output operand.
    NotInOutput,
    /// A batch axis has an extent below 1.
    NonPositiveExtent,
}

impl BatchRoleDecline {
    /// The stable wire spelling of the decline.
    #[must_use]
    pub fn wire(&self) -> &'static str {
        match self {
            Self::AxisOutOfRange => "BatchAxisOutOfRange",
            Self::DuplicateAxis => "BatchAxisDuplicate",
            Self::OverlapsContractionRole => "BatchAxisOverlapsContractionRole",
            Self::NotInOutput => "BatchAxisNotInOutput",
            Self::NonPositiveExtent => "BatchAxisNonPositiveExtent",
        }
    }
}

/// §6.6-0023: the `b<class>` coordinate of a dense-contraction (`ctr`) cell, from the caller's
/// batch-axis role hint. The batch axes are declared, never inferred from rank, position or
/// extent (as for the weight, §6.6-0019). The cell is batched **iff** `batch_axes` is non-empty
/// (so a declared axis of extent 1 is batched), and the class is that of the **product** of the
/// batch extents (§6.5-0008). `frame_extents` are the iteration-frame (frame-max, §6.6-0013)
/// extents; `mnk_axes` are the M, N, K axes (§6.6-0016); `out_axes` are the frame axes the
/// output operand covers.
///
/// # Errors
/// A [`BatchRoleDecline`] when a batch axis is out of range, duplicated, shared with an M/N/K
/// axis, absent from the output, or of extent below 1.
pub fn derive_batch_class(
    frame_extents: &[i64],
    batch_axes: &[usize],
    mnk_axes: &[usize],
    out_axes: &[usize],
) -> Result<Option<SizeClass>, BatchRoleDecline> {
    let mut product: i64 = 1;
    for (i, &axis) in batch_axes.iter().enumerate() {
        let extent = *frame_extents.get(axis).ok_or(BatchRoleDecline::AxisOutOfRange)?;
        if batch_axes[..i].contains(&axis) {
            return Err(BatchRoleDecline::DuplicateAxis);
        }
        if mnk_axes.contains(&axis) {
            return Err(BatchRoleDecline::OverlapsContractionRole);
        }
        if !out_axes.contains(&axis) {
            return Err(BatchRoleDecline::NotInOutput);
        }
        if extent < 1 {
            return Err(BatchRoleDecline::NonPositiveExtent);
        }
        product = product.saturating_mul(extent);
    }
    Ok((!batch_axes.is_empty()).then(|| size_class_of(product)))
}

/// §6.5-0010 + §6.6-0013: the work-class **total element count** — the product,
/// over the iteration-frame axes, of each axis's iteration-frame extent, where the
/// iteration-frame extent of an axis is the **maximum extent across operands** at
/// that axis (**frame-max**, §6.6-0013), NOT the output operand's extent. Operands
/// are **right-aligned** to the iteration rank (`= max operand rank`): an operand of
/// rank `r` covers frame axes `[iteration_rank − r, iteration_rank − 1]` and is
/// broadcast (contributes extent `1`) on any lower frame axis. `operands` is the
/// per-operand extent vectors, outermost-first.
///
/// This is the ruled reading (KISS #82 finding 2, 2026-07-23): the output-frame
/// reading — product of the output operand's extents only — is NOT used, because it
/// drops the contracted `K` axis of a `ctr` cell and so cannot distinguish `K = 64`
/// from `K = 65536`. For a `ctr` cell whose output is much smaller than the frame
/// (e.g. `lhs[8,4096] · rhs[4096,8] → out[8,8]`) the two readings land in different
/// work-class buckets; this function implements frame-max.
#[must_use]
pub fn work_class_element_count(operands: &[&[i64]]) -> i64 {
    let iteration_rank = operands.iter().map(|e| e.len()).max().unwrap_or(0);
    (0..iteration_rank)
        .map(|j| {
            // per frame axis j (outermost-first): max extent across operands that
            // cover it under right-alignment; an operand not covering j broadcasts (1).
            operands
                .iter()
                .map(|e| {
                    let offset = iteration_rank - e.len(); // e's axes start at frame axis `offset`
                    if j < offset { 1 } else { e[j - offset] }
                })
                .max()
                .unwrap_or(1)
        })
        .product()
}

/// §6.5-0010 + §6.5-0007: derive the `work_class` from the frame-max total element
/// count ([`work_class_element_count`]) via the §6.5-0007 boundaries — `warp` iff
/// `count ≤ 32`, `block` iff `count ≤ 1024`, else `grid`.
#[must_use]
pub fn derive_work_class(operands: &[&[i64]]) -> WorkClass {
    match work_class_element_count(operands) {
        c if c <= 32 => WorkClass::Warp,
        c if c <= 1024 => WorkClass::Block,
        _ => WorkClass::Grid,
    }
}

/// §6.5-0002: derive the `layout_tag` from `extents` and `strides` using
/// `|stride|` (a fully reversed view is `contiguous`; the reversal is captured only
/// by the flipped flag, §6.6-0007). Axes are outermost-first (§6.3-0011); the
/// active **non-unit** axes (extent neither `0` nor `1`) are visited innermost-first.
/// **(1)** `broadcast` if any axis of extent `> 1` has stride `0`. **(2)** else
/// `contiguous` if, with a running product `P = 1` visited innermost->outermost,
/// `|stride|` equals `P` immediately before `P *= extent` for every active non-unit
/// axis (an empty product — no non-unit axis — is `contiguous`). **(3)** else
/// `inner-contiguous` if the innermost active non-unit axis has `|stride| == 1`.
/// **(4)** else `strided`.
#[must_use]
pub fn derive_layout_tag(extents: &[i64], strides: &[i64]) -> Contig {
    // (1) broadcast: any axis of extent > 1 with stride 0.
    for (&e, &s) in extents.iter().zip(strides.iter()) {
        if e > 1 && s == 0 {
            return Contig::Broadcast;
        }
    }
    // active non-unit axes (extent neither 0 nor 1), in natural outermost-first order.
    let nonunit: Vec<(i64, i64)> = extents
        .iter()
        .zip(strides.iter())
        .filter(|&(&e, _)| e != 0 && e != 1)
        .map(|(&e, &s)| (e, s))
        .collect();
    // (2) contiguous: |stride| == running product P, visited innermost->outermost.
    // The empty product (no non-unit axis) satisfies this and is contiguous.
    let mut p: i64 = 1;
    let mut contiguous = true;
    for &(e, s) in nonunit.iter().rev() {
        if s.abs() != p {
            contiguous = false;
            break;
        }
        p *= e;
    }
    if contiguous {
        return Contig::Contiguous;
    }
    // (3) inner-contiguous: innermost active non-unit axis (the last) has |stride| == 1.
    if let Some(&(_, s)) = nonunit.last() {
        if s.abs() == 1 {
            return Contig::InnerContiguous;
        }
    }
    // (4) strided.
    Contig::Strided
}

/// §6.6-0008 + §6.6-0013: the **broadcast-axis mask** of a single operand — a bitmask
/// over iteration-frame axes (§6.6-0013), bit `i` set iff iteration-frame axis `i`
/// has extent `> 1` **and** this operand's stride along it is `0` (the operand
/// broadcasts along that axis). Bit `i` denotes frame axis `i` outermost-first
/// (§6.3-0011), LSB = axis `0`; the mask is bounded by `MAX_RANK` (8) so a single
/// byte suffices (a rank beyond `MAX_RANK` is a separate §6.4-0001 violation and its
/// overflow axes never set a bit). `extents`/`strides` are this operand's per-axis
/// vectors, outermost-first.
///
/// The `extent > 1` guard is load-bearing and NOT interchangeable with "any stride
/// `0` sets the bit": a **size-1 axis legitimately carries stride `0`** in nearly
/// every framework (there is nothing to walk), yet it is not a broadcast and MUST NOT
/// set a bit. Only a genuine broadcast — a real (`extent > 1`) axis the operand
/// refuses to walk (`stride == 0`) — sets one. This is the identical predicate
/// [`derive_layout_tag`] uses for its part-(1) `broadcast` classification, applied
/// per-axis to yield the mask; so **for ranks ≤ `MAX_RANK`** a non-empty mask iff
/// `derive_layout_tag` is `Broadcast`. Beyond `MAX_RANK` this mask saturates at the
/// low `MAX_RANK` bits while `derive_layout_tag` still considers the overflow axes, so
/// the equivalence is stated only up to `MAX_RANK`.
#[must_use]
pub fn derive_bcast_mask(extents: &[i64], strides: &[i64]) -> u8 {
    let mut mask: u8 = 0;
    for (i, (&e, &s)) in extents.iter().zip(strides.iter()).enumerate() {
        if i >= MAX_RANK as usize {
            break; // bounded by MAX_RANK so the mask fits one byte.
        }
        // broadcast iff a REAL (extent > 1) axis is walked with stride 0; a size-1
        // axis (e == 1) carries stride 0 legitimately and MUST NOT set the bit.
        if e > 1 && s == 0 {
            mask |= 1u8 << i;
        }
    }
    mask
}

/// The four **scale** dtypes (§6.1-0013 the two MX scales, §6.1-0020 and -0022 the unsigned NVFP4 scales). Neither is an element value dtype, so
/// neither is a valid operand-0 / primary dtype (§6.6-0022).
pub const SCALE_DTYPES: [&str; 4] = ["f8e8m0", "f8e6m2", "f8ue4m3", "f8ue5m3"];

/// §6.6-0005 + §6.6-0022: `structure_key.dtype` is operand-0's dtype, where operand-0
/// is fixed by the canonical operand order (§6.6-0014) — and a derivation whose
/// operand 0 is a scale-type dtype (`f8e8m0` / `f8e6m2`, §6.1-0013) **declines**
/// (`None`): it MUST NOT emit the scale's spelling and MUST NOT substitute another
/// operand's dtype. A scale at any NON-zero position is untouched (a quantized-GEMM
/// operand list `[weight, weight_scale, activation]` has primary dtype = the weight's).
/// An empty operand list has no operand 0 and also declines.
#[must_use]
pub fn derive_primary_dtype<'a>(operand_dtypes: &[&'a str]) -> Option<&'a str> {
    let first = *operand_dtypes.first()?;
    if SCALE_DTYPES.contains(&first) {
        None
    } else {
        Some(first)
    }
}

/// §6.5-0014(a) + §6.6-0013: the **frame-padded view** of an operand, used for the
/// broadcast-axis mask only (never the layout, §6.5-0014(b)) — its own axes
/// right-aligned to the iteration `frame` (outermost-first extents), preceded by
/// `frame.len() - extents.len()` leading padded axes, each taking the iteration-frame
/// extent at that axis and stride `0`. An operand of rank `>=` the frame rank is
/// returned unchanged. (The frame is the per-axis maximum extent across operands,
/// §6.5-0010; the caller supplies it.)
#[must_use]
pub fn frame_padded_view(extents: &[i64], strides: &[i64], frame: &[i64]) -> (Vec<i64>, Vec<i64>) {
    let off = frame.len().saturating_sub(extents.len());
    let mut e: Vec<i64> = frame[..off].to_vec();
    let mut s: Vec<i64> = vec![0; off];
    e.extend_from_slice(extents);
    s.extend_from_slice(strides);
    (e, s)
}

// §6.5-0014(b): the `layout_tag` of an operand in an iteration frame is derived from
// the operand's **own** axes only — there is deliberately no frame-taking layout
// function: a padded axis (§6.6-0013) never contributes, so call [`derive_layout_tag`]
// on the operand's own `extents`/`strides`. A lower-rank operand is therefore `broadcast`
// only for a broadcast axis it itself has; its frame broadcasting shows in the mask
// ([`derive_bcast_mask_in_frame`]) alone.

/// §6.5-0014 + §6.6-0008: the broadcast-axis mask of an operand in iteration `frame`
/// — bit `i` (frame axis `i`, outermost-first) is set iff the **frame** extent at axis
/// `i` is `> 1` and the operand's stride along it is `0`, where a padded axis (§6.5-0014)
/// has stride `0` and **so does an own axis of extent `1`, whatever stride the descriptor
/// records for it** (sk5, #520: the stride of a unit axis is never stepped, so the bit
/// must not depend on it). §6.6-0008 keys the extent test on the iteration-frame axis,
/// not on the operand's own extent. Bounded by `MAX_RANK` so a byte suffices.
#[must_use]
pub fn derive_bcast_mask_in_frame(extents: &[i64], strides: &[i64], frame: &[i64]) -> u8 {
    let (e, s) = frame_padded_view(extents, strides, frame);
    let mut mask: u8 = 0;
    for (i, ((&fe, &st), &oe)) in frame.iter().zip(s.iter()).zip(e.iter()).enumerate() {
        if i >= MAX_RANK as usize {
            break;
        }
        // `oe` is the operand's own extent on an own axis (the frame extent on a padded
        // one, whose stride is already `0`): an own extent of `1` is stride `0` here.
        if fe > 1 && (st == 0 || oe == 1) {
            mask |= 1u8 << i;
        }
    }
    mask
}

// ---- §6.5-0015: the cell-class derivation -------------------------------------

/// How an operand is used by the cell (§6.6-0014): an input, an output, or an
/// **in-place** operand that is both read and written (listed once, as an input).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperandUse {
    Input,
    Output,
    InPlace,
}

/// The three **caller-declared facts** the cell class is derived from (§6.5-0015):
/// facts of the invocation, never a family label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DeclaredFacts {
    /// The M/N/K axis roles are declared (§6.6-0016).
    pub contraction_roles: bool,
    /// The index-operand slot is declared (§6.6-0012; KISS-OPS §6.11-0012).
    pub index_role: bool,
    /// The declared reduced-axis set is non-empty (§6.6-0009).
    pub reduced_axes_nonempty: bool,
}

/// §6.5-0015: derive the cell class from the operands (use + own extents, outermost
/// first) and the declared facts. The first rule that holds decides: `ctr`, `ndx`,
/// `rdc`, then `ew<n>` for a **pointwise** cell with `1 <= n <= 3` input operands, else
/// `oth`. The derivation reads descriptor facts and the three declared facts only —
/// never an op name or an op family.
///
/// *Pointwise*: at every iteration-frame axis every operand's extent (its own, or `1` at
/// an axis it does not have) is `1` or the frame extent (§6.5-0010, the per-axis maximum
/// across operands), and every **written** operand (output or in-place) has the frame
/// extent at every frame axis and the iteration rank.
#[must_use]
pub fn derive_cell_class(operands: &[(OperandUse, &[i64])], facts: DeclaredFacts) -> &'static str {
    if facts.contraction_roles {
        return "ctr";
    }
    if facts.index_role {
        return "ndx";
    }
    if facts.reduced_axes_nonempty {
        return "rdc";
    }
    let n_in = operands
        .iter()
        .filter(|(u, _)| matches!(u, OperandUse::Input | OperandUse::InPlace))
        .count();
    if !(1..=3).contains(&n_in) {
        return "oth";
    }
    let rank = operands.iter().map(|(_, e)| e.len()).max().unwrap_or(0);
    // frame extent per axis = per-axis maximum across operands (right-aligned, pad = 1).
    let at = |e: &[i64], axis: usize| -> i64 {
        let off = rank - e.len();
        if axis < off { 1 } else { e[axis - off] }
    };
    let frame: Vec<i64> = (0..rank)
        .map(|a| operands.iter().map(|(_, e)| at(e, a)).max().unwrap_or(1))
        .collect();
    for (u, e) in operands {
        let written = matches!(u, OperandUse::Output | OperandUse::InPlace);
        if written && e.len() != rank {
            return "oth";
        }
        for (a, &fe) in frame.iter().enumerate() {
            let oe = at(e, a);
            let ok = if written { oe == fe } else { oe == 1 || oe == fe };
            if !ok {
                return "oth";
            }
        }
    }
    match n_in {
        1 => "ew1",
        2 => "ew2",
        _ => "ew3",
    }
}
