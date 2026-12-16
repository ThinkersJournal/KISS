// SPDX-License-Identifier: MIT OR Apache-2.0
//! Plan B Slice-0 Task T3 — `hp::consts`: the wide, hard-coded mathematical
//! constant tables consumed by the argument-reduction kernel (T4) and the
//! transcendental atoms (T5/T6).
//!
//! # What is stored
//!
//! | Constant     | Form                                  | Words | Bits | ebin |
//! |--------------|---------------------------------------|-------|------|------|
//! | `TWO_OVER_PI`| raw fractional bit-string of `2/π`    | 36    | 2304 | n/a  |
//! | `LN2`        | normalized significand of `ln2`       | 18    | 1152 | −1   |
//! | `INV_LN2`    | normalized significand of `1/ln2`     | 18    | 1152 |  0   |
//! | `PI_OVER_2`  | normalized significand of `π/2`       | 18    | 1152 |  0   |
//! | `SQRT2`      | normalized significand of `√2`        | 18    | 1152 |  0   |
//!
//! All are stored MSW-first (`word[0]` most significant) and **floor-truncated**
//! (stored value ≤ true value) — the reduction error analysis (spec §2.8/§3)
//! depends on the discarded tail being one-sided and `< 1` ULP-at-full-width.
//!
//! # Sizing — the 1024-bit escalation ceiling (OVERRIDES the design doc)
//!
//! The design doc's "~1280-bit 2/π / 256-bit ln2" figures are sized for the
//! 256-bit level ONLY. Because a Ziv straddle re-evaluates the reduction at
//! 512/1024 bits, the tables MUST be provisioned for the maximum escalation
//! (`T_max = 1024`). Per the reduction spec's §1.2 formulas:
//!   * `2/π` window worst case: `i1_max = E_max(971) + (T_max(1024)+G_C(128)) +
//!     p(53) = 2176 ≤ 2304` (36 words, 128-bit margin).
//!   * `ln2` needs `≥ T_max + 11 + guard ≈ 1099` bits ⇒ 18 words (1152 bits).
//!
//! A working-width-`N` computation reads the top `N` limbs; the extra low limbs
//! are the guard the escalation consumes.
//!
//! # Provenance & verification
//!
//! Literals minted by `tools/gen_constants.py` (dev-time, NOT shipped): computed
//! two mutually-independent ways — mpmath at 3200-bit precision AND a pure-Python
//! library-free big-integer Machin(π)/atanh(ln2) — required to agree bit-for-bit,
//! with the published fdlibm `ipio2` / libm high-words asserted as anchors.
//!
//! The SHIPPED crate re-verifies every stored bit from scratch: `tests/hp_consts.rs`
//! recomputes each constant in a raw unbounded big-integer (Machin / atanh / integer
//! `isqrt`) — a DIFFERENT algorithm and codebase than both the generator and
//! `BigFloat` — and asserts the full 2304-/1152-bit width, closing the reduction
//! review's CRITICAL (the prior self-check ran in `BigFloat<16>` = 1024 bits, blind
//! below ~960). The independent SHARED-error catcher is T13's mpmath/MPFR validator.

use super::{BigFloat, FpClass};

// ---- width / guard scalars -------------------------------------------------

/// Total stored bits of the `2/π` Payne–Hanek table (`== TWO_OVER_PI.len()*64`).
/// The reduction's hard table-length guard is `assert!(i1 <= TWO_OVER_PI_BITS)`.
pub const TWO_OVER_PI_BITS: usize = 2304;
/// Stored bits of the `ln2` significand.
pub const LN2_BITS: usize = 1152;
/// Stored bits of the `1/ln2` significand.
pub const INV_LN2_BITS: usize = 1152;
/// Stored bits of the `π/2` significand.
pub const PI_OVER_2_BITS: usize = 1152;
/// Stored bits of the `√2` significand.
pub const SQRT2_BITS: usize = 1152;
/// Stored bits of the `2/√π` significand.
pub const TWO_OVER_SQRT_PI_BITS: usize = 1152;
/// Maximum escalation width in limbs (1024-bit ceiling); the tables are sized
/// for this level.
pub const MAX_L: usize = 16;
/// Trig cancellation + rounding guard (bits), used by the reduction window
/// `F = 64·L + G_C`. Covers the documented ~61–67-bit f64 trig worst-case.
pub const G_C: usize = 128;

