// SPDX-License-Identifier: MIT OR Apache-2.0
//! Gate for the generated reference-vectors artifact
//! (`conformance/corpus/structure_key_vectors.json`, Classify §6.7, sk4).
//!
//! Four checks, each closing a distinct failure mode:
//!   1. FRESHNESS — the committed file equals `emit_reference_vectors_json()`
//!      byte-for-byte. Byte equality, not parsed: a consumer byte-hashing the file
//!      sees exactly what this test sees, so the test cannot pass on a projection of
//!      the artifact its consumers will trip on.
//!   2. SELF-CONSISTENCY — every positive vector's constructed key serializes to its
//!      pinned token AND round-trips through `from_token` byte-identically (§6.7-0008).
//!   3. DECLINE INTEGRITY — every decline vector's malformed input yields the pinned
//!      typed `KeyDecline`.
//!   4. COVERAGE — the artifact is a superset of every `sk8|` token literal in the
//!      frozen `structure_key_golden.rs`, bound by scanning that source. This is what
//!      lets the artifact be additive: a golden cell can never be silently dropped,
//!      and no second transcription is introduced to drift against the first.

use kiss_conformance::reference_vectors::*;
use kiss_conformance::structure_key::{derive_weight_dtype, from_token, DTYPES, RESERVED_DTYPES};
use std::collections::HashSet;
use std::path::Path;

fn committed_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus/structure_key_vectors.json")
}

/// (1) The committed artifact is byte-identical to a fresh generation. If this fails,
/// regenerate with `cargo run --bin emit_structure_key_vectors > conformance/corpus/structure_key_vectors.json`.
#[test]
fn test_structure_key_vectors_artifact_is_fresh() {
    let committed = std::fs::read(committed_path())
        .expect("conformance/corpus/structure_key_vectors.json is missing — generate it with the emit_structure_key_vectors bin");
    let fresh = emit_reference_vectors_json();
    // Byte equality (the strong check): CRLF or any drift fails here, exactly the
    // class of difference a Windows consumer byte-hashing the file would see.
    assert_eq!(
        committed,
        fresh.as_bytes(),
        "structure_key_vectors.json is STALE or not LF-normalized — regenerate with \
         `cargo run --bin emit_structure_key_vectors > conformance/corpus/structure_key_vectors.json` \
         (and confirm .gitattributes forces LF on it)"
    );
}

/// (2) Every positive vector's key serializes to its pinned token (the Appendix-A
/// spec-tie) and round-trips byte-identically — the same both-directions check the
/// golden test makes, so the artifact's tokens carry the same guarantee.
// Backs[enforced]: KISS-CLASSIFY-6.7-0008 — every published positive key serializes to its pinned token and from_token(token) re-serializes byte-identically.
#[test]
fn positive_vectors_serialize_and_round_trip() {
    for v in positive_vectors() {
        assert_eq!(v.key.to_token(), v.token, "[{}] to_token != pinned token", v.clause);
        let parsed = from_token(v.token)
            .unwrap_or_else(|e| panic!("[{}] from_token declined a positive vector `{}`: {e:?}", v.clause, v.name));
        assert_eq!(parsed, v.key, "[{}] from_token produced a different key for `{}`", v.clause, v.name);
        assert_eq!(parsed.to_token(), v.token, "[{}] round-trip is not byte-identical for `{}`", v.clause, v.name);
    }
}

/// (3) Every decline vector's malformed input yields the pinned typed decline.
// Backs[enforced]: KISS-CLASSIFY-6.7-0009 — every published malformed token is rejected with its pinned typed KeyDecline.
#[test]
fn decline_vectors_answer_the_pinned_decline() {
    for d in decline_vectors() {
        assert_eq!(
            from_token(&d.token),
            Err(d.expected.clone()),
            "[{}] decline vector `{}` did not answer the pinned decline (token: {})",
            d.clause, d.name, d.token
        );
    }
}

/// Extract a JSON string-array field from the parsed artifact. Panics if the key is
/// ABSENT — so a deleted `reserved_dtypes` array (the exact vacuous-guard failure this
/// file defends against) makes the dual-axis test go red, where a whole-document
/// substring search would still find the token in some other array.
fn str_array(doc: &kiss_conformance::json::Json, key: &str) -> Vec<String> {
    doc.get(key)
        .unwrap_or_else(|| panic!("artifact is missing the `{key}` array"))
        .as_arr()
        .unwrap_or_else(|| panic!("artifact `{key}` is not an array"))
        .iter()
        .map(|j| j.as_str().expect("array element must be a string").to_string())
        .collect()
}

