// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reference encoder/decoder for the KISS-Announce 56-byte handshake envelope
//! (Announce §6.1), plus the hard-reject reader discipline (§6.2).
//!
//! Fixed-size POD, all multi-byte fields little-endian. Layout (§6.1):
//! ```text
//!   0  4  magic            u32 LE  == 0x4D414553 ("SEAM", wire 53 45 41 4D)
//!   4  1  envelope_version u8      1
//!   5  3  reserved0        u8[3]   MBZ
//!   8  2  profiles_len     u16 LE  <= 16
//!  10 32  profiles         u16[16] live entries >=1 ascending, trailing 0
//!  42  6  reserved1        u8[6]   MBZ
//!  48  8  capabilities     u64 LE
//!         total            56 bytes
//! ```

/// The envelope magic (§6.1-0004): the u32-LE value of wire bytes `53 45 41 4D`.
pub const MAGIC: u32 = 0x4D41_4553;
/// The fixed envelope length (§6.1-0001).
pub const ENVELOPE_LEN: usize = 56;
/// The maximum number of live profiles (§6.1-0007).
pub const MAX_PROFILES: usize = 16;
/// The FEAT-axis capability bit reserved by name for the optional artifact signing/attestation extension
/// (§7.2-0011): no meaning is assigned, so a producer writes zero to it.
pub const FEAT_ARTIFACT_ATTESTATION_BIT: u32 = 34;
/// The maximum contract-response payload byte-length (§6.4-0004): 2^24 = 16 MiB. **A proposed value:**
/// no producer measurement exists (the Fuel and Baracuda lanes produce no response payload today).
pub const MAX_CONTRACT_PAYLOAD_LEN: u32 = 1 << 24;

/// A decoded handshake envelope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Envelope {
    pub envelope_version: u8,
    pub profiles: Vec<u16>,
    pub capabilities: u64,
}

