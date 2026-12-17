// SPDX-License-Identifier: MIT OR Apache-2.0
//! KISS-CLASSIFY-6.1-0012: complex storage is an interleaved `(real, imag)` pair, the real component in
//! the lower-addressed half; `c64` = pair of `f32` (64 bits), `c128` = pair of `f64` (128 bits).
//!
//! The byte strings below are LITERALS written from IEEE 754 (1.0f32 = 0x3F800000, 2.0f32 = 0x40000000,
//! 1.0f64 = 0x3FF0000000000000, 2.0f64 = 0x4000000000000000), not produced by the codec under test.

use kiss_conformance::dtype::{c128_pack, c128_unpack, c64_pack, c64_unpack};
use kiss_conformance::grammar::dtype_storage_bits;

// Backs[enforced]: KISS-CLASSIFY-6.1-0012 — c64 is 64 bits, c128 is 128, each an interleaved pair with the
// real part at the lower address; swapping the halves is caught by the asymmetric (1, 2) literal.
#[test]
fn test_classify_complex_interleaved_layout() {
    assert_eq!(dtype_storage_bits("c64"), Some(64));
    assert_eq!(dtype_storage_bits("c128"), Some(128));

    // (1.0, 2.0): real 1.0 occupies bytes 0..4, imag 2.0 bytes 4..8 (little-endian components).
    let c64: [u8; 8] = [0x00, 0x00, 0x80, 0x3F, 0x00, 0x00, 0x00, 0x40];
    assert_eq!(c64_pack(1.0, 2.0), c64);
    assert_eq!(c64_unpack(c64), (1.0, 2.0));

    let c128: [u8; 16] = [0, 0, 0, 0, 0, 0, 0xF0, 0x3F, 0, 0, 0, 0, 0, 0, 0x00, 0x40];
    assert_eq!(c128_pack(1.0, 2.0), c128);
    assert_eq!(c128_unpack(c128), (1.0, 2.0));

    // The width is the TOTAL: a c64 element is not a pair of f64 (the sk3 meaning), it is two f32.
    assert_eq!(c64_pack(0.0, 0.0).len() * 8, 64);
    assert_eq!(c128_pack(0.0, 0.0).len() * 8, 128);
}