/// (4) The dual axis is machine-readable, correct, AND its guard DISCRIMINATES the two
/// axes — the defect this whole file defends against, previously present inside its own
/// test. Every assertion is against the PARSED per-key arrays, not a whole-document
/// substring: a reserved token being present "somewhere" (it is always in the
/// recognition set) can no longer make a reserved/usable assertion pass vacuously.
/// Deleting `reserved_dtypes` panics in `str_array`; emptying or mis-filling it fails
/// the membership/length assertions — verified by scratch deletion in the PR #161 review.
#[test]
fn test_dual_axis_is_present_and_discriminates() {
    assert_eq!(DTYPES.len(), 36, "recognition set must be 36 tokens");
    assert_eq!(RESERVED_DTYPES.len(), 4, "four reserved tokens");
    assert_eq!(DTYPES.iter().filter(|d| !RESERVED_DTYPES.contains(d)).count(), 32, "usable const = 32");

    let doc = kiss_conformance::json::parse(&emit_reference_vectors_json())
        .expect("the emitted artifact must be valid JSON");

    let recognition = str_array(&doc, "dtype_recognition_set");
    let usable = str_array(&doc, "dtype_usable_set");
    let reserved = str_array(&doc, "reserved_dtypes");

    // counts equal the ACTUAL array lengths — a declared count that lies about its
    // array is caught here, not assumed equal to 36/32.
    assert_eq!(doc.get("recognition_count").and_then(|j| j.as_u64()), Some(recognition.len() as u64), "recognition_count must equal its array length");
    assert_eq!(doc.get("usable_count").and_then(|j| j.as_u64()), Some(usable.len() as u64), "usable_count must equal its array length");
    assert_eq!(recognition.len(), 36);
    assert_eq!(usable.len(), 32);
    assert_eq!(reserved.len(), 4);
    assert_eq!(doc.get("structure_key_schema_version").and_then(|j| j.as_u64()), Some(8));
    assert_eq!(doc.get("token_prefix").and_then(|j| j.as_str()), Some("sk8"));
    // `source_commit` was dropped (#218, 0.6.19); this records why it was never asserted. `doc` is the emitter's own output and the
    // emitter writes SOURCE_COMMIT into that field, so comparing the two compares a
    // value to itself and cannot fail — verified by mutating the constant to a bogus
    // value, after which this test still passed. The committed-vs-fresh byte equality
    // in `test_structure_key_vectors_artifact_is_fresh` catches that same mutation
    // (it fails STALE), so the obligation is covered non-vacuously there, not here.

    // the discriminating per-axis assertions: each reserved token is in the reserved
    // ARRAY, present in recognition, and ABSENT from usable — the three a whole-document
    // substring search could not tell apart.
    for r in RESERVED_DTYPES {
        let r = r.to_string();
        assert!(reserved.contains(&r), "{r} must be in the reserved_dtypes array");
        assert!(recognition.contains(&r), "{r} must be recognized (recognition surface)");
        assert!(!usable.contains(&r), "{r} must NOT be usable (byte-match surface)");
    }
    // a KNOWN-usable token must NOT be in the reserved array (so `reserved` is not just
    // "everything") — the counterexample a whole-document search would wrongly pass.
    assert!(!reserved.contains(&"f32".to_string()), "a usable dtype must not appear in reserved_dtypes");
    // usable is exactly recognition minus reserved.
    for d in &recognition {
        assert_eq!(usable.contains(d), !reserved.contains(d), "usable = recognition minus reserved (failed for {d})");
    }
}

/// (5) The target axis is machine-readable AND its per-vector tag is cross-checked
/// against the SERIALIZED token, never against its own derivation — so it cannot pass
/// vacuously. There is no typed namespace enum on `StructureKey.target`, so the emitter
/// derives `target_namespace` from the target; this test re-derives the namespace by its
/// OWN independent split of the token's field-3 and asserts they agree, which catches an
/// emitter that split differently (proven by mutation in the PR #161 review). It also
/// pins `target` == the token's serialized field-3, which catches a `to_token` that
/// mangled the target.
#[test]
fn test_target_axis_is_machine_readable_and_cross_checked() {
    let doc = kiss_conformance::json::parse(&emit_reference_vectors_json())
        .expect("artifact must be valid JSON");

    let namespaces = str_array(&doc, "target_namespaces");
    assert!(namespaces.contains(&"cuda".to_string()), "cuda must be a target namespace");
    assert!(namespaces.contains(&"vulkan".to_string()), "vulkan must be a target namespace");

    let positives = doc.get("positive_vectors").and_then(|j| j.as_arr()).expect("positive_vectors array");
    let mut saw_vulkan = false;
    for v in positives {
        let target = v.get("target").and_then(|j| j.as_str()).expect("each positive has a target");
        let ns = v.get("target_namespace").and_then(|j| j.as_str()).expect("each positive has a target_namespace");
        let token = v.get("token").and_then(|j| j.as_str()).expect("each positive has a token");

        // cross-check 1 (direct field vs serialized token): `target` must equal the
        // token's field-3 — a `to_token` that mangled the target breaks this.
        let field3 = token.split('|').nth(3).expect("token has a field 3");
        assert_eq!(target, field3, "target field must equal the token's serialized field-3 ({token})");

        // cross-check 2 (INDEPENDENT re-derivation): the namespace, split HERE by the
        // test from the serialized token, must equal the emitted `target_namespace`. The
        // test's split does not call the emitter's helper, so an emitter that split on the
        // wrong byte fails here rather than agreeing with itself.
        let expected_ns = field3.split(':').next().expect("field-3 namespace");
        assert_eq!(ns, expected_ns, "target_namespace must be the namespace of the serialized token target ({token})");

        if ns == "vulkan" {
            saw_vulkan = true;
        }
    }
    assert!(saw_vulkan, "the vulkan-target vector must be tagged target_namespace=vulkan");
}

