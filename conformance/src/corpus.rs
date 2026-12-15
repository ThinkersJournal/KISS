// SPDX-License-Identifier: MIT OR Apache-2.0
//! Loader for the KISS-Conform oracle-vector corpus (§6.3-0003, §6.4, §6.5).
//! Parses a Wycheproof-shaped JSON bundle (see docs/superpowers/specs/
//! 2026-07-19-kiss-oracle-vector-corpus-design.md §4) into typed cells, decoding
//! every hex bit-pattern via the existing `parse_hex`. Class is one of the three
//! DeterminismClass members — `split` is NOT a class (§6.8-0005) and is rejected;
//! `provenance` MUST be `oracle` or a promoted/negative tag, never the circular
//! `reference-observed` (§6.5-0003).

use crate::json::{parse, Json};
use crate::{parse_hex, DeterminismClass};

#[derive(Debug, Clone)]
pub struct Corpus {
    pub schema: String,
    pub schema_version: u64,
    pub ulp_metric: String,
    pub vectors: Vec<Cell>,
}

#[derive(Debug, Clone)]
pub struct Cell {
    pub tc_id: u64,
    pub op: String,
    pub dtype: String,
    pub rounding: String,
    pub inputs: Vec<Vec<u8>>,
    pub expected: Vec<u8>,
    pub class: DeterminismClass,
    pub ulp_bound: u64,
    pub provenance: String,
    pub tags: Vec<String>,
    pub has_certificate: bool,
    pub certificate_precision_bits: Option<u64>,
    /// Per-row NaN-OUTPUT provenance (§6.8-0010(a) MOVED / §6.16-0010 COMPUTED),
    /// distinct from `provenance` (value admissibility). `Some` iff `expected`
    /// decodes to a NaN — enforced by the load-time biconditional in `load_cell`,
    /// so a NaN output with unknown provenance cannot exist in a loaded corpus.
    pub nan_provenance: Option<crate::nan_provenance::NanProvenance>,
}

pub(crate) fn class_from_str(s: &str) -> Result<DeterminismClass, String> {
    match s {
        "exact-byte" => Ok(DeterminismClass::ExactByte),
        "ULP" => Ok(DeterminismClass::UlpTolerance),
        "order-invariant" => Ok(DeterminismClass::OrderInvariant),
        // §6.8-0005: split is an op-named comparator refinement, NOT a fourth class.
        other => Err(format!("`{other}` is not a determinism class (split is not a class, §6.8-0005)")),
    }
}

pub(crate) fn field<'a>(o: &'a Json, k: &str) -> Result<&'a Json, String> {
    o.get(k).ok_or_else(|| format!("missing field `{k}`"))
}
pub(crate) fn str_field(o: &Json, k: &str) -> Result<String, String> {
    field(o, k)?.as_str().map(|s| s.to_string()).ok_or_else(|| format!("`{k}` is not a string"))
}

/// The oracle-vector schemas and versions this build recognizes (§6.5-0017). RECOGNIZED-SETS,
/// not literal `==` comparisons: a future schema/version is then a DATA change here rather than a
/// comparison added at some call site and forgotten. That is the shape of KISS #271 — a hardcoded
/// required-key tuple whose new member was wired at the call site, so the gate silently stopped
/// covering it; the fix was a set, not a name. The clause's "unrecognized `schema`/`schema_version`"
/// language and this structure line up on purpose.
const RECOGNIZED_SCHEMAS: &[&str] = &["kiss-oracle-vectors-v1.json"];
const RECOGNIZED_VERSIONS: &[u64] = &[1];

/// Every top-level field §6.5-0017 requires a bundle to carry. A SET, not scattered `str_field`
/// calls, so the loader's enforcement matches the clause's required-field LIST by construction and
/// adding one is a data change (#340: a clause requiring fields its own loader did not check).
/// `schema`/`schema_version`/`ulp_metric`/`vectors` are additionally value/shape-validated below;
/// `kiss_substandard`/`spec_clause`/`generator`/`number_of_vectors` are required PRESENT here.
pub const REQUIRED_TOP_FIELDS: &[&str] = &[
    "schema", "schema_version", "kiss_substandard", "spec_clause",
    "generator", "number_of_vectors", "ulp_metric", "vectors",
];

