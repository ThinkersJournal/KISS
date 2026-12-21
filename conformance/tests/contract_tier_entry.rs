// SPDX-License-Identifier: MIT OR Apache-2.0
//! KISS-CONTRACT-6.8-0002 as amended (CireSnave 2026-12-17, board 677 item 889 "a"): an accuracy-tier entry
//! with no quantity is not a tier, and each quantity is written in an existing pinned form (`max_ulp` a
//! canonical decimal, 6.11-0001; `max_relative` and `max_absolute` a real, 6.11-0010). Oracle:
//! [`kiss_conformance::contract::parse_tier_entry`].

use kiss_conformance::contract::{parse_tier_entry, Real, TierDecline};

// Backs[enforced]: KISS-CONTRACT-6.8-0002 — a tier entry carries at least one of max_ulp, max_relative, max_absolute in its pinned form; an empty entry and a malformed quantity are typed declines
#[test]
fn test_contract_tier_entry_needs_a_quantity_in_pinned_form() {
    // Controls: the accepted forms, so each decline below is the defect and not the harness.
    let (t, tier) = parse_tier_entry("cuda:sm89{max_ulp=0}").expect("max_ulp=0 is a tier");
    assert_eq!((t.as_str(), tier.max_ulp), ("cuda:sm89", Some(0)));
    let (_, tier) = parse_tier_entry("cpu:x86{max_ulp=4,max_relative=f64:3ff0000000000000,max_absolute=f32:3f800000}")
        .expect("all three, in order");
    assert_eq!(tier.max_relative, Some(Real::F64(0x3ff0_0000_0000_0000)));
    assert_eq!(tier.max_absolute, Some(Real::F32(0x3f80_0000)));

    // The declines.
    assert_eq!(parse_tier_entry("cuda:sm89{}"), Err(TierDecline::NoQuantity));
    for bad in ["max_ulp=abc", "max_ulp=", "max_ulp=007", "max_ulp=-1", "max_ulp=1.5"] {
        assert_eq!(
            parse_tier_entry(&format!("cuda:sm89{{{bad}}}")),
            Err(TierDecline::BadQuantityValue("max_ulp".into())),
            "{bad}"
        );
    }
    for bad in ["1.5", "f64:3FF0000000000000", "f32:3ff0000000000000", "f16:3c00", ""] {
        assert_eq!(
            parse_tier_entry(&format!("cuda:sm89{{max_relative={bad}}}")),
            Err(TierDecline::BadQuantityValue("max_relative".into())),
            "{bad:?}"
        );
    }
    assert_eq!(
        parse_tier_entry("cuda:sm89{max_epsilon=0}"),
        Err(TierDecline::UnknownQuantity("max_epsilon".into()))
    );
    assert_eq!(
        parse_tier_entry("cuda:sm89{max_relative=f32:3f800000,max_ulp=0}"),
        Err(TierDecline::OutOfOrderOrDuplicate("max_ulp".into()))
    );
    assert_eq!(
        parse_tier_entry("cuda:sm89{max_ulp=0,max_ulp=1}"),
        Err(TierDecline::OutOfOrderOrDuplicate("max_ulp".into()))
    );
    assert_eq!(parse_tier_entry("cuda:sm89"), Err(TierDecline::MalformedEntry));
    assert_eq!(parse_tier_entry("{max_ulp=0}"), Err(TierDecline::MalformedEntry));
}
