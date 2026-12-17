// SPDX-License-Identifier: MIT OR Apache-2.0
//! KISS-Grammar golden REGION vector artifact (`conformance/corpus/grammar_vectors.json`) — the
//! machine-readable golden region set that now EXISTS in the corpus, giving `KISS-GRAMMAR-8-0004`
//! (≥2 dissimilar implementations interoperate on the golden region vectors) and `-8-0005` (a
//! foreign reader written outside the reference language consumes the region wire form) something
//! to reproduce FROM. #466, on the #349/#365 pattern.
//!
//! ⚠️ THE GAP THIS CLOSES WAS A BINDING, NOT A COVERAGE, GAP. Before this the goldens lived in two
//! places that were not tied together: prose in `spec/grammar.md` Appendix A.1 (headed
//! **informative**), and `const G1_GOLDEN` / `G4_GOLDEN` in `grammar_golden.rs`. Measured at the
//! time: **zero** `read_spec`/`include_str!`/`grammar.md` references across the three golden test
//! files, against 9 in `contract_framing.rs` as a control. The two agreed — checked, they had not
//! drifted — but nothing made them agree. Obligation (2) below is that missing tie.
//!
//! Three obligations, mirroring `contract_vectors.rs`:
//!   1. FRESHNESS (#161): the committed artifact equals `emit_grammar_vectors_json()` byte-for-byte,
//!      so a stale artifact fails CI.
//!   2. APPENDIX AGREEMENT: the codec's bytes equal the hex transcribed in Appendix A.1. A
//!      spec↔codec divergence here is a DECISION (which side moves is per-instance, escalated),
//!      never a silent reconcile — the appendix is hand-maintained prose, as likely wrong as the
//!      codec.
//!   3. PARTIAL, STATED not discovered (16(d)): the artifact renders 2 of the 5 vectors Appendix
//!      A.1 declares, and NAMES the other three rather than omitting them quietly.

use kiss_conformance::grammar;

fn committed_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus/grammar_vectors.json")
}

fn read_spec() -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("spec/grammar.md");
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("cannot read {}: {e}", p.display()))
}

/// Concatenated lowercase hex of the first fenced block after `marker`, taking each line's
/// LEADING hex bytes and stopping at the first non-hex token (the annotation column).
///
/// ⚠️ THIS RETURNS AN EMPTY STRING IF THE MARKER OR FENCE MOVES, AND AN EMPTY STRING WOULD
/// COMPARE UNEQUAL TO THE CODEC BYTES AND FAIL — which is the direction a broken extractor must
/// fail in. The caller additionally asserts a non-trivial length, so "extracted nothing" can never
/// read as "agrees".
fn appendix_hex(md: &str, marker: &str) -> String {
    let start = match md.find(marker) {
        Some(i) => i,
        None => return String::new(),
    };
    let rest = &md[start..];
    let open = match rest.find("```") {
        Some(i) => i,
        None => return String::new(),
    };
    let body = &rest[open + 3..];
    let close = match body.find("```") {
        Some(i) => i,
        None => return String::new(),
    };
    let mut out = String::new();
    for line in body[..close].lines() {
        for tok in line.split_whitespace() {
            let is_hex_byte =
                tok.len() == 2 && tok.chars().all(|c| c.is_ascii_hexdigit());
            if is_hex_byte {
                out.push_str(&tok.to_ascii_lowercase());
            } else {
                break; // the annotation column starts here
            }
        }
    }
    out
}

fn artifact_hex(json_text: &str, id: &str) -> String {
    // ⚠️ PARSED, NOT SLICED. A hand-rolled string search is sensitive to whitespace and field
    // order, so a reformatting of the generator's output would redden these tests while the DATA
    // was still correct — a false red that trains people to edit the test. The crate already has
    // a parser; using it makes the assertion about the data rather than about the layout.
    let doc = kiss_conformance::json::parse(json_text).expect("the artifact must be valid JSON");
    let vectors = doc
        .get("vectors")
        .and_then(|v| v.as_arr())
        .expect("the artifact carries a `vectors` array");
    for v in vectors {
        if v.get("id").and_then(|j| j.as_str()) == Some(id) {
            return v
                .get("wire_hex")
                .and_then(|j| j.as_str())
                .expect("each vector carries `wire_hex`")
                .to_string();
        }
    }
    panic!("vector {id} absent from the artifact");
}