// ---- MSB binary exponent (`ebin`) of each significand table ----------------

/// `ln2 ≈ 0.6931 ∈ [2^-1, 2^0)`.
pub const LN2_EBIN: i32 = -1;
/// `1/ln2 = log2(e) ≈ 1.4427 ∈ [2^0, 2^1)`.
pub const INV_LN2_EBIN: i32 = 0;
/// `π/2 ≈ 1.5708 ∈ [2^0, 2^1)`.
pub const PI_OVER_2_EBIN: i32 = 0;
/// `√2 ≈ 1.4142 ∈ [2^0, 2^1)`.
pub const SQRT2_EBIN: i32 = 0;

/// `1/√2 = √2/2` as the exact f64 the log reduction's octave split uses to
/// center `m ∈ [√2/2, √2)` (spec §4). Bit pattern `0x3FE6A09E667F3BCD`; the
/// stdlib constant is bit-identical (asserted in the T3 tests) and keeps this
/// MSRV-1.77-safe (`f64::from_bits` is only `const` since 1.83).
pub const SQRT1_2: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// `2/√π ≈ 1.1284 ∈ [2^0, 2^1)`.
pub const TWO_OVER_SQRT_PI_EBIN: i32 = 0;

/// Number of words in each significand table.
const SIG_WORDS: usize = 18;

// Compile-time sanity: the width scalars and array lengths cannot drift apart.
const _: () = assert!(TWO_OVER_PI.len() * 64 == TWO_OVER_PI_BITS);
const _: () = assert!(LN2.len() == SIG_WORDS && LN2.len() * 64 == LN2_BITS);
const _: () = assert!(INV_LN2.len() == SIG_WORDS);
const _: () = assert!(PI_OVER_2.len() == SIG_WORDS);
const _: () = assert!(SQRT2.len() == SIG_WORDS);
const _: () = assert!(TWO_OVER_SQRT_PI.len() == SIG_WORDS && TWO_OVER_SQRT_PI.len() * 64 == TWO_OVER_SQRT_PI_BITS);

// ===========================================================================
// The tables.
//
// Minted by tools/gen_constants.py (mpmath 1.4.1 + library-free pure-int, in
// agreement; anchors verified against fdlibm ipio2 / libm high-words). Stored
// MSW-first, floor-truncated.
// ===========================================================================

/// `2/π` as a raw fractional bit-string: `p_i` (coefficient of `2^-i`) is bit
/// `63-((i-1) mod 64)` of `word[(i-1)/64]`; `p_1` (the `2^-1` bit) is the MSB of
/// `word[0]`. Equivalently the 2304-bit integer `floor((2/π)·2^2304)`. This is
/// the Payne–Hanek table (a long bit-string windowed by the exponent of `x`), NOT
/// a `BigFloat` significand.
///
/// Source: the fdlibm `__kernel_rem_pio2` `ipio2[]` 2/π table (24-bit words),
/// repacked into 64-bit words and extended to 2304 bits from the same computation
/// (Machin π ⇒ `2/π`). Words 0–2 are the pinned fdlibm anchors
/// `0xA2F9836E4E441529, 0xFC2757D1F534DDC0, 0xDB6295993C439041`.
pub const TWO_OVER_PI: [u64; 36] = [
    0xA2F9836E4E441529, 0xFC2757D1F534DDC0, 0xDB6295993C439041,
    0xFE5163ABDEBBC561, 0xB7246E3A424DD2E0, 0x06492EEA09D1921C,
    0xFE1DEB1CB129A73E, 0xE88235F52EBB4484, 0xE99C7026B45F7E41,
    0x3991D639835339F4, 0x9C845F8BBDF9283B, 0x1FF897FFDE05980F,
    0xEF2F118B5A0A6D1F, 0x6D367ECF27CB09B7, 0x4F463F669E5FEA2D,
    0x7527BAC7EBE5F17B, 0x3D0739F78A5292EA, 0x6BFB5FB11F8D5D08,
    0x56033046FC7B6BAB, 0xF0CFBC209AF4361D, 0xA9E391615EE61B08,
    0x6599855F14A06840, 0x8DFFD8804D732731, 0x06061556CA73A8C9,
    0x60E27BC08C6B47C4, 0x19C367CDDCE8092A, 0x8359C4768B961CA6,
    0xDDAF44D15719053E, 0xA5FF07053F7E33E8, 0x32C2DE4F98327DBB,
    0xC33D26EF6B1E5EF8, 0x9F3A1F35CAF27F1D, 0x87F121907C7C246A,
    0xFA6ED5772D30433B, 0x15C614B59D19C3C2, 0xC4AD414D2C5D000C,
];