/// Extract every double-quoted string literal in `src` that looks like a full
/// `structure_key` token: begins `sk8|` and carries at least the 9 mandatory fields.
/// Fragments used as `replacen` needles (`"sk8|"`, `"sk8|ew2|f32"`) have fewer fields
/// and are excluded, as are the other-version literals (`"sk9"`, `"sk04"`) which do
/// not begin `sk8|`. No regex crate — the harness is stdlib-only (§6.5).
fn scan_sk4_token_literals(src: &str) -> Vec<String> {
    let bytes = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            // capture until the next unescaped double quote (token literals contain
            // no backslash escapes, but handle `\"` defensively).
            let mut j = i + 1;
            let mut lit = String::new();
            while j < bytes.len() && bytes[j] != b'"' {
                if bytes[j] == b'\\' && j + 1 < bytes.len() {
                    lit.push(bytes[j + 1] as char);
                    j += 2;
                } else {
                    lit.push(bytes[j] as char);
                    j += 1;
                }
            }
            if lit.starts_with("sk8|") && lit.split('|').count() >= 9 {
                out.push(lit);
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    out
}

/// (4-coverage) The artifact is a superset of every full `sk8|` token literal the
/// frozen golden test pins — bound by scanning the golden source, additively, without
/// refactoring it. A golden cell dropped from the artifact fails here, naming the token.
// harness-internal: checks the generated vectors artifact covers every token literal in the golden test source; no clause is verified.
#[test]
fn artifact_covers_every_golden_token_literal() {
    let golden_src = include_str!("structure_key_golden.rs");
    let golden_tokens = scan_sk4_token_literals(golden_src);
    assert!(
        golden_tokens.len() >= 20,
        "scan found only {} golden token literals — the scanner likely broke, not the coverage",
        golden_tokens.len()
    );

    let published: std::collections::HashSet<String> = positive_vectors()
        .iter()
        .map(|v| v.key.to_token())
        .chain(decline_vectors().into_iter().map(|d| d.token))
        .collect();

    let missing: Vec<&String> = golden_tokens.iter().filter(|t| !published.contains(*t)).collect();
    assert!(
        missing.is_empty(),
        "the reference artifact is missing golden token literal(s) — publish them or the byte-match \
         set under-covers the frozen golden:\n{}",
        missing.iter().map(|t| format!("  {t}")).collect::<Vec<_>>().join("\n")
    );
}

/// (6) INJECTIVITY of the decline wire. `decline_wire`'s exhaustiveness (E0004) proves
/// every `KeyDecline` variant maps to SOMETHING; nothing proves two variants don't map to
/// the SAME string. That failure is silent — a green build, a complete leg report, two
/// declines collapsed into one, and a run that then agrees with the reference for the
/// WRONG reason (worse than disagreeing, which gets investigated). Assert the wire kinds
/// are pairwise distinct against a PINNED count (asserted counts are pinned, not computed:
/// a new variant is an E0004 in decline_wire, and this count is the deliberate second
/// gate). Discrimination proven by seeding a duplicate name in the PR #161 review.
// harness-internal: the harness's own KeyDecline-to-wire-string mapping is injective; a property of the reference code, not of a clause.
#[test]
fn decline_wire_kinds_are_injective() {
    let kinds = all_decline_wire_kinds();
    // pinned — bump deliberately when a KeyDecline variant is added.
    assert_eq!(kinds.len(), 27, "pinned decline-variant count; bump when KeyDecline grows");
    let distinct: HashSet<&&str> = kinds.iter().collect();
    assert_eq!(
        distinct.len(),
        kinds.len(),
        "decline wire kinds MUST be pairwise distinct (injectivity) — two variants share a string: {kinds:?}"
    );
}

/// (7) BOUNDARY of the byte-match's dtype coverage — makes `coverage_note` EXECUTABLE so its
/// claim cannot quietly stop being true. The positive vectors place only a few of the 22
/// usable dtypes in the dtype position, so a byte-match against this set cannot see a
/// dtype-spelling divergence on a token that never appears (Unpopped's c128→c127 survived
/// their leg green; the dtype MANIFEST is the vocabulary instrument and catches it by name).
/// Counts are PINNED so a future reader sees "3 → 7", not a bare boolean flip.
///
/// IF THIS FAILS: the positive vectors now exercise MORE dtype vocabulary than `coverage_note`
/// claims. THAT IS AN IMPROVEMENT, not a regression. The fix is to update `coverage_note` in
/// `src/reference_vectors.rs` AND the pinned counts in THIS test to the new numbers. Do NOT
/// delete vectors to make this green — that reverts the very improvement the guard detects.
// harness-internal: keeps the artifact's coverage_note text true against the artifact's own vectors; no clause is verified.
#[test]
fn coverage_note_boundary_dtype_position_is_a_strict_subset() {
    let doc = kiss_conformance::json::parse(&emit_reference_vectors_json()).expect("valid JSON");
    let positives = doc.get("positive_vectors").and_then(|j| j.as_arr()).expect("positive_vectors array");
    let usable = str_array(&doc, "dtype_usable_set");
    let usable_set: HashSet<&str> = usable.iter().map(|s| s.as_str()).collect();

    // distinct dtypes in the DTYPE POSITION (token field 2). `unwrap_or_else` names the
    // token+field so a format drift reports the format, not `Option::unwrap()`.
    let in_dtype_pos: HashSet<&str> = positives
        .iter()
        .map(|v| {
            let token = v
                .get("token")
                .and_then(|j| j.as_str())
                .unwrap_or_else(|| panic!("positive vector has no string `token`"));
            token
                .split('|')
                .nth(2)
                .unwrap_or_else(|| panic!("token has no field-2 (dtype position): {token}"))
        })
        .collect();
    // distinct USABLE dtypes appearing ANYWHERE (dtype pos + contraction/acc-mp subfields).
    let anywhere: HashSet<&str> = positives
        .iter()
        .flat_map(|v| {
            let token = v
                .get("token")
                .and_then(|j| j.as_str())
                .unwrap_or_else(|| panic!("positive vector has no string `token`"));
            token
                .split(|c| c == '|' || c == '/' || c == ';')
                .filter(|f| usable_set.contains(f))
                .collect::<Vec<_>>()
        })
        .collect();

    // direction-NEUTRAL pinned guard (see `check_pinned_coverage`): it states what it OBSERVED
    // before prescribing, so an equality miss on a DECREASE isn't reported as an improvement.
    check_pinned_coverage("dtypes in the dtype position", in_dtype_pos.len(), 8, format!("{in_dtype_pos:?}"));
    check_pinned_coverage("usable dtypes appearing anywhere", anywhere.len(), 13, format!("{anywhere:?}"));
    // the boundary the note states: strictly fewer than the 24 usable tokens are exercised.
    assert!(
        in_dtype_pos.len() < usable.len(),
        "dtype-position coverage must be a strict subset of the {} usable tokens",
        usable.len()
    );
}

/// Direction-neutral pinned-count check for the coverage boundary. Reports observed vs pinned,
/// says WHICH WAY it moved, and prescribes per direction: an INCREASE is a coverage improvement
/// (update `coverage_note` + the pin); a DECREASE is a regression (a vector was lost or changed —
/// RESTORE it, do NOT lower the pin). A guard that prescribes a response must first state what it
/// observed, or an equality miss on a decrease is reported as the improvement it is not.
fn check_pinned_coverage(what: &str, observed: usize, pinned: usize, detail: String) {
    if observed == pinned {
        return;
    }
    let (dir, prescribe) = if observed > pinned {
        (
            "INCREASED — coverage improved",
            "update `coverage_note` in src/reference_vectors.rs AND this pinned count to the new number",
        )
    } else {
        (
            "DECREASED — coverage regressed",
            "a vector was lost or changed; RESTORE it — do NOT lower the pin to match",
        )
    };
    panic!("{what}: observed {observed} vs pinned {pinned} — {dir}. {prescribe}. Never silently re-baseline. Saw: {detail}");
}

/// (8) `coverage_note` claims rule (d) — rejecting the all-default redundant `(acc+mp)` —
/// is covered by a DECLINE vector, because the POSITIVE byte-match is structurally blind to
/// it (a decline-side rule; Fuel found this by seeded sabotage: removing the enforcement left
/// the positive byte-match green because every published `(acc+mp)` positive genuinely
/// deviates). Make the "covered here" half of the note executable: if the redundant decline
/// vector were removed, the note would be a lie and this test names why.
// harness-internal: checks the artifact still publishes the RedundantAccMpField decline vector its coverage_note claims; presence of a fixture, not a decode check.
#[test]
fn rule_d_is_covered_by_a_redundant_decline_vector() {
    let doc = kiss_conformance::json::parse(&emit_reference_vectors_json()).expect("valid JSON");
    let declines = doc.get("decline_vectors").and_then(|j| j.as_arr()).expect("decline_vectors array");
    let has_rule_d = declines
        .iter()
        .any(|d| d.get("decline").and_then(|j| j.as_str()) == Some("RedundantAccMpField"));
    assert!(
        has_rule_d,
        "coverage_note claims rule (d) is covered by a RedundantAccMpField decline vector \
         (redundant_acc_mp_all_default) — that vector is gone, so the note is now false. The positive \
         byte-match is blind to rule (d); restore the decline vector, do NOT weaken the note."
    );
}

/// (9) Every repo path cited in `coverage_note` must EXIST. The note's job is to tell a reader
/// WHICH instrument closes the gap; a citation to a path that does not resolve fails in exactly
/// the "gap unclosed" direction — the reader searches, finds nothing, concludes coverage is
/// missing. This catches the rotted/wrong-citation class that put `kiss_dtype_manifest` (a
/// nonexistent tool) into the note before this guard existed.
// harness-internal: checks the repo paths cited in the artifact's coverage_note exist; documentation hygiene of the artifact.
#[test]
fn coverage_note_cited_paths_exist() {
    let doc = kiss_conformance::json::parse(&emit_reference_vectors_json()).expect("valid JSON");
    let note = doc.get("coverage_note").and_then(|j| j.as_str()).expect("coverage_note is a string");
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("crate dir has a parent (repo root)");
    // repo-relative path-like tokens: contain a '/' and end in a source/data extension.
    let cited: Vec<&str> = note
        .split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | ',' | ';'))
        .filter(|t| t.contains('/') && (t.ends_with(".py") || t.ends_with(".json") || t.ends_with(".rs")))
        .collect();
    assert!(!cited.is_empty(), "coverage_note should cite at least one instrument path so the gap is attributable");
    for p in cited {
        assert!(
            repo_root.join(p).exists(),
            "coverage_note cites `{p}`, which does not exist in the repo — a dead citation reads as \
             'coverage missing'. Point at the real path (fix in src/reference_vectors.rs)."
        );
    }
}