/// A typed decline from the POD reader (§6.2 hard-reject; never a panic).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnnounceDecline {
    WrongLength { got: usize },
    BadMagic { got: u32 },
    UnsupportedVersion { got: u8 },
    ReservedNonZero { region: &'static str },
    ProfilesLenOverflow { got: u16 },
    ZeroLiveProfile,
    ProfilesNotStrictlyAscending,
    TrailingProfileNonZero,
    /// Version negotiation found no profile common to both live-profile sets (§7.1-0002).
    NoMutualProfile,
    /// A 4-byte message tag did not match the expected code (§2.4, §6.3-0011, §6.4).
    BadTag { region: &'static str, got: u32 },
    /// An availability list carried an unsupported `list_version` (§6.3-0012).
    ListVersionUnsupported { got: u8 },
    /// Input ended before a fixed-width field could be read — the truncation guard
    /// that keeps a reader from an out-of-bounds slice (§6.4-0006).
    Truncated { region: &'static str },
    /// A declared `structure_key` byte-length fell outside `[1, 4096]` (§6.3-0009, §6.4-0001).
    StructureKeyLenOutOfRange { got: u32 },
    /// A declared `record_count` exceeded `MAX_AVAILABILITY_RECORDS` (§6.3-0010).
    RecordCountOverflow { got: u32 },
    /// A declared `op_identity` byte-length fell outside `[1, 4096]` (§6.3-0013, §6.4-0001).
    OpIdentityLenOutOfRange { got: u32 },
    /// A `revision_present` flag was neither `0` nor `1` (§6.4-0001).
    BadRevisionPresent { got: u8 },
    /// A `revision_hash` length byte outside `[MIN_REVISION_HASH_LEN, MAX_REVISION_HASH_LEN]` (§6.3-0003).
    RevisionHashLenOutOfRange { got: u8 },
    /// A contract response's declared payload byte-length exceeded `MAX_CONTRACT_PAYLOAD_LEN`
    /// (§6.4-0004, §6.2-0014).
    PayloadLenOutOfRange { got: u32 },
    /// The always-present correlation field's length byte was neither `0` nor `8` (§6.4-0013).
    BadCorrelationLen { got: u8 },
    /// A device response's `device_count` exceeded `MAX_DEVICES` (§6.6-0004).
    DeviceCountOverflow { got: u32 },
    /// A `device_id` byte-length fell outside `[1, 4096]` (§6.6-0006).
    DeviceIdLenOutOfRange { got: u32 },
    /// A token's length byte was 0 (§6.6-0006).
    TokenLenOutOfRange { region: &'static str, got: u8 },
    /// A dtype set's count exceeded 64 (§6.6-0006).
    SetCountOverflow { region: &'static str, got: u8 },
    /// An accuracy count exceeded `MAX_ACCURACY_RECORDS` (§6.6-0008).
    AccuracyCountOverflow { got: u32 },
    /// An `unnamed_count` exceeded `MAX_UNNAMED_TYPES` (§6.6-0011).
    UnnamedCountOverflow { got: u32 },
    /// An unnamed-type identifier length was `0` or above `MAX_UNNAMED_ID_LEN` (§6.6-0011).
    UnnamedLenOutOfRange { got: u32 },
    /// A `math_fidelity` byte was neither 1 nor 2 (§6.6-0008).
    BadMathFidelity { got: u8 },
    /// A `cooperative_launch` byte was neither 0 nor 1 (§6.6-0012).
    BadCooperativeLaunch { got: u8 },
    /// A token held a byte that is not printable ASCII, or a target was not `<ns>:<cap>` (§6.6-0006).
    TokenMalformed { region: &'static str },
    /// A dtype token is not in the Classify closed table (§6.6-0007).
    DtypeUnknown { region: &'static str },
    /// A dtype token is a reserved spelling, which Classify declines (§6.6-0007).
    DtypeReserved { region: &'static str },
    /// A dtype set was not strictly ascending bytewise (§6.6-0007).
    SetNotCanonical { region: &'static str },
    /// The device computes on a dtype it does not store (§6.6-0007).
    ComputeNotInStore { dtype: String },
    /// An accuracy record names a dtype the device does not compute on (§6.6-0007).
    AccuracyDtypeNotComputable { dtype: String },
    /// Accuracy records were not strictly ascending by `(op, math_fidelity, dtype)` (§6.6-0008).
    AccuracyNotCanonical,
}

// ---- §6.3 Availability list + §6.4 contract-query frames ---------------------
//
// Every 4-character code is four ASCII bytes in wire order (first char at the
// lowest offset); reading those same four bytes as a little-endian u32 yields the
// numeric constant (§2.4). We store the u32 and serialize with `to_le_bytes()`,
// exactly as the envelope `MAGIC` does — so a big-endian (`htonl` reflex) tag
// write is a *wrong* implementation the golden vectors catch.

/// Availability-list tag `SAVL` (§2.4, §6.3-0011): wire bytes `53 41 56 4C`.
pub const SAVL: u32 = 0x4C56_4153;
/// Contract-query request tag `CYRQ` (§2.4, §6.4-0001): wire bytes `43 59 52 51`.
pub const CYRQ: u32 = 0x5152_5943;
/// Contract response tag `CRSP` (§2.4, §6.4-0004): wire bytes `43 52 53 50`.
pub const CRSP: u32 = 0x5053_5243;
/// Decline response tag `CDEC` (§2.4, §6.4-0007): wire bytes `43 44 45 43`.
pub const CDEC: u32 = 0x4345_4443;

/// Inclusive upper bound on a `structure_key` byte-length (§6.3-0009, §6.4-0001).
pub const MAX_STRUCTURE_KEY_LEN: u32 = 4096;
/// Inclusive upper bound on an `op_identity` byte-length (§6.3-0013, §6.4-0001).
pub const MAX_OP_IDENTITY_LEN: u32 = 4096;
/// Bounds on a `revision_hash`, written as a 1-byte length then that many bytes (§6.3-0003).
pub const MIN_REVISION_HASH_LEN: u8 = 8;
pub const MAX_REVISION_HASH_LEN: u8 = 64;
/// The `list_version` a producer writes and a reader accepts (§6.3-0012); `1` and `2` are retired.
pub const LIST_VERSION: u8 = 3;
/// Upper bound on an availability list's `record_count` (§6.3-0010, `2^20`).
pub const MAX_AVAILABILITY_RECORDS: u32 = 1 << 20;

/// The pinned little-endian u32 `decline_code` values (§6.4-0009).
pub mod decline_code {
    pub const UNKNOWN_STRUCTURE_KEY: u32 = 0x0000_0001;
    pub const CANNOT_PROVISION: u32 = 0x0000_0002;
    pub const MALFORMED_REQUEST: u32 = 0x0000_0003;
    pub const QUERY_NOT_SUPPORTED: u32 = 0x0000_0004;
    pub const VERSION_UNSUPPORTED: u32 = 0x0000_0005;
    pub const UNKNOWN_REVISION: u32 = 0x0000_0006;
}

/// One availability record: the identity triple `(structure_key, op_identity,
/// revision_hash)` and nothing else (§6.3-0001). `op_identity` is an opaque,
/// length-delimited KISS-Contract Identity `op_identity` (§6.3-0013); `revision_hash`
/// is an opaque 8 to 64 byte label written with a 1-byte length (§6.3-0003).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvailabilityRecord {
    pub structure_key: Vec<u8>,
    pub op_identity: Vec<u8>,
    pub revision_hash: Vec<u8>,
}

/// A decoded availability list (§6.3): tag, `list_version` block, `record_count`,
/// then the records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvailabilityList {
    pub list_version: u8,
    pub records: Vec<AvailabilityRecord>,
}

impl AvailabilityList {
    /// Serialize per §6.3-0011/§6.3-0012/§6.3-0005:
    /// `SAVL` tag, `list_version` (1 byte) + 3 MBZ bytes, u32-LE `record_count`,
    /// then each record as {u32-LE `structure_key` length, key bytes, u32-LE
    /// `op_identity` length, op_identity bytes, 1-byte `revision_hash` length, `revision_hash` bytes}. All
    /// multi-byte fields little-endian.
    pub fn encode(&self) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(&SAVL.to_le_bytes()); // [0] tag  (LE => 53 41 56 4C)
        b.push(self.list_version); // [4] list_version
        b.extend_from_slice(&[0u8; 3]); // [5] 3 MBZ bytes
        b.extend_from_slice(&(self.records.len() as u32).to_le_bytes()); // [8] record_count
        for r in &self.records {
            b.extend_from_slice(&(r.structure_key.len() as u32).to_le_bytes()); // u32-LE key_len
            b.extend_from_slice(&r.structure_key);
            b.extend_from_slice(&(r.op_identity.len() as u32).to_le_bytes()); // u32-LE op_identity len
            b.extend_from_slice(&r.op_identity);
            write_revision_hash(&mut b, &r.revision_hash);
        }
        b
    }
}

/// Decode + hard-reject an availability list (§6.3). Every malformation yields a
/// typed decline; no panic, abort, or out-of-bounds read. The `record_count` is
/// *not* pre-allocated on (§6.3-0010): records are pushed as they are validated.
pub fn decode_availability_list(bytes: &[u8]) -> Result<AvailabilityList, AnnounceDecline> {
    // tag + list_version block = 8 bytes minimum
    if bytes.len() < 8 {
        return Err(AnnounceDecline::Truncated { region: "savl_header" });
    }
    let tag = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
    if tag != SAVL {
        return Err(AnnounceDecline::BadTag { region: "savl", got: tag });
    }
    let list_version = bytes[4];
    if list_version != LIST_VERSION {
        return Err(AnnounceDecline::ListVersionUnsupported { got: list_version });
    }
    if bytes[5..8] != [0, 0, 0] {
        return Err(AnnounceDecline::ReservedNonZero { region: "savl_mbz" });
    }
    if bytes.len() < 12 {
        return Err(AnnounceDecline::Truncated { region: "record_count" });
    }
    let record_count = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
    if record_count > MAX_AVAILABILITY_RECORDS {
        return Err(AnnounceDecline::RecordCountOverflow { got: record_count });
    }
    let mut off = 12usize;
    let mut records = Vec::new(); // NOT sized to record_count (§6.3-0010)
    for _ in 0..record_count {
        if bytes.len() < off + 4 {
            return Err(AnnounceDecline::Truncated { region: "key_len" });
        }
        let key_len = u32::from_le_bytes(bytes[off..off + 4].try_into().unwrap());
        off += 4;
        if key_len < 1 || key_len > MAX_STRUCTURE_KEY_LEN {
            return Err(AnnounceDecline::StructureKeyLenOutOfRange { got: key_len });
        }
        let key_len = key_len as usize;
        if bytes.len() < off + key_len {
            // checked before allocating on the unchecked length (§6.3-0009)
            return Err(AnnounceDecline::Truncated { region: "structure_key" });
        }
        let structure_key = bytes[off..off + key_len].to_vec();
        off += key_len;
        let (op_identity, next) = read_op_identity(bytes, off)?;
        off = next;
        let (revision_hash, next) = read_revision_hash(bytes, off)?;
        off = next;
        records.push(AvailabilityRecord { structure_key, op_identity, revision_hash });
    }
    Ok(AvailabilityList { list_version, records })
}

/// Write a `revision_hash` as a 1-byte length then the bytes (§6.3-0003). The length is the value's own;
/// a value outside `[8, 64]` is written as given and is declined by a reader.
pub(crate) fn write_revision_hash(b: &mut Vec<u8>, h: &[u8]) {
    b.push(h.len() as u8);
    b.extend_from_slice(h);
}

/// Read a `revision_hash` at `off` (§6.3-0003): a length byte in `[8, 64]`, then that many bytes. The length
/// is checked before any copy. Returns the bytes and the new offset.
pub(crate) fn read_revision_hash(bytes: &[u8], off: usize) -> Result<(Vec<u8>, usize), AnnounceDecline> {
    let len = *bytes.get(off).ok_or(AnnounceDecline::Truncated { region: "revision_hash_len" })?;
    if !(MIN_REVISION_HASH_LEN..=MAX_REVISION_HASH_LEN).contains(&len) {
        return Err(AnnounceDecline::RevisionHashLenOutOfRange { got: len });
    }
    let end = skip_fixed(bytes, off + 1, len as usize, "revision_hash")?;
    Ok((bytes[off + 1..end].to_vec(), end))
}

/// Read a u32-LE-length-delimited `op_identity` at `off` (§6.3-0013): the length is
/// checked against `[1, MAX_OP_IDENTITY_LEN]` and the remaining input before any
/// copy, so an unchecked length never allocates. Returns the bytes and the new offset.
fn read_op_identity(bytes: &[u8], mut off: usize) -> Result<(Vec<u8>, usize), AnnounceDecline> {
    if bytes.len() < off + 4 {
        return Err(AnnounceDecline::Truncated { region: "op_identity_len" });
    }
    let len = u32::from_le_bytes(bytes[off..off + 4].try_into().unwrap());
    off += 4;
    if !(1..=MAX_OP_IDENTITY_LEN).contains(&len) {
        return Err(AnnounceDecline::OpIdentityLenOutOfRange { got: len });
    }
    let len = len as usize;
    if bytes.len() < off + len {
        return Err(AnnounceDecline::Truncated { region: "op_identity" });
    }
    Ok((bytes[off..off + len].to_vec(), off + len))
}

/// The echoed `(structure_key, op_identity, revision_hash)` identity block shared by a
/// contract-query request (§6.4-0001) and a response (§6.4-0011): a u32-LE
/// `structure_key` length, the key bytes, a u32-LE `op_identity` length, the
/// op_identity bytes, a 1-byte `revision_present` flag, and — only when the flag is
/// `1` — the `revision_hash` (a 1-byte length, 8 to 64, then the bytes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    pub structure_key: Vec<u8>,
    pub op_identity: Vec<u8>,
    pub revision_hash: Option<Vec<u8>>,
    /// The always-present correlation field (§6.4-0013): `None` is spelled as the single byte `00`,
    /// `Some(id)` as `08` then the 8 id bytes.
    pub correlation: Option<CorrelationId>,
}

/// A request-correlation id (§6.4-0013): exactly 8 bytes.
pub type CorrelationId = [u8; 8];

/// The length byte of a present correlation id (§6.4-0013).
pub const CORRELATION_ID_LEN: u8 = 8;

impl Identity {
    pub(crate) fn encode_into(&self, b: &mut Vec<u8>) {
        b.extend_from_slice(&(self.structure_key.len() as u32).to_le_bytes());
        b.extend_from_slice(&self.structure_key);
        b.extend_from_slice(&(self.op_identity.len() as u32).to_le_bytes());
        b.extend_from_slice(&self.op_identity);
        b.push(if self.revision_hash.is_some() { 1 } else { 0 });
        if let Some(h) = &self.revision_hash {
            write_revision_hash(b, h);
        }
        // §6.4-0013: the correlation field is always present, a length byte then that many bytes
        match &self.correlation {
            None => b.push(0),
            Some(id) => {
                b.push(CORRELATION_ID_LEN);
                b.extend_from_slice(id);
            }
        }
    }

    /// Decode an identity block starting at `off`; returns the block and the new
    /// offset. Truncation and out-of-range length yield a typed decline, never a
    /// panic or OOB slice (§6.4-0006).
    pub(crate) fn decode_at(bytes: &[u8], mut off: usize) -> Result<(Identity, usize), AnnounceDecline> {
        if bytes.len() < off + 4 {
            return Err(AnnounceDecline::Truncated { region: "structure_key_len" });
        }
        let key_len = u32::from_le_bytes(bytes[off..off + 4].try_into().unwrap());
        off += 4;
        if key_len < 1 || key_len > MAX_STRUCTURE_KEY_LEN {
            return Err(AnnounceDecline::StructureKeyLenOutOfRange { got: key_len });
        }
        let key_len = key_len as usize;
        if bytes.len() < off + key_len {
            return Err(AnnounceDecline::Truncated { region: "structure_key" });
        }
        let structure_key = bytes[off..off + key_len].to_vec();
        off += key_len;
        let (op_identity, next) = read_op_identity(bytes, off)?;
        off = next;
        if bytes.len() < off + 1 {
            return Err(AnnounceDecline::Truncated { region: "revision_present" });
        }
        let revision_present = bytes[off];
        off += 1;
        // MUST be exactly 0 or 1 — never a truthy `flag != 0` test (§6.4-0001).
        if revision_present > 1 {
            return Err(AnnounceDecline::BadRevisionPresent { got: revision_present });
        }
        let revision_hash = if revision_present == 1 {
            let (h, next) = read_revision_hash(bytes, off)?;
            off = next;
            Some(h)
        } else {
            None
        };
        let (correlation, off) = read_correlation(bytes, off)?;
        Ok((Identity { structure_key, op_identity, revision_hash, correlation }, off))
    }
}

/// Read the always-present correlation field (§6.4-0013) at `off`: a length byte that MUST be `0` or `8`,
/// then that many bytes. Any other length, or too few bytes, is a typed decline.
pub(crate) fn read_correlation(bytes: &[u8], off: usize) -> Result<(Option<CorrelationId>, usize), AnnounceDecline> {
    let len = *bytes.get(off).ok_or(AnnounceDecline::Truncated { region: "correlation_len" })?;
    match len {
        0 => Ok((None, off + 1)),
        CORRELATION_ID_LEN => {
            let end = skip_fixed(bytes, off + 1, 8, "correlation_id")?;
            let mut id = [0u8; 8];
            id.copy_from_slice(&bytes[off + 1..end]);
            Ok((Some(id), end))
        }
        got => Err(AnnounceDecline::BadCorrelationLen { got }),
    }
}

/// A contract-query request (§6.4-0001): `CYRQ` tag then the identity block. A
/// request with no `op_identity` is not representable: a zero length is a typed
/// decline (§6.3-0013).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryRequest {
    pub identity: Identity,
}

impl QueryRequest {
    /// Serialize per §6.4-0001: `CYRQ` tag, u32-LE `structure_key` length, key
    /// bytes, u32-LE `op_identity` length, op_identity bytes, 1-byte `revision_present`, and the length-prefixed `revision_hash` (1 length byte, 8 to 64 bytes) iff present.
    pub fn encode(&self) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(&CYRQ.to_le_bytes());
        self.identity.encode_into(&mut b);
        b
    }
}

/// Decode + hard-reject a contract-query request (§6.4-0001, §6.4-0006). A
/// truncated request (e.g. cut off mid-`revision_hash`) yields a typed
/// [`AnnounceDecline::Truncated`] — never a panic or out-of-bounds slice.
pub fn decode_query_request(bytes: &[u8]) -> Result<QueryRequest, AnnounceDecline> {
    if bytes.len() < 4 {
        return Err(AnnounceDecline::Truncated { region: "cyrq_tag" });
    }
    let tag = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
    if tag != CYRQ {
        return Err(AnnounceDecline::BadTag { region: "cyrq", got: tag });
    }
    let (identity, _off) = Identity::decode_at(bytes, 4)?;
    Ok(QueryRequest { identity })
}

/// A contract response (§6.4-0004): `CRSP` tag, echoed identity, u32-LE payload
/// byte-length, then that many bytes of the KISS-Contract document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractResponse {
    pub identity: Identity,
    pub payload: Vec<u8>,
}

impl ContractResponse {
    pub fn encode(&self) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(&CRSP.to_le_bytes());
        self.identity.encode_into(&mut b);
        b.extend_from_slice(&(self.payload.len() as u32).to_le_bytes());
        b.extend_from_slice(&self.payload);
        b
    }
}