/// `ln2` normalized significand (value `= LN2 · 2^(-1 - 1151)`, i.e. `ebin = -1`).
/// Source: standard libm/CRlibm extended `ln2`; word0 anchor `0xB17217F7D1CF79AB`.
pub const LN2: [u64; 18] = [
    0xB17217F7D1CF79AB, 0xC9E3B39803F2F6AF, 0x40F343267298B62D,
    0x8A0D175B8BAAFA2B, 0xE7B876206DEBAC98, 0x559552FB4AFA1B10,
    0xED2EAE35C1382144, 0x27573B291169B825, 0x3E96CA16224AE8C5,
    0x1ACBDA11317C387E, 0xB9EA9BC3B136603B, 0x256FA0EC7657F74B,
    0x72CE87B19D6548CA, 0xF5DFA6BD38303248, 0x655FA1872F20E3A2,
    0xDA2D97C50F3FD5C6, 0x07F4CA11FB5BFB90, 0x610D30F88FE551A2,
];

/// `1/ln2 = log2(e)` normalized significand (`ebin = 0`).
/// Word0 = `0xB8AA3B295C17F0BB` — the FLOOR of the leading 64 bits. NOTE: the
/// widely-published 64-bit `log2(e)` word is `0x…F0BC` (round-to-nearest); a
/// full-width floor-truncated table has `…F0BB` (its 65th bit is 1). Floor keeps
/// the one-sided reduction-error bound and is consistent with LN2 / PI_OVER_2.
pub const INV_LN2: [u64; 18] = [
    0xB8AA3B295C17F0BB, 0xBE87FED0691D3E88, 0xEB577AA8DD695A58,
    0x8B25166CD1A13247, 0xDE1C43F755176CD6, 0x24D92F75C16BE0B3,
    0xEA90B9E60C4A909F, 0xC4BFAF0353DF39B3, 0x2FE294932617D9D5,
    0xB21B43D579D5A206, 0x0B5EBBBF3A828546, 0x8D1CF457AB63253C,
    0x199A94836F5B4967, 0x278CCF084679C940, 0xCE7E20358CD5DB8F,
    0x612F08FBAE30A173, 0x2650B6D1058EBA50, 0x9638C84C5A02065F,
];

/// `π/2` normalized significand (`ebin = 0`).
/// Word0/1 anchors `0xC90FDAA22168C234, 0xC4C6628B80DC1CD1` (the standard π hex).
pub const PI_OVER_2: [u64; 18] = [
    0xC90FDAA22168C234, 0xC4C6628B80DC1CD1, 0x29024E088A67CC74,
    0x020BBEA63B139B22, 0x514A08798E3404DD, 0xEF9519B3CD3A431B,
    0x302B0A6DF25F1437, 0x4FE1356D6D51C245, 0xE485B576625E7EC6,
    0xF44C42E9A637ED6B, 0x0BFF5CB6F406B7ED, 0xEE386BFB5A899FA5,
    0xAE9F24117C4B1FE6, 0x49286651ECE45B3D, 0xC2007CB8A163BF05,
    0x98DA48361C55D39A, 0x69163FA8FD24CF5F, 0x83655D23DCA3AD96,
];