// ---------------------------------------------------------------------------
// #200 — vocabulary provenance for maintainer-owned namespaces.
// ---------------------------------------------------------------------------

/// The `**Vocabulary version:** N` header of a namespace document.
///
/// A missing document, or a header this cannot parse, is a HARD FAILURE — never a
/// skip. A checker that passes when it could not find the thing it checks is
/// strictly worse than no checker: it now reports on a property it did not
/// examine, which is the exact shape #200 exists to close.
fn doc_vocab_version(ns: &str) -> u32 {
    let path = format!("{}/../spec/namespaces/{}.md", env!("CARGO_MANIFEST_DIR"), ns);
    let md = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!("#200: no vocabulary document for namespace `{ns}:` at {path} ({e}). \
                The artifact embeds a token in this namespace, so its grammar MUST be \
                locatable; a validator that cannot find it must fail, not pass.")
    });
    let marker = "**Vocabulary version:**";
    let i = md.find(marker).unwrap_or_else(|| {
        panic!("#200: {path} carries no `{marker} N` header — the version this \
                artifact's tokens are generated against is unstateable.")
    });
    md[i + marker.len()..]
        .split_whitespace()
        .next()
        .and_then(|t| t.trim_matches(|c: char| !c.is_ascii_digit()).parse().ok())
        .unwrap_or_else(|| panic!("#200: {path}'s `{marker}` header is unparseable"))
}

/// The capability-set field arity the document's grammar line declares, counted
/// from the fenced `\u{3c}namespace\u{3e}:` template. Same hard-failure discipline.
fn doc_field_arity(ns: &str) -> usize {
    let path = format!("{}/../spec/namespaces/{}.md", env!("CARGO_MANIFEST_DIR"), ns);
    let md = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("#200: no vocabulary document for `{ns}:` at {path} ({e})"));
    let line = md
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with(&format!("{ns}:")))
        .unwrap_or_else(|| panic!("#200: {path} declares no `{ns}:` grammar line to count fields from"));
    line[ns.len() + 1..].split('.').count()
}

/// #200 — every namespace the artifact embeds states a vocabulary version and a
/// field arity, and BOTH agree with the maintainer's document.
///
/// This is the tie that makes the pinned table falsifiable. Without it the table is
/// a second copy of a fact owned elsewhere, and a vocabulary bump moves the document
/// while the artifact keeps publishing the old spelling — which is exactly what
/// happened: `vulkan.md` reached v4 (five fields) while this artifact published a
/// four-field token, and three consumers byte-matched it because every one of them
/// copied the token from here rather than deriving it.
// harness-internal: checks the generator's pinned vocabulary-version/arity table agrees with spec/namespaces/*.md; generator-versus-document consistency.
#[test]
fn reference_vectors_match_the_namespace_documents() {
    use kiss_conformance::reference_vectors::*;
    assert!(!NAMESPACE_VOCAB_VERSIONS.is_empty(), "#200: the version table is empty");
    for (ns, version, arity) in NAMESPACE_VOCAB_VERSIONS {
        assert_eq!(
            *version, doc_vocab_version(ns),
            "#200: `{ns}` pinned at vocabulary version {version}, but spec/namespaces/{ns}.md \
             declares a different one. The artifact's tokens were generated against the pinned \
             version; the document has moved. Regenerate, then update the pin."
        );
        assert_eq!(
            *arity, doc_field_arity(ns),
            "#200: `{ns}` pinned at {arity} capability-set field(s), but its grammar line \
             declares a different count."
        );
    }
}