/// The envelope gate shared by both vector bundles: every required field present, a recognized
/// `schema` and a recognized integer `schema_version`. `clause` names the rule in the decline.
pub(crate) fn check_envelope(root: &Json, schemas: &[&str], clause: &str) -> Result<(String, u64), String> {
    // §6.5-0017: a reader MUST typed-decline a bundle missing ANY required field, not only the four
    // it happens to read for value below. Before this the loader checked presence only for those.
    for f in REQUIRED_TOP_FIELDS {
        if root.get(f).is_none() {
            return Err(format!("missing required field `{f}` ({clause})"));
        }
    }
    // §6.5-0017: an unrecognized `schema` MUST typed-decline, never load-as-if-v1. Before this
    // clause the field was read and never validated — a `kiss-oracle-vectors-v99.json` ran as v1.
    let schema = str_field(root, "schema")?;
    if !schemas.contains(&schema.as_str()) {
        return Err(format!("unrecognized `schema` `{schema}` ({clause}); recognized: {schemas:?}"));
    }
    // §6.5-0017: `schema_version` MUST be READ and GATED — a corpus freezes at a version (§8), and
    // reading the field without gating on it does not satisfy the clause (cf. §6.8-0009). Before
    // this clause the field was never read at all, so a `schema_version: 999` bundle ran as v1.
    let version = field(root, "schema_version")?.as_u64().ok_or("`schema_version` is not an integer")?;
    if !RECOGNIZED_VERSIONS.contains(&version) {
        return Err(format!(
            "unrecognized `schema_version` {version} ({clause}); recognized: {RECOGNIZED_VERSIONS:?}"
        ));
    }
    Ok((schema, version))
}

pub fn load(json_text: &str) -> Result<Corpus, String> {
    let root = parse(json_text)?;
    let (schema, schema_version) = check_envelope(&root, RECOGNIZED_SCHEMAS, "§6.5-0017")?;
    let ulp_metric = str_field(&root, "ulp_metric")?;
    let raw = field(&root, "vectors")?.as_arr().ok_or("`vectors` is not an array")?;
    let mut vectors = Vec::with_capacity(raw.len());
    for (idx, v) in raw.iter().enumerate() {
        vectors.push(load_cell(v).map_err(|e| format!("vector[{idx}]: {e}"))?);
    }
    Ok(Corpus { schema, schema_version, ulp_metric, vectors })
}

/// Per-row NaN-output provenance (§6.8-0010(a)/§6.16-0010), with its biconditional.
pub(crate) fn row_nan_provenance(
    v: &Json,
    dtype: &str,
    expected: &[u8],
) -> Result<Option<crate::nan_provenance::NanProvenance>, String> {
    let nan_provenance = match v.get("nan_provenance").and_then(|x| x.as_str()) {
        None => None,
        Some("moved") => Some(crate::nan_provenance::NanProvenance::Moved),
        Some("computed") => Some(crate::nan_provenance::NanProvenance::Computed),
        Some(other) => {
            return Err(format!("`nan_provenance` must be \"moved\" or \"computed\", got `{other}`"));
        }
    };
    // The BICONDITIONAL, both arms: a NaN `expected` MUST carry a provenance, and a
    // non-NaN `expected` MUST NOT. An untested arm turns it into an implication; both
    // together make "NaN output with unknown provenance" unrepresentable in any
    // corpus that loads (§6.8-0010/§6.16-0010).
    match (crate::nan_provenance::is_nan(dtype, expected), nan_provenance.is_some()) {
        (true, false) => Err(
            "a NaN `expected` output MUST carry `nan_provenance` (moved|computed) — §6.8-0010/§6.16-0010".into(),
        ),
        (false, true) => {
            Err("`nan_provenance` is set on a non-NaN `expected` output, where it has no meaning".into())
        }
        _ => Ok(nan_provenance),
    }
}