/// `√2` normalized significand (`ebin = 0`). Word0 anchor `0xB504F333F9DE6484`.
pub const SQRT2: [u64; 18] = [
    0xB504F333F9DE6484, 0x597D89B3754ABE9F, 0x1D6F60BA893BA84C,
    0xED17AC8583339915, 0x4AFC83043AB8A2C3, 0xA8B1FE6FDC83DB39,
    0x0F74A85E439C7B4A, 0x780487363DFA2768, 0xD2202E8742AF1F4E,
    0x53059C6011BC337B, 0xCAB1BC911688458A, 0x460ABC722F7C4E33,
    0xC6D5A8A38BB7E9DC, 0xCB2A634331F3C84D, 0xF52F120F836E582E,
    0xEAA4A0899040CA4A, 0x81394AB6D8FD0EFD, 0xF4D3A02CEBC93E0C,
];

/// `2/√π` normalized significand (`ebin = 0`), `floor((2/√π)·2^1151)`; the constant of the
/// `erf` series. Word0 anchor `0x906EBA8214DB688D` (`2/√π = 1.1283791670955126…`).
/// Minted by integer arithmetic only (Machin `π`, integer `isqrt`, floor division, agreeing at two
/// working precisions); re-derived in full by `tests/hp_consts.rs`
/// (`two_over_sqrt_pi_full_width_recompute`), which is the check that counts.
pub const TWO_OVER_SQRT_PI: [u64; 18] = [
    0x906EBA8214DB688D, 0x71D48A7F6BFEC344, 0x1409A0EBAC3E7517,
    0x39A15830CCE620B0, 0xC0759CF859270F11, 0x40C036096CC79AEB,
    0xBD1F4EEE48E1CA78, 0x74F76F877FFEC251, 0x52561DCC244DC65E,
    0x9C22F47F7B7FB57C, 0x9522F2F93E16B2A3, 0xD27A3282DADA7316,
    0xEB9FEB2436F2F272, 0xAC2C88BBBA81B1C7, 0x50754B409E94D32D,
    0x18D3E91ADCFF6C03, 0x9AD39CF866DD0962, 0x8CD2681847E75924,
];

// ===========================================================================
// Stirling series coefficients for `lgamma` (R3.5b).
// ===========================================================================

/// Number of Stirling terms `Lgamma` sums; the table holds one more entry, whose magnitude bounds the
/// remainder (for real `y > 0` the Stirling remainder is smaller than the first omitted term).
pub const STIRLING_TERMS: usize = 70;