/// (1) FRESHNESS — the committed artifact is byte-identical to a fresh generation. If this fails,
/// regenerate: `cargo run --bin emit_grammar_vectors > conformance/corpus/grammar_vectors.json`.
// harness-internal: freshness of the committed grammar_vectors.json artifact against its generator, no clause asserted
#[test]
fn test_grammar_vectors_artifact_is_fresh() {
    let committed = std::fs::read_to_string(committed_path())
        .expect("conformance/corpus/grammar_vectors.json must exist");
    let fresh = grammar::emit_grammar_vectors_json();
    assert_eq!(
        committed, fresh,
        "grammar_vectors.json is STALE — regenerate with `cargo run --bin emit_grammar_vectors > \
         conformance/corpus/grammar_vectors.json`"
    );
}

/// (2) ⚠️ APPENDIX AGREEMENT — THE BINDING THAT DID NOT EXIST. The codec's region bytes equal the
/// hex Appendix A.1 transcribes. Before this test the spec's bytes and the codec's bytes could
/// diverge with nothing to notice.
///
/// A mismatch is a DECISION, escalated per-instance, never reconciled silently: the appendix is
/// hand-maintained and is as likely to be the wrong side as the codec.
// harness-internal: agreement between the suite's own codec output and the hand-transcribed informative Appendix A.1 hex (fixture/appendix consistency), no clause asserted
#[test]
fn test_grammar_vectors_match_appendix_a1() {
    let md = read_spec();
    let json = grammar::emit_grammar_vectors_json();

    for (marker, id, min_bytes) in [
        ("*Vector G1", "G1", 60usize),
        ("*Vector G4", "G4", 40usize),
    ] {
        let spec_hex = appendix_hex(&md, marker);
        // ⚠️ The extractor must not be able to "agree" by finding nothing.
        assert!(
            spec_hex.len() >= min_bytes * 2,
            "Appendix A.1 extraction for {id} produced {} hex chars — the marker or fence moved, \
             and an empty extraction must never read as agreement",
            spec_hex.len()
        );
        assert_eq!(
            spec_hex,
            artifact_hex(&json, id),
            "spec/grammar.md Appendix A.1 vector {id} and the region codec DISAGREE. This is a \
             decision, not a reconcile: the appendix is hand-maintained prose and may be the wrong \
             side. Escalate rather than editing either to match."
        );
    }
}

/// (3) PARTIAL, STATED not discovered — the artifact declares all five Appendix A.1 vectors, names
/// the three it renders and the two it does not, and its coverage note says what a passing
/// byte-match does and does not establish.
///
/// ⚠️ WITHOUT THIS, A PARTIAL ARTIFACT IS INDISTINGUISHABLE FROM A COMPLETE ONE. That is the whole
/// defect #466 reports one level up: a corpus that does not state its own population lets a reader
/// conclude the gate ranges over more than it does.
// harness-internal: checks the generated artifact states its own rendered/unrendered population, no clause asserted
#[test]
fn test_grammar_vectors_state_their_own_population() {
    let json = grammar::emit_grammar_vectors_json();
    for declared in ["G1", "G2", "G3", "G4", "G5", "S1", "S2", "S3", "S4", "S5", "S6"] {
        assert!(
            json.contains(&format!("\"{declared}\"")),
            "Appendix A.1 declares {declared}; the artifact must name it as rendered or unrendered"
        );
    }
    assert!(
        json.contains("\"rendered_vectors\": [\"G1\", \"G3\", \"G4\", \"G5\", \"S1\", \"S2\", \"S3\", \"S4\", \"S5\", \"S6\"]"),
        "rendered set must be stated"
    );
    assert!(
        json.contains("\"unrendered_vectors\": [\"G2\"]"),
        "the UNRENDERED vectors must be named — a quiet omission is the defect this closes"
    );
    // The note must say what the byte-match does NOT establish, not merely what it covers.
    for phrase in [
        "WHAT THIS DOES NOT CARRY",
        "op vocabulary is NOT exercised",
        "op-CATEGORY",
    ] {
        assert!(
            json.contains(phrase),
            "the coverage note must state its blind spots; missing: {phrase:?}"
        );
    }
}