/// A decline response (§6.4-0007): `CDEC` tag, echoed identity, u32-LE
/// `decline_code` (§6.4-0009).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclineResponse {
    pub identity: Identity,
    pub decline_code: u32,
}

impl DeclineResponse {
    pub fn encode(&self) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(&CDEC.to_le_bytes());
        self.identity.encode_into(&mut b);
        b.extend_from_slice(&self.decline_code.to_le_bytes()); // u32-LE, not u16
        b
    }
}

/// A producer-side refusal from [`Envelope::try_encode`] (KISS-ANNOUNCE-7.1-0003): the envelope
/// as supplied cannot be written as a conforming 56-byte frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EncodeError {
    /// More profiles than the 16-profile cap (§6.1-0007); nothing is emitted, never truncated.
    ProfilesOverCap { got: usize },
    /// Profiles are not strictly ascending (§6.1-0009).
    ProfilesNotAscending,
    /// A live profile is `0` (§6.1-0008).
    ZeroLiveProfile,
}

impl Envelope {
    /// The checked producer path (KISS-ANNOUNCE-7.1-0003): refuses an envelope whose profile set
    /// breaks the cap, ordering or the `>= 1` rule, in every build profile, then serializes it with
    /// [`Envelope::encode`]. [`Envelope::encode`] only asserts these in debug builds.
    pub fn try_encode(&self) -> Result<Vec<u8>, EncodeError> {
        if self.profiles.len() > MAX_PROFILES {
            return Err(EncodeError::ProfilesOverCap { got: self.profiles.len() });
        }
        if self.profiles.iter().any(|&p| p == 0) {
            return Err(EncodeError::ZeroLiveProfile);
        }
        if !self.profiles.windows(2).all(|w| w[0] < w[1]) {
            return Err(EncodeError::ProfilesNotAscending);
        }
        Ok(self.encode())
    }