/// #200 req 1/2 — the artifact states a version for EVERY namespace it embeds, and
/// states it unconditionally.
///
/// Unconditional is the point: a field that appears only when something moves is
/// indistinguishable from a field nobody remembered to write.
// harness-internal: checks the emitted artifact JSON states a vocabulary version for every namespace its vectors embed; generator output shape.
#[test]
fn reference_vectors_state_a_vocabulary_version_for_every_namespace() {
    use kiss_conformance::reference_vectors::*;
    let json = emit_reference_vectors_json();
    assert!(json.contains("\"namespace_vocabulary_versions\""), "#200: the artifact states none");
    for v in positive_vectors() {
        let (ns, _) = v.key.target.split_once(':').unwrap_or_else(|| {
            panic!("#200: vector `{}` has target `{}` with no `<namespace>:` prefix (§6.8-0001)", v.name, v.key.target)
        });
        assert!(
            json.contains(&format!("\"{ns}\": {}", namespace_vocab_version(ns))),
            "#200: vector `{}` embeds namespace `{ns}:` but the artifact states no version for it",
            v.name
        );
    }
}

/// Backs[enforced]: KISS-CONFORM-6.3-0006 — injectivity of the declines the ARTIFACT PUBLISHES.
///
/// `decline_wire_kinds_are_injective` asserts pairwise distinctness over
/// `all_decline_wire_kinds()` — the `KeyDecline` enum's wire strings. That is a
/// property of the CODE. The clause obliges a property of the FILE, and the two
/// populations differ: the enum carries 21 wire kinds, the artifact publishes 17
/// decline vectors. A collision introduced by a GENERATION change leaves the enum
/// untouched, so the enum-side check stays green through exactly the failure this
/// one exists to catch.
///
/// Vector count and distinct-token count are asserted SEPARATELY and phrased
/// against each other. A single `set.len()` assertion cannot tell "17 distinct
/// tokens" from "17 vectors that collapsed to 17 distinct tokens by luck" — and a
/// map keyed by token reports its DISTINCT count as its length, so bumping a
/// pinned total passes even when two vectors have collided.
#[test]
fn test_published_declines_are_injective_by_token() {
    use std::collections::BTreeSet;
    let raw = std::fs::read_to_string(
        concat!(env!("CARGO_MANIFEST_DIR"), "/corpus/structure_key_vectors.json"),
    )
    .expect("published artifact must be readable");

    // The artifact is the subject, so read what it literally contains rather than a
    // parsed projection. `positive_vectors` and `decline_vectors` are separate arrays
    // and the clause's subject is the DECLINES, so split on the array boundary first:
    // filtering all `"token"` fields by an `sk` prefix does NOT separate them — every
    // positive token carries the same prefix, so such a filter silently asserts over
    // the union while its name claims otherwise.
    let split = raw
        .find("\"decline_vectors\"")
        .expect("artifact must publish a decline_vectors array");
    let tokens_in = |region: &str| -> Vec<String> {
        region
            .match_indices("\"token\": \"")
            .map(|(i, m)| {
                let rest = &region[i + m.len()..];
                rest[..rest.find('"').expect("token string must terminate")].to_string()
            })
            .collect()
    };
    let positives = tokens_in(&raw[..split]);
    let declines = tokens_in(&raw[split..]);

    // Vacuity guard: injectivity over an empty set holds trivially and proves nothing.
    assert!(
        !declines.is_empty(),
        "vacuity guard: the artifact published no decline tokens, so decline injectivity          would hold trivially"
    );
    assert!(
        !positives.is_empty(),
        "vacuity guard: no positive tokens found, so the array split located the wrong          boundary and `declines` may be the whole file"
    );
    // Every decline vector carries exactly one token: this pins the COUNT and
    // independently confirms the split, since a mis-placed boundary would leave the
    // two tallies disagreeing.
    let declared = raw[split..].matches("\"decline\": \"").count();
    assert_eq!(
        declines.len(),
        declared,
        "each decline vector MUST publish exactly one token: {} tokens against {}          `decline` fields",
        declines.len(),
        declared,
    );

    // The obligation: the published decline kinds are pairwise distinct. Vector count
    // and distinct-token count asserted separately and phrased against each other.
    let distinct: BTreeSet<&String> = declines.iter().collect();
    assert_eq!(
        distinct.len(),
        declines.len(),
        "published DECLINE tokens MUST be pairwise distinct: {} vectors collapsed to {}          distinct tokens — two declines share a token, so a consumer keying by token          silently drops one and the decline set stops discriminating",
        declines.len(),
        distinct.len(),
    );

    // A decline token equal to a positive token is the same collision across the array
    // boundary, and neither per-array check alone would see it.
    let pos: BTreeSet<&String> = positives.iter().collect();
    let shared: Vec<&&String> = distinct.intersection(&pos).collect();
    assert!(
        shared.is_empty(),
        "a decline token MUST NOT equal a positive token — a consumer cannot tell which          answer the vector demands: {shared:?}"
    );
}

