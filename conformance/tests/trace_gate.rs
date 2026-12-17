// SPDX-License-Identifier: MIT OR Apache-2.0
//! KISS-Conform teeth for the §6.1 traceability matrix and the §6.2 build-fail
//! gate — the clauses describing the suite's OWN build gate.
//!
//! The gate is implemented by `tools/kiss_trace.py`, which accepts `--spec-dir`
//! and `--conformance-dir`. Each test below builds a synthetic spec + harness
//! fixture exhibiting exactly one defect and asserts the gate REJECTS it, plus a
//! clean control asserting it ACCEPTS a well-formed suite. The control is what
//! stops the negative assertions passing vacuously: a gate that rejects
//! everything is not a gate.
//!
//! CITATION DISCIPLINE: each test cites ONLY its own clause id; cross-references
//! use the `§<sec>-<nnnn>` short form, which does not match the citation grammar.
//!
//! Python is NOT an optional toolchain here — `kiss_trace.py` IS the §6.2 gate,
//! so a missing interpreter FAILS these tests rather than silently skipping
//! them. A skip would report `ok` while verifying nothing.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The ten spec stems the gate requires; a missing file is itself a violation.
const STEMS: &[&str] = &[
    "umbrella", "announce", "classify", "ops", "grammar", "contract", "synth",
    "consume", "emit", "conform",
];