/// `c_k = B_{2k} / (2k (2k-1))`, `k = 1..=71`, as `(negative, ebin, significand)`: the significand is
/// 256 bits MSW-first with bit 255 set, floor-rounded (relative error below `2^-255`), value
/// `significand · 2^(ebin - 255)`. `lnΓ(y) = (y-1/2) ln y - y + ln(2π)/2 + Σ c_k / y^(2k-1) + R`.
/// Minted from exact rational Bernoulli numbers (anchors `B_2 = 1/6`, `B_4 = -1/30`,
/// `B_20 = -174611/330` asserted by the generator); `tests/hp_lgamma.rs` checks `c_1..c_3` against
/// `1/12`, `-1/360`, `1/1260` and the whole table through lgamma values from a different method.
pub const STIRLING: [(bool, i32, [u64; 4]); 71] = [
    (false, -4, [0xAAAAAAAAAAAAAAAA, 0xAAAAAAAAAAAAAAAA, 0xAAAAAAAAAAAAAAAA, 0xAAAAAAAAAAAAAAAA]),
    (true, -9, [0xB60B60B60B60B60B, 0x60B60B60B60B60B6, 0x0B60B60B60B60B60, 0xB60B60B60B60B60B]),
    (false, -11, [0xD00D00D00D00D00D, 0x00D00D00D00D00D0, 0x0D00D00D00D00D00, 0xD00D00D00D00D00D]),
    (true, -11, [0x9C09C09C09C09C09, 0xC09C09C09C09C09C, 0x09C09C09C09C09C0, 0x9C09C09C09C09C09]),
    (false, -11, [0xDCA8F158C7F91AB8, 0x7539C0372A3C5631, 0xFE46AE1D4E700DCA, 0x8F158C7F91AB8753]),
    (true, -10, [0xFB5586CCC9E3E40F, 0xB5586CCC9E3E40FB, 0x5586CCC9E3E40FB5, 0x586CCC9E3E40FB55]),
    (false, -8, [0xD20D20D20D20D20D, 0x20D20D20D20D20D2, 0x0D20D20D20D20D20, 0xD20D20D20D20D20D]),
    (true, -6, [0xF21436587A9CBEE1, 0x032547698BADCFF2, 0x1436587A9CBEE103, 0x2547698BADCFF214]),
    (false, -3, [0xB7F4B1C0F033FFD0, 0xC3B7F4B1C0F033FF, 0xD0C3B7F4B1C0F033, 0xFFD0C3B7F4B1C0F0]),
    (true, 0, [0xB23B3808C0F9CF6D, 0xEDCE7312CC3EA607, 0x48B14C1F4AA70223, 0xB3808C0F9CF6DEDC]),
    (false, 3, [0xD672219167002D3A, 0x7A9C886459C00B4E, 0x9EA72219167002D3, 0xA7A9C886459C00B4]),
    (true, 7, [0x9CD9292E6660D55B, 0x3F712EB9E07CA39D, 0xB44A9292E6660D55, 0xB3F712EB9E07CA39]),
    (false, 11, [0x8911A740DA740DA7, 0x40DA740DA740DA74, 0x0DA740DA740DA740, 0xDA740DA740DA740D]),
    (true, 15, [0x8D0CC570E255BF59, 0xFF6EEC24B48FF1B3, 0x94D92E2FD250842C, 0x8D541CDBCBC68B5D]),
    (false, 19, [0xA8D1044D3708D1C2, 0x19EE4FDC4469CCAE, 0xDCB00698234D582B, 0x96093D5EE562C084]),
    (true, 23, [0xE8844D8A169ABBC4, 0x06169ABBC406169A, 0xBBC406169ABBC406, 0x169ABBC406169ABB]),
    (false, 28, [0xB694D07B219DBCC4, 0x8676F31219DBCC48, 0x676F31219DBCC486, 0x76F31219DBCC4867]),
    (true, 33, [0xA2288CECF23376AE, 0xA6024D5C49761634, 0xDA88C0793F07A1F8, 0xF3066B7EA521C5CD]),
    (false, 38, [0xA1BBCDE4EA012735, 0x0B88127350B88127, 0x350B88127350B881, 0x27350B88127350B8]),
    (true, 43, [0xB4005BDE03D4642A, 0x243581714AF642A2, 0x43581714AF642A24, 0x3581714AF642A243]),
    (false, 48, [0xDE466B7C78FBAAE3, 0xC3A9E6DAEAE46D98, 0xEEECAC9E8573ED1E, 0xAAC0952D3B2DCF5D]),
    (true, 54, [0x977D762877729BCB, 0x40509F4FD884644B, 0x72037C5E151661B4, 0xCBD569367A8E3A5C]),
    (false, 59, [0xE2E1337F5AF0BED9, 0x0B6B0A352D4F335C, 0x83DA6597D3226A6F, 0x46BA523A04C2CB44]),
    (true, 65, [0xB9E094058AD89016, 0xB4F92FF986CDEEA2, 0x09D8D881AD457156, 0x1F50A7D30F4B3A8C]),
    (false, 71, [0xA5F7EEF9E71AC7C8, 0x0326AB4CC8BF3F7C, 0x478F4715B08640E9, 0x0B3D95ED5188A0D9]),
    (true, 77, [0xA0EF80E57954084C, 0xDA64925C6C86491A, 0x694DEEF08CB9CEBD, 0x071730F3C513F899]),
    (false, 83, [0xA8EBFE48DA17DD99, 0x9790760B0CE0256E, 0xC758797BF4826900, 0x66BA7710D48231E8]),
    (true, 89, [0xBF582A433556FB17, 0x24C95AB56CBEC2EF, 0x3BA1B5EF128B1478, 0x2409B737C796CBEC]),
    (false, 95, [0xE940B3723E6C7D0E, 0x7770E67104316DCB, 0x45C0EB78E86D69D5, 0xEDFBFDAA63368772]),
    (true, 102, [0x989A150689672663, 0xF8CC3B4F451835E1, 0x174B18C9BD60A7D4, 0xB5C73E81CD5CEE1B]),
    (false, 108, [0xD5CEC8C0E5ACCFED, 0x58FBED95C39002CC, 0x3D8D4A245F202CC3, 0xD8D4A245F202CC3D]),
    (true, 115, [0xA00536CAA55D946E, 0x12E5B9C2738F0D8D, 0x4CCAC2A22017F775, 0x6D4CCAC2A22017F7]),
    (false, 121, [0xFF5CA480718D0478, 0x053990055E272CEC, 0xC135E5D9A18C2463, 0x400E7586295F18D9]),
    (true, 128, [0xD8CACDE8FD425243, 0x51CE652DA1AC906F, 0x8970D80209ADFA65, 0x618F6933B59EB1CC]),
    (false, 135, [0xC375BBF4BD004BF4, 0x6D260A614FFDD36D, 0x7D64C29CC515283C, 0x3609112F8D0CE908]),
    (true, 142, [0xBAD33621BFB252C9, 0x39D8E8F16B379936, 0x5962547774D04093, 0x2F302BB2A9EF67B0]),
    (false, 149, [0xBCFF6120E3920B45, 0xF50FD61D72FE906A, 0xBB0F66012B404AD0, 0x12B404AD012B404A]),
    (true, 156, [0xCA0AAFB0E0D2AD9C, 0xF8DC79DC8231CF7E, 0xA3FE41E5230B2674, 0xF6AB93AEFD7F341C]),
    (false, 163, [0xE3E6A8D1CECA9D6A, 0x978134FC5FBD6DF4, 0x767C95D95FAAC26F, 0xE3271A69E84561C8]),
    (true, 171, [0x876F6FFD5A2B432D, 0xEDBA5116DCFEFF56, 0x87F8B38341B4D93F, 0x959D1FAA42D32EF2]),
    (false, 178, [0xA962FD6B48EA68A8, 0xAA3A923A585C9BD4, 0x8F69CA6682BEA257, 0x9AF73AB4362C3236]),
    (true, 185, [0xDEA4869CD1913F53, 0x7A20996B9AA900B2, 0xDF8BBBAEDA81B305, 0xBB1CD2EBE4E82B8E]),
    (false, 193, [0x9997535E2DA52B44, 0x343289DCAC194C4C, 0xD263B95A45572460, 0x1A6A6A6A6A6A6A6A]),
    (true, 200, [0xDE2F3BA646F91174, 0xAE813254C7C6DF5A, 0x9CE8AEA8C8A73C4A, 0xE3ED46BAE3860736]),
    (false, 208, [0xA84FF64D25B82DFF, 0x052077F25D96FC9F, 0xDC02A0E7EA358EA4, 0xADE36D823901274C]),
    (true, 216, [0x8565D8F3E3DCA55E, 0x94B2505EE2B304B5, 0xCCA2EB6937E542C7, 0xEF8D69F764A1DD2E]),
    (false, 223, [0xDD021705199E3AFA, 0xA551F8FC5E912AAB, 0xA838C252D3C18FB7, 0x3F758A18B993BA43]),
    (true, 231, [0xBF2B7BC7A7979543, 0xC792961104E11D65, 0xDBE02D2FF8E925D1, 0x105F4F9424FFD733]),
    (false, 239, [0xAC8296959290AAE4, 0x45070C1E8417442D, 0x7813E4EA540F7FAC, 0x096E5201DEAE8038]),
    (true, 247, [0xA242AC78F72AB745, 0x5D81E2C0DEFBD028, 0xF327A9138DA75EAC, 0x36A513488EF521EC]),
    (false, 255, [0x9EF20A47F622168F, 0xEA2CAC051AD6E842, 0xD9FADDC72A871B9C, 0xC4DC5303F64906CE]),
    (true, 263, [0xA20540300BE3E995, 0xBA474E3FCCE947AC, 0x4F36642FFC9C09CD, 0x7F1B1B0081AF2B83]),
    (false, 271, [0xABBA57A497305882, 0xCA5053AA252000C6, 0x0FF6FA390BED1411, 0x8EC2ADB6BF4C522D]),
    (true, 279, [0xBD1E97D63DA606F8, 0x8C9F1FDADB10E1B9, 0x80D77E7071871D53, 0x31260722F51B1249]),
    (false, 287, [0xD83E7996AEA5FAA4, 0x7F59F90214FC5E2B, 0xBDE3B066FD60084C, 0x921738B1BE4F03A7]),
    (true, 296, [0x8045C413F301C709, 0x9678767346B21B90, 0x7171A728C9B6A1C3, 0x0D0D9B1B0D1A5DDD]),
    (false, 304, [0x9DC9D15BADDD6D72, 0xE606A505D1CDDC36, 0xA5FC7857E2ED0E50, 0xD47790C8039DF03D]),
    (true, 312, [0xC91F1B8B977065DC, 0x705C4C4D5A1440AE, 0xF97AF55F5926C3AD, 0xFB13BD777061D590]),
    (false, 321, [0x84BC19160090CE7B, 0x0A37B79046E91BDD, 0xAC3B6124F6807247, 0x4250C8101FEE3A61]),
    (true, 329, [0xB552AE4A0187D4FE, 0x5247A32173AB8248, 0x35A0B5DC441AFD8E, 0x147E13282BD41366]),
    (false, 338, [0x8019C44B84817E45, 0x9ADFD796A69963FB, 0xE5A065ECE920D95E, 0x6C54DE1F4E3C1566]),
    (true, 346, [0xBB1C24672E7E3A5A, 0x76621170B9EF3CAA, 0x1179ABC7E8979BDE, 0x5C89219C76AFD475]),
    (false, 355, [0x8D2FCEBE084A04C6, 0xAB98356581BFE920, 0x260873E129FEB793, 0xBFEA3B546DC0EF6A]),
    (true, 363, [0xDC06C221003DCE9A, 0x088486941626B85A, 0xBDB60306BFDC957A, 0x571A33F8BC3EC4B2]),
    (false, 372, [0xB0F40EA623C41DE9, 0xE56F8696D34AA483, 0x3740211C488B9EAE, 0x66EED10AEF10A9F9]),
    (true, 381, [0x92CFEC6AE72896CF, 0x61D7C2D4BE0E9F87, 0x3C6327DB469DA86D, 0xD0120C1083AF6A17]),
    (false, 389, [0xFB316DD79519F841, 0x965A68F2A39C4CEE, 0x3F48FE242F536D5F, 0xE70ED3C1EBF6FE27]),
    (true, 398, [0xDD7ADDFFDED889F5, 0xD52A7D7768668FC1, 0xE1DB9DE60AFDFE0D, 0x01CF4D96E74D00DD]),
    (false, 407, [0xC92D3396658BD96A, 0x381BCA900E414237, 0x7CC5E45064DFED07, 0xCE156AB3C0F3E444]),
    (true, 416, [0xBC2B2EFDFF7165C1, 0x50E25936C554BCD9, 0x87701278F4A75595, 0x2F7871F9E1A9C690]),
    (false, 425, [0xB528C3F333777960, 0x7D259CC740E20D26, 0x26637E298C650854, 0x8ED27A460ECFD491]),
];