/// KISS-CLASSIFY-6.6-0019 — DEMONSTRATE that `gem_weight_role_discriminator` discriminates
/// in BYTES, not merely in the dtype it names. Reconstruct its cell two ways — the weight
/// role resolved by the caller hint (slot 0 -> the weight `i4`) vs by a fixed operand-1 read
/// (slot 1 -> the scale `f8e8m0`) — and show the tokens DIFFER. The hint resolution reproduces
/// the published golden byte-for-byte; the positional read yields a different, wrong token
/// (names the scale where the weight is meant). The trigger population is empty today — no
/// foreign emitter derives this cell (§6.6-0019's coverage note) — but the artifact CAN fail:
/// flatten the operands to one dtype and the two resolutions collapse to identical bytes, which
/// is exactly what would silently destroy the detector.
// harness-internal: shows the corpus vector would change bytes under a positional weight read; it indexes the slot it is given, so no implementation's weight-role inference is checked.
#[test]
fn gem_weight_role_vector_discriminates_in_bytes() {
    let operand_dtypes = ["i4", "f8e8m0", "bf16"]; // [weight, weight_scale, activation]
    let golden = positive_vectors()
        .into_iter()
        .find(|v| v.name == "gem_weight_role_discriminator")
        .expect("discriminating vector present in the corpus");

    // The hint resolution (weight = operand 0) IS the published golden.
    assert_eq!(golden.key.to_token(), golden.token, "golden is self-consistent");
    assert_eq!(derive_weight_dtype(&operand_dtypes, 0), "i4");

    // The positional resolution: same cell, `<wdt>` read from a fixed operand-1 slot.
    let mut positional = golden.key.clone();
    let c = positional
        .contraction
        .as_mut()
        .expect("the discriminating vector must be a gem cell with a contraction group");
    c.wdt = derive_weight_dtype(&operand_dtypes, 1).to_string(); // the scale, f8e8m0
    let positional_token = positional.to_token();

    // The detector's whole worth: a wrong resolution yields DIFFERENT BYTES.
    assert_ne!(
        golden.token, positional_token,
        "weight-role resolution must change the token bytes, or the vector detects nothing"
    );
    assert!(
        positional_token.contains("/f8e8m0/"),
        "a positional (operand-1) emitter names the scale dtype: {positional_token}"
    );
    assert!(
        golden.token.contains("/i4/f32/bf16/"),
        "the golden pins the weight dtype i4: {}",
        golden.token
    );
}

/// KISS-CONFORM-6.3-0010 — the artifact's normative surface is declared in THREE parts,
/// and this test is exhaustive over the artifact's top-level members: a member added
/// without being classified fails here. That is the point. A two-part
/// vectors-versus-metadata reading would make the scoping declarations non-normative,
/// and a consumer scoping its run on `dtype_usable_set` would be relying on something
/// the spec had told it not to.
#[test]
fn test_reference_artifact_normative_surface_is_declared() {
    use kiss_conformance::json::Json;

    // (a) VECTOR CONTENT — non-empty, and normative. The obligation differs by array:
    // positives bind a PRODUCER (reproduce byte-exact per entry); declines bind a reader
    // (reach the pinned decline) and a producer (never emit the input);
    // target_match_vectors binds a MATCHER (return each entry's pinned expect_match).
    const VECTOR_CONTENT: &[&str] =
        &["positive_vectors", "decline_vectors", "target_match_vectors"];
    // (b) SCOPING DECLARATIONS — read to decide what this is and which runs apply.
    const SCOPING: &[&str] = &[
        "schema",
        "structure_key_schema_version",
        "token_prefix",
        "dtype_recognition_set",
        "dtype_usable_set",
        "reserved_dtypes",
        "target_namespaces",
        "namespace_vocabulary_versions",
        "recognition_count",
        "usable_count",
    ];
    // (c) PROVENANCE AND COMMENTARY — never a conformance surface; freely addable.
    const PROVENANCE: &[&str] = &[
        "generated_from",
        "clause",
        "coverage_note",
        "dtype_axis_note",
        "mapping_guard_note",
        "namespace_vocabulary_note",
        "target_axis_note",
        "target_match_note",
    ];

    let doc = kiss_conformance::json::parse(&emit_reference_vectors_json())
        .expect("KISS-CONFORM-6.3-0010: the emitted artifact must be valid JSON");

    // (a) present AND non-vacuous — an empty vector array would satisfy "present".
    for k in VECTOR_CONTENT {
        let n = doc.get(k).and_then(|j| j.as_arr()).map_or(0, |a| a.len());
        assert!(
            n > 0,
            "KISS-CONFORM-6.3-0010(a): `{k}` is the normative vector content and must be \
             present and non-empty; found {n} entries"
        );
    }
    // (a) a decline input is never a producer's output: no positive token may be one.
    let declined: HashSet<String> = decline_vectors().into_iter().map(|d| d.token).collect();
    for v in positive_vectors() {
        assert!(
            !declined.contains(v.token),
            "KISS-CONFORM-6.3-0010(a): positive vector `{}` emits a token that is also a \
             decline input: {}",
            v.name,
            v.token
        );
    }
    // (b) present — a consumer is entitled to rely on these.
    for k in SCOPING {
        assert!(
            doc.get(k).is_some(),
            "KISS-CONFORM-6.3-0010(b): scoping declaration `{k}` is absent; a consumer \
             scopes its run on it"
        );
    }

    // The teeth: the classification is EXHAUSTIVE over the artifact's members. A member
    // added to the artifact without a class fails here rather than defaulting silently
    // into whichever category the next reader assumes.
    let actual: HashSet<&str> = match &doc {
        Json::Obj(m) => m.iter().map(|(k, _)| k.as_str()).collect(),
        _ => panic!("KISS-CONFORM-6.3-0010: the artifact must be a JSON object"),
    };
    let classified: HashSet<&str> = VECTOR_CONTENT
        .iter()
        .chain(SCOPING.iter())
        .chain(PROVENANCE.iter())
        .copied()
        .collect();

    let unclassified: Vec<&&str> = actual.difference(&classified).collect();
    let phantom: Vec<&&str> = classified.difference(&actual).collect();
    assert!(
        unclassified.is_empty(),
        "KISS-CONFORM-6.3-0010: artifact member(s) {unclassified:?} are not classified \
         into (a) vector content, (b) scoping declaration, or (c) provenance. Classify \
         them in the clause AND here — an unclassified member has no declared normative \
         status, which is the defect this clause exists to close."
    );
    assert!(
        phantom.is_empty(),
        "KISS-CONFORM-6.3-0010: {phantom:?} are classified but absent from the artifact — \
         the classification has gone stale against the file it describes."
    );
}