/// The library builders are the SINGLE definition. Before consolidation `g1_region()` was defined
/// three times across `grammar_golden.rs`, `grammar_canonical.rs` and `grammar_tag.rs` — identical
/// in substance at the time (the only textual difference was a trailing comma), so this pins a
/// hazard closed rather than repairing a drift.
// harness-internal: single-definition check between the suite's library builders and its generated artifact, no clause asserted
#[test]
fn test_grammar_golden_regions_are_singly_defined() {
    let regions = grammar::golden_regions();
    assert_eq!(regions.len(), 9, "G1, G4, G5 and the six Source vectors S1..S6 are the buildable Appendix A.1 vectors");
    let ids: Vec<&str> = regions.iter().map(|r| r.0).collect();
    assert_eq!(ids, ["G1", "G4", "G5", "S1", "S2", "S3", "S4", "S5", "S6"]);
    // The canonical builder and the artifact agree by construction — encode the region here and
    // compare to what the generator emitted, so a divergence between the two paths reddens.
    let json = grammar::emit_grammar_vectors_json();
    for (id, _desc, region) in regions {
        let bytes = grammar::encode(&region).expect("a golden region must encode");
        let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(hex, artifact_hex(&json, id), "builder and artifact disagree for {id}");
    }
}

/// ⚠️ THE DECLARED SET IS DERIVED FROM THE APPENDIX, NOT TYPED — and this is the test that makes
/// that claim falsifiable.
///
/// The first version of this artifact hand-wrote `declared_appendix_vectors` as a literal. That is
/// baracuda's accumulate-on-execution shape: the generator could only ever report what it
/// RENDERED, and the "declared" list beside it was a qualitative claim with **no failure state** —
/// **if Appendix A.1 gained a G6, nothing would notice.** A hand-maintained list guarding against a
/// hand-maintenance failure has exactly one failure mode and it is the one it guards against.
///
/// This test reads the appendix INDEPENDENTLY of the library's parser and requires the two to
/// agree, so a change to either side that the other does not follow reddens.
// harness-internal: checks the suite's declared-vector list is derived from the spec appendix by an independent scan (generator self-consistency), no clause asserted
#[test]
fn test_grammar_declared_vectors_are_derived_from_the_appendix() {
    let md = read_spec();
    // An independent scan: find Appendix A, then every `*Vector <id>` heading in it.
    let start = md.find("## Appendix A").expect("spec/grammar.md must carry Appendix A");
    let rest = &md[start..];
    // ⚠️ NO `rest[3..]` OFFSET. A byte-index skip panics on a short slice and on a
    // non-char boundary, and it bought nothing: `rest` begins at "## Appendix A" with NO
    // leading newline, so the search below cannot match the current heading anyway.
    let end = rest.find("
## ").unwrap_or(rest.len());
    let appendix = &rest[..end];
    let mut expected: Vec<String> = Vec::new();
    for part in appendix.split("*Vector ").skip(1) {
        let id: String = part.chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
        if !id.is_empty() && !expected.contains(&id) {
            expected.push(id);
        }
    }
    // ⚠️ The independent scan must itself find something, or this test agrees with the library by
    // both finding nothing — two broken parsers reading as consensus.
    assert!(
        expected.len() >= 2,
        "the test's own appendix scan found {} vector(s); it cannot validate the library's \
         derivation by agreeing with it on an empty set",
        expected.len()
    );

    assert_eq!(
        grammar::declared_appendix_vectors(),
        expected,
        "the library's derived declared-vector set disagrees with an independent scan of \
         spec/grammar.md Appendix A"
    );

    // ...and the emitted artifact carries the derived set, not a literal.
    let json = grammar::emit_grammar_vectors_json();
    for id in &expected {
        assert!(
            json.contains(&format!("\"{id}\"")),
            "Appendix A declares {id}; the artifact must name it as rendered or unrendered"
        );
    }
}

/// ⚠️ AN UNDECLARED RENDERED VECTOR IS A RAISE, NOT AN EXTRA ROW. If the codec renders a vector the
/// appendix does not name, no count reveals it — the artifact simply carries one more entry. The
/// generator asserts instead, so the artifact cannot claim a vector the specification does not.
// harness-internal: checks every vector the suite's generator renders is declared in the appendix (generator self-consistency), no clause asserted
#[test]
fn test_grammar_rendered_vectors_are_all_declared() {
    let declared = grammar::declared_appendix_vectors();
    for (id, _desc, _region) in grammar::golden_regions() {
        assert!(
            declared.contains(&id.to_string()),
            "golden_regions() renders `{id}`, which Appendix A does not declare"
        );
    }
}

/// The G3 tag vector: the codec's tag bytes equal the hex Appendix A.1 transcribes for the `skip`
/// tag, the artifact states the equal/differ relations among its three authorings, and the `clamp`
/// tag differs from the `skip` tag in exactly the one `oob_policy` byte.
///
/// ⚠️ THE "OMITTED" AUTHORING EQUALS THE STATED ONE BY CONSTRUCTION (the codec takes resolved
/// values; default resolution is KISS-Ops-owned), so equality of those two proves nothing about
/// default resolution and this test does not claim it. What can fail here: the tag canonical form
/// moving, the appendix and the codec drifting, or `oob_policy` ceasing to be identity-bearing.
// harness-internal: agreement between the suite's G3 tag artifact, its codec and the hand-transcribed informative Appendix A.1 hex, no clause asserted
#[test]
fn test_grammar_g3_tag_vectors_match_appendix_a1() {
    let md = read_spec();
    let spec_hex = appendix_hex(&md, "*Vector G3");
    assert!(spec_hex.len() >= 37 * 2, "G3 appendix extraction produced {} hex chars", spec_hex.len());

    let doc = kiss_conformance::json::parse(&grammar::emit_grammar_vectors_json()).expect("valid JSON");
    let g3 = doc
        .get("tag_vectors")
        .and_then(|v| v.as_arr())
        .and_then(|a| a.iter().find(|v| v.get("id").and_then(|j| j.as_str()) == Some("G3")))
        .expect("the artifact carries a G3 tag vector");
    let hex_of = |label: &str| -> String {
        g3.get("authorings")
            .and_then(|a| a.as_arr())
            .and_then(|a| a.iter().find(|v| v.get("label").and_then(|j| j.as_str()) == Some(label)))
            .and_then(|v| v.get("tag_hex"))
            .and_then(|j| j.as_str())
            .unwrap_or_else(|| panic!("no authoring {label}"))
            .to_string()
    };
    let skip = hex_of("oob_policy_skip_stated");
    let omitted = hex_of("oob_policy_omitted_resolves_to_skip");
    let clamp = hex_of("oob_policy_clamp_stated");

    assert_eq!(spec_hex, skip, "Appendix A.1 G3 and the tag codec DISAGREE: a decision, not a reconcile");
    assert_eq!(skip, omitted, "stated skip and omitted (resolved to skip) MUST be byte-equal");
    assert_ne!(skip, clamp, "oob_policy MUST be identity-bearing: clamp differs from skip");
    let diff: Vec<usize> = (0..skip.len() / 2).filter(|i| skip[2 * i..2 * i + 2] != clamp[2 * i..2 * i + 2]).collect();
    assert_eq!(diff.len(), 1, "skip and clamp differ in exactly the oob_policy byte, got {diff:?}");
    assert_eq!(&skip[2 * diff[0]..2 * diff[0] + 2], "01");
    assert_eq!(&clamp[2 * diff[0]..2 * diff[0] + 2], "02");
}