/// Fixture clause IDs, assembled at run time.
///
/// Written as source literals these match the clause-ID grammar, get scanned out
/// of this file by the very gate under test, and are reported as dangling
/// citations against the real suite. Building them from parts keeps the fixture
/// invisible to the scanner while remaining exact in the generated spec.
fn fid(ordinal: &str) -> String {
    format!("{}-{}-{}-{}", "KISS", "OPS", "6.99", ordinal)
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

/// Build a fixture suite: `spec/` with `ops_body` written into `ops.md` (all
/// other stems empty), and `conformance/` containing `harness` as Rust source.
fn fixture(tag: &str, ops_body: &str, harness: &str) -> PathBuf {
    // Unique per process: two concurrent `cargo test` runs would otherwise share
    // one fixture root and clobber each other mid-run.
    let root = std::env::temp_dir()
        .join(format!("kiss_tracegate_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let spec = root.join("spec");
    let conf = root.join("conformance");
    std::fs::create_dir_all(&spec).expect("mkdir spec");
    std::fs::create_dir_all(&conf).expect("mkdir conformance");
    for s in STEMS {
        let content = if *s == "ops" { ops_body } else { "" };
        std::fs::write(spec.join(format!("{s}.md")), content).expect("write spec stem");
    }
    std::fs::write(conf.join("fixture_tests.rs"), harness).expect("write harness");
    write_coverage_set(&root, &default_coverage_rows(&[]));
    root
}

const NOT_STATED: &str = "none stated (editor: KISS lane, pending ratification)";

/// The declared-coverage-set rows covering every sub-standard except `omit`, each at the
/// sidecars' own "none stated" version string (what the fixtures' sidecars carry).
fn default_coverage_rows(omit: &[&str]) -> String {
    STEMS
        .iter()
        .filter(|s| **s != "umbrella" && !omit.contains(*s))
        .map(|s| format!("KISS-{}\t{NOT_STATED}\n", s.to_uppercase()))
        .collect()
}

fn write_coverage_set(root: &Path, rows: &str) {
    std::fs::write(root.join("conformance").join("COVERAGE_SET.tsv"), rows).expect("write coverage set");
}

/// Run the gate over a fixture; returns (exited_zero, combined output).
fn run_gate(root: &Path) -> (bool, String) {
    let tool = repo_root().join("tools").join("kiss_trace.py");
    let out = Command::new("python")
        .arg(&tool)
        .arg("--spec-dir")
        .arg(root.join("spec"))
        .arg("--conformance-dir")
        .arg(root.join("conformance"))
        .output()
        .unwrap_or_else(|e| {
            panic!(
                "could not run the build gate ({}): {e}. Python is a REQUIRED \
                 dependency of this suite — kiss_trace.py IS the gate — so this \
                 is a failure, not a skip.",
                tool.display()
            )
        });
    let mut s = String::from_utf8_lossy(&out.stdout).to_string();
    s.push_str(&String::from_utf8_lossy(&out.stderr));
    (out.status.success(), s)
}

/// A well-formed one-clause spec: body definition + §9 matrix row.
fn clean_spec() -> String {
    let mut s = String::new();
    s.push_str("## 6.0 Fixture\n\n");
    s.push_str(&format!("- **{}** — A fixture clause. An implementation MUST do ", fid("0042")));
    s.push_str("the fixture thing. *Test:* `test_ops_fixture_probe`.\n\n");
    s.push_str("## 9. Traceability\n\n");
    s.push_str("| Clause | Test |\n|---|---|\n");
    s.push_str(&format!("| {} | `test_ops_fixture_probe` |\n", fid("0042")));
    s
}

fn clean_harness() -> &'static str {
    "#[test]\nfn test_ops_fixture_probe() { assert!(true); }\n"
}

// ---- the discrimination control ---------------------------------------------

/// Assert the gate ACCEPTS a well-formed suite. A helper, deliberately not a
/// `#[test]`.
///
/// It is not evidence for any clause — it is what makes the negative assertions
/// mean anything, since a gate that rejects unconditionally satisfies every one
/// of them. Standing alone as a test it would cite no clause and count as an
/// orphan; citing one would credit coverage to a test whose entire content is
/// "a valid suite passes", which is the tautology refused for §6.1-0001.
///
/// Each clause-bound test calls this FIRST, so every negative assertion is paired
/// with its positive control in the same test — stronger than a standalone
/// control, because the pairing cannot drift apart.
fn assert_gate_accepts_a_wellformed_suite(tag: &str) {
    let root = fixture(tag, &clean_spec(), clean_harness());
    let (ok, out) = run_gate(&root);
    assert!(
        ok,
        "control: the gate MUST accept a well-formed suite, otherwise the negative \
         assertion in this test proves nothing — a gate that rejects everything \
         satisfies it trivially. The gate rejected:\n{out}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// ---- KISS-CONFORM-6.2-0002 — dangling cite ---------------------------------

/// KISS-CONFORM-6.2-0002 — the build MUST fail on a test citing a clause ID that
/// exists in no current clause source. Catches a gate that validates only the
/// clause-to-test direction: the cite below names a clause defined nowhere, and
/// a one-directional gate reports the suite clean.
#[test]
fn test_conform_build_fails_dangling_cite() {
    assert_gate_accepts_a_wellformed_suite("ctl_dangling");
    // A bare-comment reference to a clause defined nowhere: the dangling gate is
    // REFERENCE hygiene (§3.3 burns retired ids), so it flags a stale reference even in a
    // comment that backs nothing — #187 narrowed COVERAGE credit to real backings but the
    // dangling scan still reads every citation (`cited_raw`), or a burned id in a comment
    // would be caught by nothing. This fixture is the teeth on that: a mention, not a backing.
    let harness = format!(
        "// this fixture test cites {}, which is defined nowhere\n#[test]\nfn \
         test_ops_fixture_probe() {{ assert!(true); }}\n",
        fid("9999")
    );
    let root = fixture("dangling", &clean_spec(), &harness);
    let (ok, out) = run_gate(&root);
    assert!(
        !ok,
        "KISS-CONFORM-6.2-0002: a test citing a clause ID that exists in no spec \
         MUST fail the build; the gate accepted it:\n{out}"
    );
    assert!(
        out.contains("DANGLING"),
        "KISS-CONFORM-6.2-0002: the failure MUST identify the dangling citation so \
         it can be triaged; output was:\n{out}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// ---- KISS-CONFORM-6.2-0003 — a retired id is burned ------------------------

/// Write `spec/sidecar/ops.json` in Appendix E form (sorted keys, no whitespace, LF) recording the
/// one live fixture clause and, when `retired` is given, a RETIRED id that no prose defines.
fn write_ops_sidecar(root: &Path, retired: Option<&str>) {
    let clause = |id: &str, status: &str| {
        format!(
            "{{\"clause_id\":\"{id}\",\"keyword\":\"MUST\",\"normative\":true,\"section\":\"6.99\",\"status\":\"{status}\"}}"
        )
    };
    let mut ids = vec![(fid("0042"), "live")];
    if let Some(r) = retired {
        ids.push((r.to_string(), "retired"));
    }
    ids.sort();
    let list: Vec<String> = ids.iter().map(|(i, st)| clause(i, st)).collect();
    let body = format!(
        "{{\"clauses\":[{}],\"generator\":\"canonical-schema\",\"sub_standard_token\":\"KISS-OPS\",\"wire_abi_schema_version\":\"none stated (editor: KISS lane, pending ratification)\"}}\n",
        list.join(",")
    );
    let entry = |id: &str, status: &str| {
        let rest = id.strip_prefix("KISS-OPS-").expect("an ops id");
        if status == "live" {
            format!("{{\"id\":\"{rest}\",\"keyword\":\"MUST\"}}")
        } else {
            format!("{{\"id\":\"{rest}\",\"keyword\":\"MUST\",\"status\":\"{status}\"}}")
        }
    };
    let schema_list: Vec<String> = ids.iter().map(|(i, st)| entry(i, st)).collect();
    write_sidecars(root, &body, &ops_schema_text(&schema_list.join(",")), &[]);
}

/// The ops canonical schema file text (option A): the hand-decided clause metadata the POD-tier
/// sidecar is regenerated from.
fn ops_schema_text(entries: &str) -> String {
    format!(
        "{{\"clauses\":[{entries}],\"sub_standard_token\":\"KISS-OPS\",\"wire_abi_schema_version\":\"none stated (editor: KISS lane, pending ratification)\"}}\n"
    )
}

/// Write `spec/sidecar/`: the given ops sidecar text, and an EMPTY Appendix E sidecar for every
/// other sub-standard except those in `omit` (a suite that keeps sidecars keeps one per stem).
fn write_sidecars(root: &Path, ops_body: &str, ops_schema: &str, omit: &[&str]) {
    let dir = root.join("spec").join("sidecar");
    std::fs::create_dir_all(&dir).expect("mkdir sidecar");
    std::fs::write(dir.join("ops.json"), ops_body).expect("write ops sidecar");
    let sdir = root.join("spec").join("schema");
    std::fs::create_dir_all(&sdir).expect("mkdir schema");
    std::fs::write(sdir.join("ops.schema.json"), ops_schema).expect("write ops schema");
    // classify is the other POD tier: an empty schema and its (empty) generated sidecar.
    std::fs::write(
        sdir.join("classify.schema.json"),
        "{\"clauses\":[],\"sub_standard_token\":\"KISS-CLASSIFY\",\"wire_abi_schema_version\":\"none stated (editor: KISS lane, pending ratification)\"}\n",
    )
    .expect("write classify schema");
    for stem in STEMS.iter().filter(|s| **s != "umbrella" && **s != "ops" && !omit.contains(*s)) {
        let generator = if *stem == "classify" { "canonical-schema" } else { "hand-maintained" };
        let body = format!(
            "{{\"clauses\":[],\"generator\":\"{generator}\",\"sub_standard_token\":\"KISS-{}\",\"wire_abi_schema_version\":\"none stated (editor: KISS lane, pending ratification)\"}}\n",
            stem.to_uppercase()
        );
        std::fs::write(dir.join(format!("{stem}.json")), body).expect("write sidecar");
    }
}

/// KISS-CONFORM-6.2-0003 — the build MUST fail on a test citing a retired / burned clause id.
/// The fixture retires an id in its sidecar alone (no prose defines it); the control suite, with
/// the same sidecar and no such cite, is accepted, so the rejection below is the cite and not the
/// sidecar. A second case defines the retired id in the prose again, which is a re-mapping.
#[test]
fn test_conform_build_fails_retired_cite() {
    let burned = fid("0777");
    // control: a sidecar carrying a retired id, and no test citing it, passes.
    let root = fixture("retired_ctl", &clean_spec(), clean_harness());
    write_ops_sidecar(&root, Some(&burned));
    let (ok, out) = run_gate(&root);
    assert!(ok, "control: a retired id that nothing cites MUST NOT fail the build:\n{out}");
    let _ = std::fs::remove_dir_all(&root);

    // seeded: a test cites the retired id.
    let harness = format!(
        "// this fixture test cites {burned}, a retired clause\n#[test]\nfn \
         test_ops_fixture_probe() {{ assert!(true); }}\n"
    );
    let root = fixture("retired_cite", &clean_spec(), &harness);
    write_ops_sidecar(&root, Some(&burned));
    let (ok, out) = run_gate(&root);
    assert!(
        !ok,
        "KISS-CONFORM-6.2-0003: a test citing a retired clause id MUST fail the build:\n{out}"
    );
    assert!(
        out.contains("RETIRED") && out.contains(&burned),
        "KISS-CONFORM-6.2-0003: the failure MUST name the id as retired, not only as dangling:\n{out}"
    );
    let _ = std::fs::remove_dir_all(&root);

    // seeded: the prose defines the retired id again (a re-mapping).
    let respec = format!(
        "{}\n- **{burned}** — A re-mapped clause. An implementation MUST do the other thing.\n",
        clean_spec().replace("## 9. Traceability", "## 6.98 Again\n\n## 9. Traceability")
    );
    let root = fixture("retired_remap", &respec, clean_harness());
    write_ops_sidecar(&root, Some(&burned));
    let (ok, out) = run_gate(&root);
    assert!(
        !ok && out.contains("defined again"),
        "KISS-CONFORM-6.2-0003: re-defining a burned id in the prose MUST fail the build:\n{out}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// ---- KISS-CONFORM-6.2-0001 — an untested MUST fails the BUILD --------------

/// KISS-CONFORM-6.2-0001 — the build MUST fail hard and non-zero on a normative
/// clause that no test cites, independent of whether any mapped test passes.
/// Catches a gate that treats an untested MUST as advisory: the clause here is
/// well-formed and its named test simply does not exist in the harness.
#[test]
fn test_conform_build_fails_untested_must() {
    assert_gate_accepts_a_wellformed_suite("ctl_untested");
    // The harness contains a test, but NOT the one the clause names.
    let harness = "#[test]\nfn test_ops_something_else() { assert!(true); }\n";
    let root = fixture("untested", &clean_spec(), harness);
    let (ok, out) = run_gate(&root);
    assert!(
        !ok,
        "KISS-CONFORM-6.2-0001: a normative clause whose named test does not exist \
         MUST fail the build hard and non-zero; the gate accepted it:\n{out}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// ---- #247 subsumption proof: forward-existence subsumes the `test_`-prefix check ----

/// The `test_`-prefix convention (`kiss_trace.py`, doc-consistency check 5) was removed
/// in #247 because its ONLY real service — *"the matrix names something that is actually a
/// test"* — is delivered STRICTLY BETTER by the forward-existence check above: existence
/// also catches a bogus name that happens to start with `test_`, which a prefix match never
/// could. This proves the subsumption on the case the architect named as load-bearing (#247):
/// a §9 entry naming a REAL symbol that is not a `#[test]`. The name IS `test_`-prefixed, so
/// the prefix check is NEUTRAL — any failure here is the existence check alone. If this ever
/// passes, the existence check does NOT subsume the prefix check and it must not be removed.
/// Convention 9: the seed asserts it applied.
// harness-internal: proves the trace gate tool's forward-existence check subsumes its removed test_-prefix check (#247, tool design)
#[test]
fn test_conform_existence_subsumes_the_prefix_check() {
    assert_gate_accepts_a_wellformed_suite("ctl_subsume");
    // `clean_spec()` names `test_ops_fixture_probe` (test_-prefixed). The harness defines that
    // EXACT symbol but NOT as a `#[test]` — a real fn, not a test. `discover_tests` finds only
    // `#[test] fn`s, so existence must still redden.
    let harness = "fn test_ops_fixture_probe() { assert!(true); } // a plain fn, no test attribute\n";
    assert!(
        harness.contains("fn test_ops_fixture_probe") && !harness.contains("#[test]"),
        "SEED NOT APPLIED (convention 9): the fixture must define the named symbol as a \
         non-#[test] fn, or this proves nothing"
    );
    eprintln!("SEED APPLIED: §9 names `test_ops_fixture_probe`; harness defines it as a non-#[test] fn");
    let root = fixture("subsume", &clean_spec(), harness);
    let (ok, out) = run_gate(&root);
    assert!(
        !ok,
        "#247 SUBSUMPTION INCOMPLETE: a §9 matrix entry naming a real symbol that is not a \
         `#[test]` (name test_-prefixed, so the prefix check is neutral) MUST fail via \
         forward-existence. If it does not, `discover_tests`' `#[test]`-only scan is not \
         catching a non-test symbol, the prefix check WAS doing something, and it must NOT be \
         removed. Output:\n{out}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// ---- KISS-CONFORM-6.1-0002 — direction-1 totality (clause -> test) ---------

/// KISS-CONFORM-6.1-0002 — the matrix MUST be total in direction 1: every
/// normative clause resolves to at least one mapped named test. This is the
/// STRUCTURAL mapping-existence property, distinct from §6.2-0001's build-fail
/// consequence asserted above by exit status. Catches a matrix that silently
/// drops a clause: the second clause is defined in the body with no matrix row,
/// so a gate harvesting only the matrix never sees it.
#[test]
fn test_conform_every_clause_has_test() {
    assert_gate_accepts_a_wellformed_suite("ctl_totality");
    let mut spec = String::new();
    spec.push_str("## 6.0 Fixture\n\n");
    spec.push_str(&format!("- **{}** — A fixture clause. An implementation MUST do ", fid("0042")));
    spec.push_str("the fixture thing. *Test:* `test_ops_fixture_probe`.\n");
    spec.push_str(&format!("- **{}** — A second clause the matrix OMITS. An ", fid("0043")));
    spec.push_str("implementation MUST also do this. *Test:* `test_ops_second_probe`.\n\n");
    spec.push_str("## 9. Traceability\n\n");
    spec.push_str("| Clause | Test |\n|---|---|\n");
    spec.push_str(&format!("| {} | `test_ops_fixture_probe` |\n", fid("0042")));
    let harness = concat!(
        "#[test]\nfn test_ops_fixture_probe() { assert!(true); }\n",
        "#[test]\nfn test_ops_second_probe() { assert!(true); }\n"
    );
    let root = fixture("totality", &spec, harness);
    let (ok, out) = run_gate(&root);
    assert!(
        !ok,
        "KISS-CONFORM-6.1-0002: a normative clause defined in the body but absent \
         from the traceability matrix breaks direction-1 totality and MUST be \
         reported; the gate accepted it:\n{out}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// ---- KISS-CONFORM-6.1-0007 — the sidecar is the sole clause source ---------

/// The ops sidecar text for the clean fixture, with `edit` applied to its one clause object.
fn ops_sidecar_text(clause_json: &str) -> String {
    format!(
        "{{\"clauses\":[{clause_json}],\"generator\":\"canonical-schema\",\"sub_standard_token\":\"KISS-OPS\",\"wire_abi_schema_version\":\"none stated (editor: KISS lane, pending ratification)\"}}\n"
    )
}

fn good_ops_schema() -> String {
    ops_schema_text("{\"id\":\"6.99-0042\",\"keyword\":\"MUST\"}")
}

fn good_clause() -> String {
    format!(
        "{{\"clause_id\":\"{}\",\"keyword\":\"MUST\",\"normative\":true,\"section\":\"6.99\",\"status\":\"live\"}}",
        fid("0042")
    )
}

/// Run the gate over the clean suite with the given sidecars; returns (ok, output).
fn gate_with_sidecars(tag: &str, spec: &str, ops_sidecar: &str, omit: &[&str]) -> (bool, String) {
    let root = fixture(tag, spec, clean_harness());
    write_sidecars(&root, ops_sidecar, &good_ops_schema(), omit);
    let r = run_gate(&root);
    let _ = std::fs::remove_dir_all(&root);
    r
}

/// KISS-CONFORM-6.1-0007 — the sidecar MUST be the sole authoritative clause source; the
/// matrix's clause set MUST be exactly the union of the covered sidecars' clause sets; a sidecar
/// not conforming to Appendix E MUST be rejected; prose MUST NOT be an independent clause source.
///
/// Run through the real gate over fixtures, one defect each, with the matching control (the same
/// suite with a conforming sidecar is accepted) so no rejection is the fixture's own shape.
#[test]
fn test_conform_sidecar_sole_authority() {
    let (ok, out) = gate_with_sidecars("sc_ctl", &clean_spec(), &ops_sidecar_text(&good_clause()), &[]);
    assert!(ok, "control: a suite whose sidecars match its matrix MUST be accepted:\n{out}");

    // A sidecar clause the matrix lacks: the matrix is not the union of the sidecars.
    let extra = format!(
        "{},{{\"clause_id\":\"{}\",\"keyword\":\"MUST\",\"normative\":true,\"section\":\"6.99\",\"status\":\"live\"}}",
        good_clause(),
        fid("0044")
    );
    let (ok, out) = gate_with_sidecars("sc_extra", &clean_spec(), &ops_sidecar_text(&extra), &[]);
    assert!(
        !ok && out.contains(&fid("0044")) && out.contains("sidecar clause not in the matrix"),
        "KISS-CONFORM-6.1-0007: the matrix MUST be exactly the union of the sidecars; a sidecar \
         clause missing from it was accepted:\n{out}"
    );

    // Prose is not an independent clause source: a prose clause the sidecar lacks is rejected.
    let (ok, out) = gate_with_sidecars("sc_prose", &clean_spec(), &ops_sidecar_text(""), &[]);
    assert!(
        !ok && out.contains(&fid("0042")),
        "KISS-CONFORM-6.1-0007: prose MUST NOT stand in as a clause source; a prose clause \
         absent from its sidecar was accepted:\n{out}"
    );

    // Appendix E: a missing REQUIRED field, an unknown field, an enumerant violation, and a
    // normative flag contradicting its keyword are each rejected.
    let id = fid("0042");
    let variants: [(&str, String, &str); 4] = [
        ("sc_req", format!("{{\"clause_id\":\"{id}\",\"keyword\":\"MUST\",\"normative\":true,\"status\":\"live\"}}"), "missing REQUIRED field"),
        ("sc_unk", format!("{{\"clause_id\":\"{id}\",\"extra\":1,\"keyword\":\"MUST\",\"normative\":true,\"section\":\"6.99\",\"status\":\"live\"}}"), "unknown field"),
        ("sc_enum", format!("{{\"clause_id\":\"{id}\",\"keyword\":\"MUST\",\"normative\":true,\"section\":\"6.99\",\"status\":\"pending\"}}"), "not an enumerant"),
        ("sc_norm", format!("{{\"clause_id\":\"{id}\",\"keyword\":\"MAY\",\"normative\":true,\"section\":\"6.99\",\"status\":\"live\"}}"), "contradicts keyword"),
    ];
    for (tag, clause, expect) in variants {
        let (ok, out) = gate_with_sidecars(tag, &clean_spec(), &ops_sidecar_text(&clause), &[]);
        assert!(
            !ok && out.contains(expect),
            "KISS-CONFORM-6.1-0007: a sidecar not conforming to Appendix E MUST be rejected \
             (expected `{expect}`):\n{out}"
        );
    }

    // A suite that keeps sidecars keeps one per sub-standard.
    let (ok, out) = gate_with_sidecars("sc_missing", &clean_spec(), &ops_sidecar_text(&good_clause()), &["emit"]);
    assert!(
        !ok && out.contains("no sidecar for emit"),
        "KISS-CONFORM-6.1-0007: a sub-standard with no sidecar MUST be rejected, or prose stands \
         in as its clause source:\n{out}"
    );
}

// ---- KISS-CONFORM-6.1-0006 — a POD-tier sidecar is generated from its canonical schema ----

/// KISS-CONFORM-6.1-0006 — for the plain-old-data tiers (Classify, Ops) the sidecar MUST be
/// generated from the canonical schema, and KISS-Conform MUST reject a POD-tier sidecar that does
/// not match its canonical-schema regeneration as drift.
///
/// Through the real gate: the control (sidecar equals its regeneration) is accepted, then one
/// corruption each is seeded on the sidecar, the schema, the generator field and the schema's
/// presence, and every one must be rejected. The live suite's two POD sidecars are checked last.
#[test]
fn test_conform_pod_sidecar_generated() {
    let (ok, out) = gate_with_sidecars("pod_ctl", &clean_spec(), &ops_sidecar_text(&good_clause()), &[]);
    assert!(ok, "control: a POD sidecar equal to its regeneration MUST be accepted:\n{out}");

    let regen = "canonical-schema regeneration";
    // The sidecar is edited by hand (its `section`, which the prose cannot contradict).
    let hand_edited = ops_sidecar_text(&good_clause().replace("\"6.99\"", "\"6.98\""));
    let (ok, out) = gate_with_sidecars("pod_sidecar", &clean_spec(), &hand_edited, &[]);
    assert!(
        !ok && out.contains(regen),
        "KISS-CONFORM-6.1-0006: a POD sidecar that differs from its regeneration MUST be rejected \
         as drift; a hand-edited one was accepted:\n{out}"
    );

    // The schema moves and the sidecar does not: the regeneration no longer matches.
    let root = fixture("pod_schema", &clean_spec(), clean_harness());
    let moved = ops_schema_text("{\"id\":\"6.99-0042\",\"keyword\":\"MUST\",\"section\":\"6.98\"}");
    write_sidecars(&root, &ops_sidecar_text(&good_clause()), &moved, &[]);
    let (ok, out) = run_gate(&root);
    let _ = std::fs::remove_dir_all(&root);
    assert!(
        !ok && out.contains(regen),
        "KISS-CONFORM-6.1-0006: a schema change the sidecar does not follow MUST be rejected:\n{out}"
    );

    // A POD sidecar that says it is hand-maintained is not generated.
    let hand_gen = ops_sidecar_text(&good_clause()).replace("canonical-schema", "hand-maintained");
    let (ok, out) = gate_with_sidecars("pod_gen", &clean_spec(), &hand_gen, &[]);
    assert!(
        !ok && out.contains(regen),
        "KISS-CONFORM-6.1-0006: a POD sidecar recorded as hand-maintained MUST be rejected:\n{out}"
    );

    // No schema at all.
    let root = fixture("pod_noschema", &clean_spec(), clean_harness());
    write_sidecars(&root, &ops_sidecar_text(&good_clause()), &good_ops_schema(), &[]);
    std::fs::remove_file(root.join("spec").join("schema").join("ops.schema.json")).expect("remove schema");
    let (ok, out) = run_gate(&root);
    let _ = std::fs::remove_dir_all(&root);
    assert!(
        !ok && out.contains("no canonical schema"),
        "KISS-CONFORM-6.1-0006: a POD tier with no canonical schema MUST be rejected:\n{out}"
    );

    // The live suite: the two POD sidecars regenerate byte-identically from spec/schema/.
    let tool = repo_root().join("tools").join("kiss_sidecar.py");
    let out = Command::new("python")
        .arg(&tool)
        .args(["--check", "classify", "ops"])
        .output()
        .expect("kiss_sidecar.py is a required dependency of this suite");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.status.success() && text.contains("classify") && text.contains("ops"),
        "KISS-CONFORM-6.1-0006: the live POD sidecars MUST match their canonical-schema regeneration:\n{text}"
    );
}

// ---- KISS-CONFORM-6.2-0004 — drift fails the build ---------------------------

/// KISS-CONFORM-6.2-0004 — the build MUST fail on drift, detected by a deterministic clause-ID
/// token match: every clause-ID token in a sub-standard's prose MUST appear in its sidecar, every
/// sidecar clause ID MUST appear in the prose, and a POD-tier sidecar MUST match its
/// canonical-schema regeneration.
///
/// Both directions of the token match and the POD regeneration, each seeded alone against the same
/// accepted control, through the real gate.
#[test]
fn test_conform_build_fails_drift() {
    let (ok, out) = gate_with_sidecars("dr_ctl", &clean_spec(), &ops_sidecar_text(&good_clause()), &[]);
    assert!(ok, "control: prose and sidecar in step MUST be accepted:\n{out}");

    // Prose -> sidecar: a token in the prose that the sidecar lacks.
    let (ok, out) = gate_with_sidecars("dr_prose", &clean_spec(), &ops_sidecar_text(""), &[]);
    assert!(
        !ok && out.contains(&fid("0042")) && out.contains("in the prose, not in the sidecar"),
        "KISS-CONFORM-6.2-0004: a clause id in the prose and not in the sidecar is drift and MUST \
         fail the build:\n{out}"
    );

    // Sidecar -> prose: an id in the sidecar (live) that no prose defines.
    let extra = format!(
        "{},{{\"clause_id\":\"{}\",\"keyword\":\"MUST\",\"normative\":true,\"section\":\"6.99\",\"status\":\"live\"}}",
        good_clause(),
        fid("0044")
    );
    let (ok, out) = gate_with_sidecars("dr_side", &clean_spec(), &ops_sidecar_text(&extra), &[]);
    assert!(
        !ok && out.contains(&fid("0044")) && out.contains("in the sidecar, not in the prose"),
        "KISS-CONFORM-6.2-0004: a sidecar clause id the prose lacks is drift and MUST fail the \
         build:\n{out}"
    );

    // POD tier: a sidecar that is not its schema's regeneration.
    let edited = ops_sidecar_text(&good_clause().replace("\"6.99\"", "\"6.98\""));
    let (ok, out) = gate_with_sidecars("dr_pod", &clean_spec(), &edited, &[]);
    assert!(
        !ok && out.contains("canonical-schema regeneration"),
        "KISS-CONFORM-6.2-0004: a POD sidecar differing from its regeneration is drift and MUST \
         fail the build:\n{out}"
    );
}

// ---- KISS-CONFORM-6.1-0008 — the declared coverage set scopes the gates ----

/// KISS-CONFORM-6.1-0008 — each suite MUST declare its coverage set, the gates MUST be scoped to
/// it, a sub-standard outside it MUST be out of scope for the build gate, and the canonical full
/// suite MUST declare every sub-standard.
///
/// The scoping case holds the defect fixed (an untested MUST in emit) and varies only the
/// declaration, so the verdict is the declaration's doing; the live suite is read for the last arm.
#[test]
fn test_conform_declared_coverage_set() {
    assert_gate_accepts_a_wellformed_suite("cs_ctl");

    // emit carries an untested MUST; the only thing that differs below is whether emit is declared.
    let emit_must = format!(
        "## 6.0 Fixture\n\n- **{}** — An emitter MUST do the emit thing. *Test:* `test_emit_missing`.\n\n\
         ## 9. Traceability\n\n| Clause | Test |\n|---|---|\n| {} | `test_emit_missing` |\n",
        ["KISS", "EMIT", "6.99", "0001"].join("-"),
        ["KISS", "EMIT", "6.99", "0001"].join("-"),
    );
    let with_emit = |tag: &str, omit: &[&str]| {
        let root = fixture(tag, &clean_spec(), clean_harness());
        std::fs::write(root.join("spec").join("emit.md"), &emit_must).expect("write emit spec");
        write_coverage_set(&root, &default_coverage_rows(omit));
        let r = run_gate(&root);
        let _ = std::fs::remove_dir_all(&root);
        r
    };
    let (ok, out) = with_emit("cs_in", &[]);
    assert!(
        !ok && out.contains("test_emit_missing"),
        "control: with emit DECLARED its untested MUST MUST fail the build; otherwise the scoping \
         assertion below proves nothing:\n{out}"
    );
    let (ok, out) = with_emit("cs_out", &["emit"]);
    assert!(
        ok,
        "KISS-CONFORM-6.1-0008: a sub-standard outside the declared coverage set MUST be out of \
         scope for the build gate, but its undeclared clauses failed the build:\n{out}"
    );

    // A missing, malformed, duplicated or unknown declaration is a violation, never an empty scope.
    let bad: [(&str, Option<String>, &str); 5] = [
        ("cs_none", None, "no declared coverage set"),
        ("cs_malformed", Some("KISS-OPS\n".to_string()), "want `<sub_standard_token>"),
        ("cs_dup", Some(format!("{0}KISS-OPS\t{NOT_STATED}\n", default_coverage_rows(&[]))), "declared twice"),
        ("cs_unknown", Some(format!("{0}KISS-NOPE\t1\n", default_coverage_rows(&[]))), "not a covered sub-standard"),
        ("cs_empty", Some("# nothing declared\n".to_string()), "declares no sub-standard"),
    ];
    for (tag, rows, expect) in bad {
        let root = fixture(tag, &clean_spec(), clean_harness());
        match rows {
            Some(r) => write_coverage_set(&root, &r),
            None => std::fs::remove_file(root.join("conformance").join("COVERAGE_SET.tsv")).expect("remove"),
        }
        let (ok, out) = run_gate(&root);
        let _ = std::fs::remove_dir_all(&root);
        assert!(
            !ok && out.contains(expect),
            "KISS-CONFORM-6.1-0008: a suite MUST declare its coverage set; this declaration was \
             accepted (expected `{expect}`):\n{out}"
        );
    }

    // The declared version is the sidecar's own: a different string is rejected.
    let root = fixture("cs_version", &clean_spec(), clean_harness());
    write_sidecars(&root, &ops_sidecar_text(&good_clause()), &good_ops_schema(), &[]);
    let rows = default_coverage_rows(&["ops"]) + "KISS-OPS\t7\n";
    write_coverage_set(&root, &rows);
    let (ok, out) = run_gate(&root);
    let _ = std::fs::remove_dir_all(&root);
    assert!(
        !ok && out.contains("declares version"),
        "KISS-CONFORM-6.1-0008: a declared wire/ABI version differing from the sidecar's MUST be \
         rejected:\n{out}"
    );

    // The canonical full suite (this repository's) declares every sub-standard that has a sidecar.
    let sidecars = repo_root().join("spec").join("sidecar");
    let mut stems: Vec<String> = std::fs::read_dir(&sidecars)
        .expect("the live sidecar directory MUST be readable")
        .map(|e| e.expect("dir entry").file_name().to_string_lossy().to_string())
        .filter_map(|n| n.strip_suffix(".json").map(|s| s.to_uppercase()))
        .collect();
    stems.sort();
    assert!(!stems.is_empty(), "the live suite has sidecars; an empty list would pass vacuously");
    let declared = std::fs::read_to_string(repo_root().join("conformance").join("COVERAGE_SET.tsv"))
        .expect("the canonical suite MUST declare a coverage set");
    for st in stems {
        assert!(
            declared.lines().any(|l| l.starts_with(&format!("KISS-{st}\t"))),
            "KISS-CONFORM-6.1-0008: the canonical full suite MUST declare every sub-standard; \
             KISS-{st} is missing from COVERAGE_SET.tsv"
        );
    }
}

// ---- KISS-CONFORM-6.1-0005 — coverage measured on normative clauses only ---

/// A fixture spec: the clean MUST clause plus one governance clause (`verb`), which carries
/// no `*Test:*` tag and no section-9 row, as a catalogued clause must not need.
fn spec_with_governance(verb: &str, extra: &str) -> String {
    let mut s = clean_spec();
    let gov = format!(
        "- **{}** — A producer {verb} do a governance thing{extra}.\n\n",
        fid("0043")
    );
    let at = s.find("## 9. Traceability").expect("fixture has a section 9");
    s.insert_str(at, &gov);
    s
}

/// KISS-CONFORM-6.1-0005 — coverage MUST be measured against normative clauses only; a
/// SHOULD / MAY governance clause MUST be catalogued separately and MUST NOT be
/// build-gating, with the single named exception of the consumer-verify SHOULD.
///
/// Run through the real gate over fixtures. The governance clause has no test and no
/// section-9 row: a gate that measures it fails the build, a gate that catalogues it does not.
/// Controls, in the same test: the SAME clause with MUST in place of SHOULD fails (so the
/// keyword is what decides, not the shape of the fixture), and the named exception stays gated.
#[test]
fn test_conform_coverage_normative_only() {
    assert_gate_accepts_a_wellformed_suite("ctl_normative");

    // Control: a MUST clause lacking a test and a row IS gated.
    let root = fixture("gov_must", &spec_with_governance("MUST", ""), clean_harness());
    let (ok, out) = run_gate(&root);
    assert!(
        !ok && out.contains(&fid("0043")),
        "control: the same clause with MUST MUST fail the build, naming it; otherwise the \
         SHOULD assertion below proves nothing. Output:\n{out}"
    );
    let _ = std::fs::remove_dir_all(&root);

    // The point: SHOULD and MAY are catalogued, not gated.
    for verb in ["SHOULD", "MAY"] {
        let root = fixture("gov", &spec_with_governance(verb, ""), clean_harness());
        let (ok, out) = run_gate(&root);
        assert!(
            ok,
            "KISS-CONFORM-6.1-0005: a {verb} governance clause MUST NOT be build-gating, \
             but the gate failed on it:\n{out}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    // A catalogued id is still a defined id: citing it is not a dangling citation.
    let cite = format!(
        "// Backs: {}\n#[test]\nfn test_ops_fixture_probe() {{ assert!(true); }}\n",
        fid("0043")
    );
    let root = fixture("gov_cited", &spec_with_governance("SHOULD", ""), &cite);
    let (ok, out) = run_gate(&root);
    assert!(
        ok && !out.contains("DANGLING"),
        "KISS-CONFORM-6.1-0005: citing a catalogued clause MUST NOT be reported as \
         dangling; output:\n{out}"
    );
    let _ = std::fs::remove_dir_all(&root);

    // Catalogued is not exempt from identity: a governance id defined twice is still a duplicate.
    let dup = {
        let mut sp = spec_with_governance("SHOULD", "");
        let at = sp.find("## 9. Traceability").expect("section 9");
        sp.insert_str(at, &format!("- **{}** — A producer SHOULD do it again.\n\n", fid("0043")));
        sp
    };
    let root = fixture("gov_dup", &dup, clean_harness());
    let (ok, out) = run_gate(&root);
    let _ = std::fs::remove_dir_all(&root);
    assert!(
        !ok && out.contains("duplicate") && out.contains(&fid("0043")),
        "KISS-CONFORM-6.1-0005: a catalogued clause is still an identity; a governance id \
         defined twice MUST be reported:\n{out}"
    );

    // The single named exception stays measured.
    let root = fixture(
        "gov_cv",
        &spec_with_governance("SHOULD", " (the consumer-verify check)"),
        clean_harness(),
    );
    let (ok, out) = run_gate(&root);
    assert!(
        !ok && out.contains(&fid("0043")),
        "KISS-CONFORM-6.1-0005: the consumer-verify SHOULD is the named exception and \
         MUST stay measured; the gate ignored it:\n{out}"
    );
    let _ = std::fs::remove_dir_all(&root);
}


// harness-internal: document lint of KISS-CONFORM-6.1-0005; observes spec text only, so its credit is withdrawn (decredited, #458)
/// KISS-CONFORM-6.1-0005 — coverage MUST be measured against normative clauses
/// only (MUST / MUST NOT / SHALL); SHOULD / MAY governance clauses MUST be
/// catalogued separately and MUST NOT be build-gating.
///
/// Asserted against the live suite rather than a fixture, because the property
/// is about WHICH clauses enter the measured set. Catches the plausible drift: a
/// SHOULD-bodied clause given a clause ID, which would silently become
/// build-gating and inflate the denominator with a non-normative row.
#[test]
fn doc_lint_conform_coverage_normative_only() {
    let defs = clause_definitions(&repo_root().join("spec"))
        .expect("the clause scan MUST complete; an unreadable spec file is an \n                error, not a silently smaller scan");
    assert!(
        !defs.is_empty(),
        "KISS-CONFORM-6.1-0005: the clause scan found nothing — an empty scan \
         would satisfy the assertion below vacuously"
    );
    let offenders: Vec<String> = defs
        .into_iter()
        .filter(|(_, body)| {
            let normative = body.contains("MUST") || body.contains("SHALL");
            let governance = body.contains("SHOULD") || body.contains("MAY");
            !normative && governance
        })
        .map(|(cid, _)| cid)
        .collect();
    assert!(
        offenders.is_empty(),
        "KISS-CONFORM-6.1-0005: coverage is measured against normative clauses \
         only, but these clause IDs carry a SHOULD/MAY operative verb with no \
         MUST/SHALL, so they would be build-gated as if normative: {offenders:?}"
    );
}

/// Scan clause definitions: `- **<ID>** — <body>`, up to the next definition or
/// heading. Stdlib only, per the harness's no-dependency rule.
///
/// An unreadable stem is an ERROR, never a skip. A `continue` here would produce a
/// truncated scan indistinguishable from a complete one, and the caller asserts on
/// what the scan FOUND — so a spec file that could not be read would silently
/// remove its clauses from examination and the assertion would pass over them.
/// That is exactly the degradation §6.5-0016 forbids, and it is the fourth
/// instance of this idiom in this repository; see #142.
fn clause_definitions(spec_dir: &Path) -> std::io::Result<Vec<(String, String)>> {
    let mut out = Vec::new();
    for s in STEMS {
        let p = spec_dir.join(format!("{s}.md"));
        let text = std::fs::read_to_string(&p).map_err(|e| {
            std::io::Error::new(e.kind(), format!("read_to_string({}): {e}", p.display()))
        })?;
        let lines: Vec<&str> = text.lines().collect();
        let mut i = 0;
        while i < lines.len() {
            let line = lines[i].trim_start();
            let Some(rest) = line.strip_prefix("- **KISS-") else {
                i += 1;
                continue;
            };
            let Some(end) = rest.find("**") else {
                i += 1;
                continue;
            };
            let cid = format!("KISS-{}", &rest[..end]);
            if !is_clause_id(&cid) {
                // A document name (`- **KISS-Grammar** — ...`), not a clause id.
                i += 1;
                continue;
            }
            let mut body = String::new();
            let mut j = i;
            while j < lines.len() {
                let l = lines[j].trim_start();
                if j > i && (l.starts_with("- **KISS-") || l.starts_with('#')) {
                    break;
                }
                body.push_str(lines[j]);
                body.push('\n');
                j += 1;
            }
            out.push((cid, body));
            i = j;
        }
    }
    Ok(out)
}

/// Does `cid` match the clause-ID grammar `KISS-<SUB>-<sec>-<nnnn>[a]`?
///
/// Prose contains bold list items naming DOCUMENTS (`- **KISS-Grammar** — ...`).
/// Scanning those as clauses is how the first version of this test reported four
/// phantom offenders; the shape check is what makes the scan mean what it says.
fn is_clause_id(cid: &str) -> bool {
    let parts: Vec<&str> = cid.split('-').collect();
    if parts.len() != 4 || parts[0] != "KISS" {
        return false;
    }
    let sub_ok = !parts[1].is_empty()
        && parts[1].bytes().all(|b| b.is_ascii_uppercase());
    let sec_ok = !parts[2].is_empty()
        && parts[2].bytes().all(|b| b.is_ascii_digit() || b == b'.');
    let ord = parts[3].trim_end_matches(|c: char| c.is_ascii_lowercase());
    let ord_ok = ord.len() == 4 && ord.bytes().all(|b| b.is_ascii_digit());
    sub_ok && sec_ok && ord_ok
}
