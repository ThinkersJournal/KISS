// SPDX-License-Identifier: MIT OR Apache-2.0
//! KISS-ANNOUNCE-7.1-0003: a producer MUST NOT emit an envelope whose `profiles_len` exceeds the
//! 16-profile cap. `Envelope::encode` only `debug_assert`s the cap, so a release build wrote an
//! over-cap envelope silently; `Envelope::try_encode` is the checked producer path and refuses.

use kiss_conformance::announce::*;

fn with_profiles(n: u16) -> Envelope {
    let mut e = reference_envelope();
    e.profiles = (1..=n).collect();
    e
}

/// Enforces[enforced]: KISS-ANNOUNCE-7.1-0003 — the checked producer path refuses a 17th profile
/// and emits the 16-profile envelope the reader accepts.
#[test]
fn test_announce_producer_never_exceeds_profile_cap() {
    // Control: the cap itself is emitted and round-trips through the reader.
    let at_cap = with_profiles(MAX_PROFILES as u16);
    let bytes = at_cap.try_encode().expect("16 profiles is within the cap");
    assert_eq!(bytes.len(), ENVELOPE_LEN);
    assert_eq!(decode(&bytes), Ok(at_cap));

    // One past the cap, and far past it, are refused with the count named; nothing is emitted.
    for n in [MAX_PROFILES as u16 + 1, 40] {
        assert_eq!(
            with_profiles(n).try_encode(),
            Err(EncodeError::ProfilesOverCap { got: n as usize }),
            "{n} profiles must be refused, not truncated or emitted"
        );
    }
}
