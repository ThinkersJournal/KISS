// SPDX-License-Identifier: MIT OR Apache-2.0
//! Loader for the region oracle-vector bundle (KISS-CONFORM-6.5-0018): a vector whose observable
//! output is produced by more than one op. The `region` states WHAT the output computes; it pins
//! nothing about how an implementation computes it, and no intermediate value is stored or compared.

use crate::corpus::{check_envelope, class_from_str, field, row_nan_provenance, str_field};
use crate::json::{parse, Json};
use crate::nan_provenance::NanProvenance;
use crate::{parse_hex, DeterminismClass};

/// The one schema this loader recognizes.
pub const REGION_SCHEMA: &str = "kiss-oracle-region-vectors-v1.json";

/// A region expression: a vector input, or a KISS-Ops op over sub-expressions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Region {
    Input(usize),
    Op { op: String, args: Vec<Region> },
}

/// One vector input: its dtype and its bytes, most significant first.
#[derive(Debug, Clone)]
pub struct RegionInput {
    pub dtype: String,
    pub bits: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct RegionCell {
    pub tc_id: u64,
    pub region: Region,
    pub dtype: String,
    pub rounding: String,
    pub inputs: Vec<RegionInput>,
    pub expected: Vec<u8>,
    pub class: DeterminismClass,
    pub ulp_bound: u64,
    pub provenance: String,
    pub tags: Vec<String>,
    /// `Some` iff `expected` is a NaN: how the OUTPUT's NaN arose on this row.
    pub nan_provenance: Option<NanProvenance>,
}

/// Load a region bundle, declining anything KISS-CONFORM-6.5-0018 names.
pub fn load(json_text: &str) -> Result<Vec<RegionCell>, String> {
    let root = parse(json_text)?;
    check_envelope(&root, &[REGION_SCHEMA], "§6.5-0018")?;
    let raw = field(&root, "vectors")?.as_arr().ok_or("`vectors` is not an array")?;
    raw.iter()
        .enumerate()
        .map(|(i, v)| load_cell(v).map_err(|e| format!("vector[{i}]: {e}")))
        .collect()
}

fn load_inputs(v: &Json) -> Result<Vec<RegionInput>, String> {
    let raw = field(v, "inputs")?.as_arr().ok_or("`inputs` is not an array")?;
    raw.iter()
        .map(|i| Ok(RegionInput { dtype: str_field(i, "dtype")?, bits: parse_hex(&str_field(i, "bits")?) }))
        .collect()
}

fn load_region(v: &Json, inputs: usize) -> Result<Region, String> {
    match (v.get("input"), v.get("op")) {
        (Some(i), None) => {
            let i = i.as_u64().ok_or("region `input` is not an integer")? as usize;
            if i >= inputs {
                return Err(format!("region `input` {i} is out of range ({inputs} inputs)"));
            }
            Ok(Region::Input(i))
        }
        (None, Some(_)) => {
            let op = str_field(v, "op")?;
            let args = field(v, "args")?.as_arr().ok_or("region `args` is not an array")?;
            let args = args.iter().map(|a| load_region(a, inputs)).collect::<Result<_, _>>()?;
            Ok(Region::Op { op, args })
        }
        _ => Err("a region node is exactly one of `input` or `op` with `args`".into()),
    }
}

fn load_cell(v: &Json) -> Result<RegionCell, String> {
    if v.get("op").is_some() {
        return Err("a region vector carries `region`, never `op` (§6.5-0018)".into());
    }
    let provenance = str_field(v, "provenance")?;
    if provenance == "reference-observed" {
        return Err("provenance `reference-observed` is circular and inadmissible (§6.5-0003)".into());
    }
    let inputs = load_inputs(v)?;
    let region = load_region(field(v, "region")?, inputs.len())?;
    let dtype = str_field(v, "dtype")?;
    let expected = parse_hex(&str_field(field(v, "expected")?, "bits")?);
    let nan_provenance = row_nan_provenance(v, &dtype, &expected)?;
    let tags = field(v, "tags")?.as_arr().ok_or("`tags` is not an array")?;
    Ok(RegionCell {
        tc_id: field(v, "tcId")?.as_u64().ok_or("`tcId` is not an integer")?,
        region,
        rounding: str_field(v, "rounding")?,
        inputs,
        class: class_from_str(&str_field(v, "class")?)?,
        ulp_bound: field(v, "ulp_bound")?.as_u64().ok_or("`ulp_bound` is not an integer")?,
        provenance,
        tags: tags.iter().filter_map(|t| t.as_str().map(str::to_string)).collect(),
        nan_provenance,
        dtype,
        expected,
    })
}