// ===========================================================================
// Readers — how a working width `N` obtains each constant. These are exactly
// the accessors the reduction kernel (T4) calls.
// ===========================================================================

/// Read an 18-word significand table at working width `N` (`N ≤ 16`): keeps the
/// top `N` limbs, records the dropped tail as `err_ulps` (1 ULP-at-`N` since the
/// tail is always nonzero), preserves the width-invariant `ebin`. Reuses the
/// tested [`BigFloat::narrow`]. The caller (a reduction/atom) folds `err` into
/// its Ziv error budget; escalation to a wider `N` reads more of the guard tail,
/// shrinking the error.
fn read_sig<const N: usize>(table: &[u64; SIG_WORDS], ebin: i32) -> (BigFloat<N>, u128) {
    let wide = BigFloat::<SIG_WORDS>::from_limbs_ebin(false, ebin, *table, FpClass::Normal);
    wide.narrow::<N>()
}

/// `ln2` at working width `N` as `(BigFloat<N>, err_ulps)`, `ebin = -1`.
pub fn ln2<const N: usize>() -> (BigFloat<N>, u128) {
    read_sig::<N>(&LN2, LN2_EBIN)
}

/// `1/ln2 = log2(e)` at working width `N`, `ebin = 0`.
pub fn inv_ln2<const N: usize>() -> (BigFloat<N>, u128) {
    read_sig::<N>(&INV_LN2, INV_LN2_EBIN)
}