/// KISS-CONFORM-6.3-0011 — cardinality of a published vector array is not a conformance
/// surface, and the reference suite demonstrates the rule on its own corpus checks: no
/// test in this suite asserts an EQUALITY on a published vector array's length. A lower
/// bound is fine (non-vacuity); an equality would make corpus growth a breaking change
/// for anyone copying the reference's shape.
#[test]
fn test_published_vector_counts_are_not_a_conformance_surface() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut scanned = 0usize;
    let mut offenders: Vec<String> = Vec::new();

    for entry in std::fs::read_dir(&dir).expect("KISS-CONFORM-6.3-0011: tests/ must be readable") {
        let p = entry.expect("readable dir entry").path();
        if p.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let src = std::fs::read_to_string(&p).expect("readable test source");
        scanned += 1;

        // Scan by MACRO INVOCATION, not by line. A line-based scan is disarmed by a
        // newline -- and rustfmt wraps a long `assert_eq!` across lines as a matter of
        // course, so the guard would stop enforcing the moment someone formats the file,
        // while still being present and still green. Found by review before it could
        // happen; it is the defect this whole PR is about, inside this PR's own guard.
        //
        // For each `assert_eq!`, take the text up to the terminating `;` (bounded) and
        // test the WHOLE invocation for the vector array and `len()`.
        let bytes = src.as_bytes();
        let mut i = 0usize;
        while let Some(rel) = src[i..].find("assert_eq!") {
            let start = i + rel;
            // Skip a match inside a line comment.
            let line_start = src[..start].rfind('\n').map_or(0, |n| n + 1);
            let before = &src[line_start..start];
            if before.trim_start().starts_with("//") {
                i = start + "assert_eq!".len();
                continue;
            }
            let end = src[start..]
                .find(';')
                .map_or(bytes.len(), |e| start + e);
            let inv = &src[start..end];
            let touches_vectors =
                inv.contains("positive_vectors") || inv.contains("decline_vectors");
            if touches_vectors && inv.contains("len()") {
                let line_no = src[..start].matches('\n').count() + 1;
                offenders.push(format!(
                    "{}:{}: {}",
                    p.file_name().unwrap().to_string_lossy(),
                    line_no,
                    inv.split_whitespace().collect::<Vec<_>>().join(" ")
                ));
            }
            i = start + "assert_eq!".len();
        }
    }

    // Non-vacuity: a scan that read nothing would pass this test trivially.
    assert!(
        scanned >= 5,
        "KISS-CONFORM-6.3-0011: scanned only {scanned} test files — the scan is not \
         reading the suite, so a clean result means nothing"
    );
    assert!(
        offenders.is_empty(),
        "KISS-CONFORM-6.3-0011: exact-count assertion(s) on a published vector array:\n  {}\n\
         Cardinality is not a conformance surface — the corpus grows additively. Use a \
         LOWER BOUND for non-vacuity. If this is a deliberate re-vendor tripwire, it \
         belongs in a consumer's own tree, not in the reference suite that defines the rule.",
        offenders.join("\n  ")
    );
}

// ============================================================================
// KISS-CLASSIFY-6.8-0002 — the match vectors, and proof that they discriminate
// ============================================================================

/// One parsed `target_match_vectors` row.
struct MatchRow {
    name: String,
    axis: String,
    left: String,
    right: String,
    expect_match: bool,
    left_token: String,
    right_token: String,
}

fn match_rows(doc: &kiss_conformance::json::Json) -> Vec<MatchRow> {
    let f = |o: &kiss_conformance::json::Json, k: &str| -> String {
        o.get(k)
            .and_then(|j| j.as_str())
            .unwrap_or_else(|| panic!("match vector row is missing string member `{k}`"))
            .to_string()
    };
    doc.get("target_match_vectors")
        .and_then(|j| j.as_arr())
        .expect("artifact must carry a `target_match_vectors` array")
        .iter()
        .map(|o| MatchRow {
            name: f(o, "name"),
            axis: f(o, "axis"),
            left: f(o, "left"),
            right: f(o, "right"),
            expect_match: match o.get("expect_match") {
                Some(kiss_conformance::json::Json::Bool(b)) => *b,
                _ => panic!("match vector row `{}` has no boolean `expect_match`", f(o, "name")),
            },
            left_token: f(o, "left_token"),
            right_token: f(o, "right_token"),
        })
        .collect()
}

/// The capability-set suffix (everything after the first colon).
fn cap_of(t: &str) -> &str {
    t.split_once(':').map(|(_, c)| c).unwrap_or(t)
}

/// The juxtaposed `ops-` members of a vulkan capability-set, if it has that shape.
/// Returns `None` for a capability-set that does not juxtapose (every `cuda:` token),
/// which is why the cuda rows cannot reach the ordering/subset axes.
fn ops_members(t: &str) -> Option<(Vec<char>, Vec<&str>)> {
    let fields: Vec<&str> = cap_of(t).split('.').collect();
    if fields.len() != 5 {
        return None;
    }
    let ops = fields[1].strip_prefix("ops-")?;
    Some((ops.chars().collect(), fields))
}