fn load_cell(v: &Json) -> Result<Cell, String> {
    let provenance = str_field(v, "provenance")?;
    if provenance == "reference-observed" {
        return Err("provenance `reference-observed` is circular and inadmissible (§6.5-0003)".into());
    }
    let inputs_json = field(v, "inputs")?.as_arr().ok_or("`inputs` is not an array")?;
    let mut inputs = Vec::with_capacity(inputs_json.len());
    for inp in inputs_json {
        inputs.push(parse_hex(str_field(inp, "bits")?.as_str()));
    }
    let expected = parse_hex(str_field(field(v, "expected")?, "bits")?.as_str());
    let tags = field(v, "tags")?
        .as_arr()
        .ok_or("`tags` is not an array")?
        .iter()
        .filter_map(|t| t.as_str().map(|s| s.to_string()))
        .collect();
    let dtype = str_field(v, "dtype")?;

    let nan_provenance = row_nan_provenance(v, &dtype, &expected)?;

    Ok(Cell {
        tc_id: field(v, "tcId")?.as_u64().ok_or("`tcId` is not an integer")?,
        op: str_field(v, "op")?,
        dtype,
        rounding: str_field(v, "rounding")?,
        inputs,
        expected,
        class: class_from_str(&str_field(v, "class")?)?,
        ulp_bound: field(v, "ulp_bound")?.as_u64().ok_or("`ulp_bound` is not an integer")?,
        provenance,
        tags,
        has_certificate: v.get("certificate").is_some(),
        certificate_precision_bits: v.get("certificate")
            .and_then(|c| c.get("stabilized_precision_bits"))
            .and_then(|n| n.as_u64()),
        nan_provenance,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DeterminismClass;

    const SAMPLE: &str = r#"{
      "schema": "kiss-oracle-vectors-v1.json",
      "schema_version": 1,
      "kiss_substandard": "OPS",
      "spec_clause": "KISS-CONFORM-6.5-0008",
      "generator": "test-fixture",
      "number_of_vectors": 1,
      "ulp_metric": "integer totalOrder distance",
      "vectors": [
        {
          "tcId": 1, "op": "add", "dtype": "f32", "rounding": "roundTiesToEven",
          "inputs": [ {"role":"a","dtype":"f32","bits":"80 00 00 00"},
                      {"role":"b","dtype":"f32","bits":"00 00 00 00"} ],
          "expected": {"dtype":"f32","bits":"00 00 00 00"},
          "class": "exact-byte", "ulp_bound": 0, "provenance": "oracle",
          "tags": ["signed-zero"],
          "certificate": {"hardness_margin_bits": 0, "stabilized_precision_bits": 24}
        }
      ]
    }"#;

    // harness-internal: tests the suite's own corpus loader decoding a sample bundle
    #[test]
    fn loads_a_cell_with_decoded_bits_and_class() {
        let c = load(SAMPLE).unwrap();
        assert_eq!(c.schema, "kiss-oracle-vectors-v1.json");
        assert_eq!(c.vectors.len(), 1);
        let cell = &c.vectors[0];
        assert_eq!(cell.op, "add");
        assert_eq!(cell.inputs.len(), 2);
        assert_eq!(cell.inputs[0], vec![0x80, 0x00, 0x00, 0x00]); // -0.0
        assert_eq!(cell.expected, vec![0x00, 0x00, 0x00, 0x00]); // +0.0
        assert_eq!(cell.class, DeterminismClass::ExactByte);
        assert!(cell.has_certificate);
        assert_eq!(cell.provenance, "oracle");
    }

    // Backs[enforced]: KISS-CONFORM-6.5-0017 — a vector `class` outside the three-member determinism enum (`split`) is rejected, never admitted as a fourth class value
    #[test]
    fn rejects_split_as_a_class() {
        let bad = SAMPLE.replace("\"exact-byte\"", "\"split\"");
        assert!(load(&bad).is_err(), "split is not a determinism class (§6.8-0005)");
    }

    // harness-internal: loader refusal of a reference-observed provenance token; provenance is ruled out of tests (board 203, 6.5-0003)
    #[test]
    fn rejects_reference_observed_provenance() {
        let bad = SAMPLE.replace("\"oracle\"", "\"reference-observed\"");
        assert!(load(&bad).is_err(), "reference-observed is circular (§6.5-0003)");
    }

    const EXPECTED_ZERO: &str = "\"expected\": {\"dtype\":\"f32\",\"bits\":\"00 00 00 00\"}";
    const EXPECTED_QNAN: &str = "\"expected\": {\"dtype\":\"f32\",\"bits\":\"7F C0 00 00\"}";
    const ADD_PROV: &str = "\"provenance\": \"oracle\",";
    const ADD_PROV_NAN: &str = "\"provenance\": \"oracle\", \"nan_provenance\": \"computed\",";

    // harness-internal: corpus loader's own nan_provenance schema rule (NaN output must carry provenance); no clause requires this field
    #[test]
    fn nan_output_without_provenance_is_declined() {
        // §6.8-0010/§6.16-0010 biconditional ARM 1: a NaN `expected` MUST carry provenance.
        let bad = SAMPLE.replace(EXPECTED_ZERO, EXPECTED_QNAN);
        let e = load(&bad).unwrap_err();
        assert!(e.contains("nan_provenance"), "a NaN output without provenance must decline: {e}");
    }

    // harness-internal: corpus loader's own nan_provenance schema rule (non-NaN output must not carry provenance); no clause requires this field
    #[test]
    fn provenance_on_a_non_nan_output_is_declined() {
        // biconditional ARM 2 (the arm an implication would silently drop): a non-NaN
        // `expected` MUST NOT carry provenance.
        let bad = SAMPLE.replace(ADD_PROV, ADD_PROV_NAN);
        let e = load(&bad).unwrap_err();
        assert!(e.contains("non-NaN"), "provenance on a non-NaN output must decline: {e}");
    }

    // harness-internal: corpus loader's own nan_provenance schema rule (valid NaN+provenance pairing loads); no clause requires this field
    #[test]
    fn nan_output_with_provenance_loads() {
        // the valid pairing — NaN expected + provenance — loads and carries it.
        let good = SAMPLE.replace(EXPECTED_ZERO, EXPECTED_QNAN).replace(ADD_PROV, ADD_PROV_NAN);
        let c = load(&good).expect("a NaN output with provenance must load");
        assert_eq!(
            c.vectors[0].nan_provenance,
            Some(crate::nan_provenance::NanProvenance::Computed)
        );
    }

    // harness-internal: corpus loader's own nan_provenance token set (moved|computed); no clause requires this field
    #[test]
    fn rejects_unknown_nan_provenance_token() {
        let bad = SAMPLE
            .replace(EXPECTED_ZERO, EXPECTED_QNAN)
            .replace(ADD_PROV, "\"provenance\": \"oracle\", \"nan_provenance\": \"maybe\",");
        assert!(load(&bad).is_err(), "an unknown nan_provenance token must decline");
    }
}