/// `π/2` at working width `N`, `ebin = 0`.
pub fn pi_over_2<const N: usize>() -> (BigFloat<N>, u128) {
    read_sig::<N>(&PI_OVER_2, PI_OVER_2_EBIN)
}

/// `√2` at working width `N`, `ebin = 0`.
pub fn sqrt2<const N: usize>() -> (BigFloat<N>, u128) {
    read_sig::<N>(&SQRT2, SQRT2_EBIN)
}

/// `2/√π` at working width `N`, `ebin = 0`.
pub fn two_over_sqrt_pi<const N: usize>() -> (BigFloat<N>, u128) {
    read_sig::<N>(&TWO_OVER_SQRT_PI, TWO_OVER_SQRT_PI_EBIN)
}

/// The `2/π` coefficient `p_i` (the bit weighting `2^-i`), `i ≥ 1`: bit
/// `63-((i-1) mod 64)` of `word[(i-1)/64]`. Returns 0 for `i` past the stored
/// table (the reduction guards against ever needing those via
/// `assert!(i1 <= TWO_OVER_PI_BITS)`).
pub fn two_over_pi_bit(i: usize) -> u64 {
    debug_assert!(i >= 1, "2/pi bit index is 1-based (p_1 is the 2^-1 bit)");
    let idx = i - 1;
    let word = idx / 64;
    if word >= TWO_OVER_PI.len() {
        return 0;
    }
    (TWO_OVER_PI[word] >> (63 - (idx % 64))) & 1
}