    /// Serialize to exactly 56 bytes (§6.1-0002). The caller supplies a valid
    /// profile set (≤16, ascending, each ≥1); this is asserted in debug builds.
    pub fn encode(&self) -> Vec<u8> {
        debug_assert!(self.profiles.len() <= MAX_PROFILES);
        debug_assert!(self.profiles.windows(2).all(|w| w[0] < w[1]), "profiles must be strictly ascending");
        debug_assert!(self.profiles.iter().all(|&p| p >= 1), "live profiles must be >= 1");

        let mut b = vec![0u8; ENVELOPE_LEN];
        b[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        b[4] = self.envelope_version;
        // reserved0 (5..8) already zero
        b[8..10].copy_from_slice(&(self.profiles.len() as u16).to_le_bytes());
        for (i, &p) in self.profiles.iter().enumerate() {
            let off = 10 + i * 2;
            b[off..off + 2].copy_from_slice(&p.to_le_bytes());
        }
        // profiles[len..16] and reserved1 (42..48) already zero
        b[48..56].copy_from_slice(&self.capabilities.to_le_bytes());
        b
    }
}

/// Decode + hard-reject a 56-byte envelope (§6.1, §6.2). Every malformation
/// yields a typed decline; no panic, abort, or out-of-bounds read.
pub fn decode(bytes: &[u8]) -> Result<Envelope, AnnounceDecline> {
    if bytes.len() != ENVELOPE_LEN {
        return Err(AnnounceDecline::WrongLength { got: bytes.len() });
    }
    let magic = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
    if magic != MAGIC {
        return Err(AnnounceDecline::BadMagic { got: magic });
    }
    let version = bytes[4];
    if version != 1 {
        return Err(AnnounceDecline::UnsupportedVersion { got: version });
    }
    if bytes[5..8] != [0, 0, 0] {
        return Err(AnnounceDecline::ReservedNonZero { region: "reserved0" });
    }
    let profiles_len = u16::from_le_bytes(bytes[8..10].try_into().unwrap());
    if profiles_len as usize > MAX_PROFILES {
        return Err(AnnounceDecline::ProfilesLenOverflow { got: profiles_len });
    }
    let mut profiles = Vec::with_capacity(profiles_len as usize);
    for i in 0..MAX_PROFILES {
        let off = 10 + i * 2;
        let p = u16::from_le_bytes(bytes[off..off + 2].try_into().unwrap());
        if i < profiles_len as usize {
            if p == 0 {
                return Err(AnnounceDecline::ZeroLiveProfile);
            }
            profiles.push(p);
        } else if p != 0 {
            return Err(AnnounceDecline::TrailingProfileNonZero);
        }
    }
    if profiles.windows(2).any(|w| w[0] >= w[1]) {
        return Err(AnnounceDecline::ProfilesNotStrictlyAscending);
    }
    if bytes[42..48] != [0u8; 6] {
        return Err(AnnounceDecline::ReservedNonZero { region: "reserved1" });
    }
    let capabilities = u64::from_le_bytes(bytes[48..56].try_into().unwrap());
    Ok(Envelope { envelope_version: version, profiles, capabilities })
}

// ---- §7.1 Version-negotiation algorithm -------------------------------------

/// Negotiate the mutually-highest live profile (§7.1-0001, §7.1-0002).
///
/// `local` and `remote` carry the live-profile sets `L` and `R` (each the nonzero
/// `profiles[0..profiles_len]` of the respective envelope, per §7.1). The negotiated
/// profile is `max(L ∩ R)` — the highest integer present in both sets (§7.1-0001).
/// If the intersection is empty, this returns a typed
/// [`AnnounceDecline::NoMutualProfile`] and never panics, aborts, or selects a
/// profile (§7.1-0002).
pub fn negotiate(local: &Envelope, remote: &Envelope) -> Result<u16, AnnounceDecline> {
    local
        .profiles
        .iter()
        .copied()
        .filter(|p| remote.profiles.contains(p))
        .max()
        .ok_or(AnnounceDecline::NoMutualProfile)
}

// ---- §7.3-0003 the role-aware live capability word -------------------------------------------

/// The FEAT axis, bits `[24, 48)` (§7.2).
pub const FEAT_MASK: u64 = ((1u64 << 24) - 1) << 24;

/// The live capability word (§7.3-0003): `(local & remote & !FEAT) | (provider_word & FEAT)`. An EXT or
/// SUB bit is live iff both sides set it; a FEAT bit is live iff the provider set it. `remote_is_provider`
/// is known from the exchange, never inferred from a bit. Masks by axis, not by recognition.
pub fn live_capabilities(local: u64, remote: u64, remote_is_provider: bool) -> u64 {
    let provider = if remote_is_provider { remote } else { local };
    (local & remote & !FEAT_MASK) | (provider & FEAT_MASK)
}

/// The negotiated profile (§7.1-0001) and the live capability word (§7.3-0003) of a pair.
pub fn negotiate_live(
    local: &Envelope,
    remote: &Envelope,
    remote_is_provider: bool,
) -> Result<(u16, u64), AnnounceDecline> {
    let profile = negotiate(local, remote)?;
    Ok((profile, live_capabilities(local.capabilities, remote.capabilities, remote_is_provider)))
}

/// The golden negotiation pair of §7.3-0003: a consumer and a provider.
pub fn reference_negotiation_pair() -> (Envelope, Envelope) {
    let consumer = Envelope { envelope_version: 1, profiles: vec![1], capabilities: 0x0031_0000_0000_0001 };
    let provider = Envelope { envelope_version: 1, profiles: vec![1, 2], capabilities: 0x0091_0003_0000_0003 };
    (consumer, provider)
}

// ---- Golden handshake-frame reference builders + the machine-readable artifact -------------
//
// The §2.5 worked-example handshake frames are built ONCE, here in the library, so the golden
// bytes have a SINGLE definition (KISS-Conform §4.3): `announce_golden.rs` asserts them against the
// §2.x appendix hex (appendix-agreement), `announce_frames.rs` reuses the envelope, and
// `emit_announce_vectors_json` renders them into the foreign-reader artifact. Before this, the
// reference envelope was defined in BOTH test files — the shadowing hazard #469 hit with g1_region.

/// §6.1-0002 reference envelope: version 1, one profile {1}, caps EXT[0..5]|FEAT[32]|FEAT[33].
pub fn reference_envelope() -> Envelope {
    Envelope { envelope_version: 1, profiles: vec![1], capabilities: 0x0000_0003_0000_003F }
}

/// §6.3-0005 reference availability list: two records (keys AA BB CC / DE AD; ops `add` / `relu`).
pub fn reference_availability_list() -> AvailabilityList {
    AvailabilityList {
        list_version: LIST_VERSION,
        records: vec![
            AvailabilityRecord { structure_key: vec![0xAA, 0xBB, 0xCC], op_identity: b"add".to_vec(), revision_hash: vec![0x11; 32] },
            AvailabilityRecord { structure_key: vec![0xDE, 0xAD], op_identity: b"relu".to_vec(), revision_hash: vec![0x22; 32] },
        ],
    }
}

/// §6.4-0011 reference identity block, echoed by CYRQ/CRSP/CDEC: key AA BB CC, op `add`, revision present.
pub fn reference_identity() -> Identity {
    Identity { structure_key: vec![0xAA, 0xBB, 0xCC], op_identity: b"add".to_vec(), revision_hash: Some(vec![0x11; 32]), correlation: None }
}

/// §6.4-0001 reference contract-query request.
pub fn reference_cyrq() -> QueryRequest {
    QueryRequest { identity: reference_identity() }
}

/// §6.4-0004 reference contract response (5-byte payload).
pub fn reference_crsp() -> ContractResponse {
    ContractResponse { identity: reference_identity(), payload: vec![0xDE, 0xAD, 0xBE, 0xEF, 0x01] }
}

/// §6.4-0007 reference decline response (decline_code UNKNOWN_REVISION).
pub fn reference_cdec() -> DeclineResponse {
    DeclineResponse { identity: reference_identity(), decline_code: decline_code::UNKNOWN_REVISION }
}

/// Emit `conformance/corpus/announce_vectors.json` — the machine-readable golden vector set for the
/// KISS-Announce wire handshake, generated from THIS module (the reference codec), mirroring
/// `contract::emit_contract_vectors_json`. A foreign (non-Rust) reader byte-diffs each frame against
/// its own encoder to check endianness, field width and structure padding — the §5.3 condition-2
/// obligation a Markdown appendix cannot be executed against.
pub fn emit_announce_vectors_json() -> String {
    fn hexs(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ")
    }
    let frames: [(&str, &str, Vec<u8>); 8] = [
        ("reference_envelope", "KISS-ANNOUNCE-6.1-0002", reference_envelope().encode()),
        ("availability_list", "KISS-ANNOUNCE-6.3-0005", reference_availability_list().encode()),
        ("cyrq_request", "KISS-ANNOUNCE-6.4-0001", reference_cyrq().encode()),
        ("crsp_response", "KISS-ANNOUNCE-6.4-0004", reference_crsp().encode()),
        ("cdec_response", "KISS-ANNOUNCE-6.4-0007", reference_cdec().encode()),
        ("dvrq_request", "KISS-ANNOUNCE-6.6-0003", crate::device_query::reference_dvrq().encode()),
        ("dvrs_response", "KISS-ANNOUNCE-6.6-0004", crate::device_query::reference_dvrs().encode()),
        ("dvdc_response", "KISS-ANNOUNCE-6.6-0005", crate::device_query::reference_dvdc().encode()),
    ];
    let mut s = String::new();
    s.push_str("{\n");
    s.push_str("  \"schema\": \"kiss-announce-vectors-v1.json\",\n");
    s.push_str("  \"generated_from\": \"conformance/src/announce.rs::emit_announce_vectors_json (the reference codec)\",\n");
    s.push_str("  \"spec_reference\": \"spec/announce.md \u{00a7}2.5 worked handshake example (informative) + the \u{00a7}6.1/\u{00a7}6.3/\u{00a7}6.4 framing clauses\",\n");
    s.push_str("  \"scope_note\": \"DIFFABLE, not COVERED: a foreign reader byte-diffs each frame's exact wire bytes (endianness, field width, padding) against its own encoder; this does NOT cover the untested KISS-Announce clauses or the reader/decline paths.\",\n");
    s.push_str("  \"population\": \"the EIGHT POSITIVE frames only: the five \u{00a7}2.5 worked-example frames (the 56-byte envelope, the availability list, and the CYRQ/CRSP/CDEC request-response frames) and the three \u{00a7}6.6 device-query frames DVRQ/DVRS/DVDC. NOT rendered here: malformed/decline vectors (announce_golden.rs exercises the reader's typed declines in Rust), envelopes with >1 profile or other capability sets, and any frame type absent from \u{00a7}2.5 — that is the burn-down this artifact makes measurable, not part of it.\",\n");
    s.push_str("  \"negotiation_note\": \"the `negotiation` array (after `frames`) holds the two KISS-ANNOUNCE-7.3-0003 role-aware vectors: two 56-byte envelopes, which side is the provider, the negotiated profile, and the live capability word as 8 little-endian bytes. A foreign reader computes the live word from the two envelopes and diffs it; a plain AND of the two words is the wrong answer.\",
");
    s.push_str("  \"frames\": [\n");
    for (i, (name, clause, bytes)) in frames.iter().enumerate() {
        let comma = if i + 1 < frames.len() { "," } else { "" };
        s.push_str("    {\n");
        s.push_str(&format!("      \"name\": \"{name}\",\n"));
        s.push_str(&format!("      \"clause\": \"{clause}\",\n"));
        s.push_str(&format!("      \"byte_length\": {},\n", bytes.len()));
        s.push_str(&format!("      \"bytes_hex\": \"{}\"\n", hexs(bytes)));
        s.push_str(&format!("    }}{comma}\n"));
    }
    s.push_str("  ],\n");
    let (consumer, provider) = reference_negotiation_pair();
    let cases = [
        ("consumer_local_provider_remote", &consumer, &provider, true),
        ("provider_local_consumer_remote", &provider, &consumer, false),
    ];
    s.push_str("  \"negotiation\": [\n");
    for (i, (name, local, remote, remote_is_provider)) in cases.iter().enumerate() {
        let (profile, live) = negotiate_live(local, remote, *remote_is_provider).expect("the pair shares profile 1");
        let comma = if i + 1 < cases.len() { "," } else { "" };
        s.push_str("    {\n");
        s.push_str(&format!("      \"name\": \"{name}\",\n      \"clause\": \"KISS-ANNOUNCE-7.3-0003\",\n"));
        s.push_str(&format!("      \"local_hex\": \"{}\",\n", hexs(&local.encode())));
        s.push_str(&format!("      \"remote_hex\": \"{}\",\n", hexs(&remote.encode())));
        s.push_str(&format!("      \"remote_is_provider\": {remote_is_provider},\n      \"negotiated_profile\": {profile},\n"));
        s.push_str(&format!("      \"live_capabilities_le_hex\": \"{}\"\n", hexs(&live.to_le_bytes())));
        s.push_str(&format!("    }}{comma}\n"));
    }
    s.push_str("  ]\n");
    s.push_str("}\n");
    s
}
/// Which of the eight Announce messages a leading tag names (§6.2-0014).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageKind {
    Envelope,
    AvailabilityList,
    QueryRequest,
    ContractResponse,
    DeclineResponse,
    DeviceRequest,
    DeviceResponse,
    DeviceDecline,
}

/// The **message extent** (§3, §6.2-0014): the number of bytes the message at the start of `bytes` occupies,
/// computed from that message's own leading tag and length fields and from nothing else. Fewer bytes
/// supplied than the extent (or too few to determine it) is a truncated message and a typed decline,
/// whatever delivered the bytes (§6.2-0015); a leading tag that names none of the five messages is a typed
/// decline with no resynchronisation (§6.2-0016); bytes after the extent are not read (§6.2-0017).
pub fn message_extent(bytes: &[u8]) -> Result<(MessageKind, usize), AnnounceDecline> {
    if bytes.len() < 4 {
        return Err(AnnounceDecline::Truncated { region: "leading_tag" });
    }
    let tag = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
    match tag {
        MAGIC => envelope_extent(bytes).map(|n| (MessageKind::Envelope, n)),
        SAVL => availability_list_extent(bytes).map(|n| (MessageKind::AvailabilityList, n)),
        CYRQ => Ok((MessageKind::QueryRequest, identity_extent(bytes, 4)?)),
        CRSP => contract_response_extent(bytes).map(|n| (MessageKind::ContractResponse, n)),
        CDEC => {
            let off = identity_extent(bytes, 4)?;
            Ok((MessageKind::DeclineResponse, skip_fixed(bytes, off, 4, "decline_code")?))
        }
        crate::device_query::DVRQ => crate::device_query::request_extent(bytes).map(|n| (MessageKind::DeviceRequest, n)),
        crate::device_query::DVRS => crate::device_query::response_extent(bytes).map(|n| (MessageKind::DeviceResponse, n)),
        crate::device_query::DVDC => crate::device_query::decline_extent(bytes).map(|n| (MessageKind::DeviceDecline, n)),
        got => Err(AnnounceDecline::BadTag { region: "leading_tag", got }),
    }
}

/// The handshake envelope's extent: the length its `envelope_version` mandates, so the version byte is read first.
fn envelope_extent(bytes: &[u8]) -> Result<usize, AnnounceDecline> {
    if bytes.len() < 5 {
        return Err(AnnounceDecline::Truncated { region: "envelope_version" });
    }
    if bytes[4] != 1 {
        return Err(AnnounceDecline::UnsupportedVersion { got: bytes[4] });
    }
    if bytes.len() < ENVELOPE_LEN {
        return Err(AnnounceDecline::Truncated { region: "envelope" });
    }
    Ok(ENVELOPE_LEN)
}

/// An availability list's extent: the end of the last of its `record_count` records.
fn availability_list_extent(bytes: &[u8]) -> Result<usize, AnnounceDecline> {
    if bytes.len() < 12 {
        return Err(AnnounceDecline::Truncated { region: "savl_header" });
    }
    let count = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
    if count > MAX_AVAILABILITY_RECORDS {
        return Err(AnnounceDecline::RecordCountOverflow { got: count });
    }
    let mut off = 12usize;
    for _ in 0..count {
        off = skip_len_prefixed(bytes, off, MAX_STRUCTURE_KEY_LEN, "structure_key")?;
        off = skip_len_prefixed(bytes, off, MAX_OP_IDENTITY_LEN, "op_identity")?;
        off = read_revision_hash(bytes, off)?.1;
    }
    Ok(off)
}

/// A contract response's extent: the end of its payload, whose declared length is capped before any byte is read.
fn contract_response_extent(bytes: &[u8]) -> Result<usize, AnnounceDecline> {
    let off = identity_extent(bytes, 4)?;
    if bytes.len() < off + 4 {
        return Err(AnnounceDecline::Truncated { region: "payload_len" });
    }
    let len = u32::from_le_bytes(bytes[off..off + 4].try_into().unwrap());
    if len > MAX_CONTRACT_PAYLOAD_LEN {
        return Err(AnnounceDecline::PayloadLenOutOfRange { got: len });
    }
    skip_fixed(bytes, off + 4, len as usize, "contract_payload")
}

/// `off + n`, or a truncation decline when fewer than `n` bytes remain. Never indexes past `bytes`.
fn skip_fixed(bytes: &[u8], off: usize, n: usize, region: &'static str) -> Result<usize, AnnounceDecline> {
    match off.checked_add(n) {
        Some(end) if end <= bytes.len() => Ok(end),
        _ => Err(AnnounceDecline::Truncated { region }),
    }
}

/// Skip a u32-LE-length-prefixed block whose length must lie in `[1, max]`.
fn skip_len_prefixed(bytes: &[u8], off: usize, max: u32, region: &'static str) -> Result<usize, AnnounceDecline> {
    let body = skip_fixed(bytes, off, 4, region)?;
    let len = u32::from_le_bytes(bytes[off..body].try_into().unwrap());
    if len < 1 || len > max {
        return Err(if max == MAX_STRUCTURE_KEY_LEN && region == "structure_key" {
            AnnounceDecline::StructureKeyLenOutOfRange { got: len }
        } else {
            AnnounceDecline::OpIdentityLenOutOfRange { got: len }
        });
    }
    skip_fixed(bytes, body, len as usize, region)
}

/// The end offset of the echoed identity block (§6.4-0011) that starts at `off`.
fn identity_extent(bytes: &[u8], off: usize) -> Result<usize, AnnounceDecline> {
    let off = skip_len_prefixed(bytes, off, MAX_STRUCTURE_KEY_LEN, "structure_key")?;
    let off = skip_len_prefixed(bytes, off, MAX_OP_IDENTITY_LEN, "op_identity")?;
    let flag = *bytes.get(off).ok_or(AnnounceDecline::Truncated { region: "revision_present" })?;
    let off = match flag {
        0 => off + 1,
        1 => read_revision_hash(bytes, off + 1)?.1,
        got => return Err(AnnounceDecline::BadRevisionPresent { got }),
    };
    read_correlation(bytes, off).map(|(_, end)| end)
}