/// Backs[enforced]: KISS-CLASSIFY-6.8-0002 — the published match vectors are not merely PRESENT,
/// they CATCH every forbidden matching logic the clause names.
///
/// ⚠️ A vector set that is only present is a paraphrase with extra steps. This test
/// implements each wrong matcher the clause forbids and asserts the set disagrees with it
/// on at least one row, so "the vectors cover -0002" is demonstrated in bytes rather than
/// asserted in prose. The byte-exact reference matcher must agree with EVERY row; each
/// wrong matcher must be caught by at least one.
///
/// MEASURED REDUNDANCY (seeded mutation, this branch) — recorded because it means
/// "the set catches matcher X" is NOT evidence that row X is load-bearing:
///   * `capability-subset` is caught by `member_ordering` as well as `member_subset`,
///     and NECESSARILY so: a permutation is an improper subset of itself, so any
///     ordering row also fools a subset matcher.
///   * `feature-implication` is caught by `prefix_left_shorter` as well as its own row
///     (`sm890` parses as 890, and 890 >= 89 satisfies an implication matcher).
///   * `prefix` needs BOTH prefix rows neutralized before it goes uncaught — one row
///     alone survives, which is why the two directions are separate rows.
/// Each row is nonetheless load-bearing through the AXIS assertion above: deleting one
/// reds with "no row exercises the `<axis>` axis", verified by dropping each in turn.
#[test]
fn test_target_match_vectors_catch_every_forbidden_matcher() {
    let doc = kiss_conformance::json::parse(&emit_reference_vectors_json())
        .expect("the emitted artifact must be valid JSON");
    let rows = match_rows(&doc);
    assert!(rows.len() >= 6, "the match set must carry the clause's axes plus controls");

    // (1) the published tokens are the SAME carrier differing ONLY in field 3, cross-checked
    // by this test's OWN split rather than by re-running the emitter's derivation — so a
    // to_token that mangled the target, or a row whose token pair differs somewhere else,
    // fails here instead of passing against itself.
    for r in &rows {
        let lf: Vec<&str> = r.left_token.split('|').collect();
        let rf: Vec<&str> = r.right_token.split('|').collect();
        assert_eq!(lf.len(), rf.len(), "row `{}`: token pair has different field counts", r.name);
        assert_eq!(lf[3], r.left, "row `{}`: left_token field 3 is not `left` verbatim", r.name);
        assert_eq!(rf[3], r.right, "row `{}`: right_token field 3 is not `right` verbatim", r.name);
        for (i, (a, b)) in lf.iter().zip(rf.iter()).enumerate() {
            if i != 3 {
                assert_eq!(a, b, "row `{}`: token pair differs in field {i}, not only in the target", r.name);
            }
        }
        // the token-level verdict must equal the target-level one: this IS the reduction
        // §6.8-0002 rests on (byte-exact token matching reduces to byte-exact target matching).
        assert_eq!(
            r.left_token == r.right_token,
            r.left == r.right,
            "row `{}`: token equality disagrees with target equality",
            r.name
        );
    }

    // (2) every forbidden logic the clause NAMES has a row, plus the case axis §6.8-0005
    // ties to it. Absence here means the clause moved and the set did not follow.
    let axes: HashSet<&str> = rows.iter().map(|r| r.axis.as_str()).collect();
    for want in ["prefix", "subset", "ordering", "feature-implication", "case", "control"] {
        assert!(axes.contains(want), "KISS-CLASSIFY-6.8-0002: no row exercises the `{want}` axis");
    }

    // (3) the matchers. `byte_exact` is the conformant one; the rest are the defects.
    let byte_exact = |a: &str, b: &str| a == b;
    let always_match = |_: &str, _: &str| true;
    let always_no_match = |_: &str, _: &str| false;
    let prefix = |a: &str, b: &str| a.starts_with(b) || b.starts_with(a);
    let case_fold = |a: &str, b: &str| a.eq_ignore_ascii_case(b);
    // a "later architecture satisfies an earlier one" matcher, the shape cuda.md forbids.
    let implication = |a: &str, b: &str| {
        let num = |t: &str| cap_of(t).strip_prefix("sm").and_then(|n| n.parse::<u32>().ok());
        match (num(a), num(b)) {
            (Some(x), Some(y)) => y >= x,
            _ => a == b,
        }
    };
    // a matcher that DECODES the juxtaposed set and compares it as an unordered set.
    let as_set = |a: &str, b: &str| match (ops_members(a), ops_members(b)) {
        (Some((mut x, fa)), Some((mut y, fb))) => {
            x.sort_unstable();
            y.sort_unstable();
            x == y && fa[0] == fb[0] && fa[2..] == fb[2..]
        }
        _ => a == b,
    };
    // a capability-SATISFACTION matcher: right's members are a subset of left's.
    let subset = |a: &str, b: &str| match (ops_members(a), ops_members(b)) {
        (Some((x, fa)), Some((y, fb))) => {
            y.iter().all(|m| x.contains(m)) && fa[0] == fb[0] && fa[2..] == fb[2..]
        }
        _ => a == b,
    };

    // the conformant matcher agrees with EVERY row — if it did not, a row is wrong.
    for r in &rows {
        assert_eq!(
            byte_exact(&r.left, &r.right),
            r.expect_match,
            "row `{}`: byte-exact matching disagrees with the row's own pinned verdict",
            r.name
        );
    }

    // ...and every forbidden matcher is CAUGHT by at least one row. This is the assertion
    // that makes the set an instrument rather than a decoration.
    let wrong: [(&str, &dyn Fn(&str, &str) -> bool); 7] = [
        ("always-match", &always_match),
        ("always-no-match", &always_no_match),
        ("prefix", &prefix),
        ("case-folding", &case_fold),
        ("feature-implication", &implication),
        ("set-equality (ordering-blind)", &as_set),
        ("capability-subset", &subset),
    ];
    for (label, m) in wrong {
        let caught: Vec<&str> = rows
            .iter()
            .filter(|r| m(&r.left, &r.right) != r.expect_match)
            .map(|r| r.name.as_str())
            .collect();
        assert!(
            !caught.is_empty(),
            "KISS-CLASSIFY-6.8-0002: the `{label}` matcher passes EVERY published row -- \
             the set does not discriminate it, so a consumer running these vectors would \
             report green with that defect in place"
        );
    }

    // (4) ⚠️ the per-NAMESPACE control obligation, demonstrated rather than described.
    // `target_axis_note` invites a consumer to exclude whole namespaces. Excluding one must
    // NOT strip the set's only equal-pair row, because an always-no-match matcher passes
    // every discriminating row and is caught ONLY by a control.
    let namespaces: HashSet<&str> =
        rows.iter().map(|r| r.left.split(':').next().unwrap_or("")).collect();
    assert!(namespaces.len() >= 2, "the set must span more than one namespace to test exclusion");
    for excluded in &namespaces {
        let kept: Vec<&MatchRow> = rows
            .iter()
            .filter(|r| r.left.split(':').next().unwrap_or("") != *excluded)
            .collect();
        assert!(
            kept.iter().any(|r| always_no_match(&r.left, &r.right) != r.expect_match),
            "KISS-CLASSIFY-6.8-0002: with the `{excluded}` namespace excluded, an \
             always-no-match matcher passes every remaining row -- the surviving subset \
             has no control. Each namespace needs its own equal-pair row."
        );
    }
}