/// The contiguous `2/π` bit-window `p_{i0..=i1}` read MSB-first as an unsigned
/// big integer of value `Σ_{i=i0}^{i1} p_i · 2^(i1-i)`, returned LSW-first (index
/// 0 = least significant limb) together with the bit count `i1-i0+1`. This is the
/// Payne–Hanek `win` of reduction spec §2.4 — pure bit-plumbing, no arithmetic.
/// The reduction then multiplies it by the integer significand `M` of `x`.
pub fn two_over_pi_window(i0: usize, i1: usize) -> (Vec<u64>, usize) {
    assert!(i0 >= 1 && i1 >= i0, "invalid 2/pi window [{i0}, {i1}]");
    // Defense-in-depth (T3-review Minor): the reduction kernel already asserts
    // `i1 <= TWO_OVER_PI_BITS` before calling, but re-check it at the table's own
    // edge so a future index bug is a LOUD panic rather than a silently-wrong
    // large-|x| trig value (the accessor otherwise zero-fills past the table,
    // which is exactly the "systematic, Ziv-blind" failure §5 names as most
    // dangerous). See reduction spec §2.3 / §5.
    assert!(
        i1 <= TWO_OVER_PI_BITS,
        "2/pi window past the stored table: requested bit {i1}, table is {TWO_OVER_PI_BITS} bits"
    );
    let nbits = i1 - i0 + 1;
    let mut out = vec![0u64; nbits.div_ceil(64)];
    for i in i0..=i1 {
        if two_over_pi_bit(i) != 0 {
            let pos = i1 - i; // 0 = LSB
            out[pos / 64] |= 1u64 << (pos % 64);
        }
    }
    (out, nbits)
}
