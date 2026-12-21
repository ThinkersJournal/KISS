// SPDX-License-Identifier: MIT OR Apache-2.0
//! The Semantics `lift_residue` field (KISS-CONTRACT-6.4-0012, KISS-CONSUME-6.3-0008; board 684).
//!
//! A `declared-op-tag` Semantics records the un-liftable remainder of the input as an array of
//! `Residue{<region>; <category>; <ops_version>}` entries. A **region** is the ascending list of the
//! node numbers of one maximal connected component of un-lifted nodes; a node number is the 0-based
//! position of the node in the **input vector's own serialized node table** (KISS-CONSUME-6.1-0004),
//! so a number means something only together with the vector it was computed from.

/// The residue-bearing category tokens (KISS-CONSUME-6.3-0004), byte-exact.
pub const CATEGORIES: [&str; 2] = ["unrecognized-but-expressible", "inexpressible-residue"];

/// One recorded residue entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResidueEntry {
    /// The node numbers of one maximal connected component of un-lifted nodes, strictly ascending.
    pub region: Vec<u32>,
    /// One of [`CATEGORIES`].
    pub category: String,
    /// The KISS-Ops revision token under which the determination was made (the spelling of a
    /// `revision_base` element, KISS-CONTRACT-6.9-0009).
    pub ops_version: String,
}

/// A typed decline of a `lift_residue` value. Never a panic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResidueDecline {
    /// Not `[...]`.
    NotAnArray,
    /// An entry that is not `Residue{<region>; <category>; <ops_version>}`.
    Malformed(String),
    /// A region that is empty or not `[n, n, ...]`.
    BadRegion(String),
    /// A node number that is not a canonical decimal `u32` (§6.11-0001).
    BadNodeNumber(String),
    /// Region node numbers that are not strictly ascending.
    RegionNotAscending(String),
    /// A category that is not one of [`CATEGORIES`].
    BadCategory(String),
    /// An empty `ops_version`, or one containing whitespace or any of `,;[]{}`.
    BadVersion(String),
    /// Entries not strictly ascending by the first node number of their region.
    EntriesNotAscending,
    /// Two entries name the same node (regions of maximal components are disjoint).
    RegionsOverlap(u32),
}

fn node_number(s: &str) -> Result<u32, ResidueDecline> {
    crate::contract::parse_canonical_u64(s)
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| ResidueDecline::BadNodeNumber(s.to_string()))
}

fn parse_region(s: &str) -> Result<Vec<u32>, ResidueDecline> {
    let inner = s
        .strip_prefix('[')
        .and_then(|v| v.strip_suffix(']'))
        .filter(|v| !v.is_empty())
        .ok_or_else(|| ResidueDecline::BadRegion(s.to_string()))?;
    let nodes = inner.split(", ").map(node_number).collect::<Result<Vec<u32>, _>>()?;
    if nodes.windows(2).any(|w| w[0] >= w[1]) {
        return Err(ResidueDecline::RegionNotAscending(s.to_string()));
    }
    Ok(nodes)
}

fn version_ok(v: &str) -> bool {
    !v.is_empty() && !v.chars().any(|c| c.is_whitespace() || ",;[]{}".contains(c))
}

/// Read a `lift_residue` value: `[]`, or `[Residue{[i0, i1]; <category>; <ops_version>}, ...]`, entries
/// strictly ascending by the first node number of their region, no node named twice.
pub fn parse_lift_residue(value: &str) -> Result<Vec<ResidueEntry>, ResidueDecline> {
    let inner = value.strip_prefix('[').and_then(|v| v.strip_suffix(']')).ok_or(ResidueDecline::NotAnArray)?;
    let mut out: Vec<ResidueEntry> = Vec::new();
    let mut rest = inner;
    while !rest.is_empty() {
        let bad = || ResidueDecline::Malformed(rest.to_string());
        let body = rest.strip_prefix("Residue{").ok_or_else(bad)?;
        let end = body.find('}').ok_or_else(bad)?;
        let parts: Vec<&str> = body[..end].split("; ").collect();
        let [region, category, version] = parts[..] else { return Err(bad()) };
        let region = parse_region(region)?;
        if !CATEGORIES.contains(&category) {
            return Err(ResidueDecline::BadCategory(category.to_string()));
        }
        if !version_ok(version) {
            return Err(ResidueDecline::BadVersion(version.to_string()));
        }
        out.push(ResidueEntry { region, category: category.to_string(), ops_version: version.to_string() });
        let after = &body[end + 1..];
        if after.is_empty() {
            break;
        }
        rest = after.strip_prefix(", ").filter(|r| !r.is_empty()).ok_or_else(bad)?;
    }
    if out.windows(2).any(|w| w[0].region[0] >= w[1].region[0]) {
        return Err(ResidueDecline::EntriesNotAscending);
    }
    let mut seen = std::collections::BTreeSet::new();
    for e in &out {
        for &n in &e.region {
            if !seen.insert(n) {
                return Err(ResidueDecline::RegionsOverlap(n));
            }
        }
    }
    Ok(out)
}

/// Render entries in the canonical text form (the inverse of [`parse_lift_residue`]).
pub fn render_lift_residue(entries: &[ResidueEntry]) -> String {
    let one = |e: &ResidueEntry| {
        let region: Vec<String> = e.region.iter().map(u32::to_string).collect();
        format!("Residue{{[{}]; {}; {}}}", region.join(", "), e.category, e.ops_version)
    };
    format!("[{}]", entries.iter().map(one).collect::<Vec<_>>().join(", "))
}

/// The residue regions of an input structure graph (KISS-CONSUME-6.3-0008): one region per maximal
/// connected component of un-lifted nodes, the connection being any edge (in either direction) between
/// two un-lifted nodes. `edges` are `(from, to)` node numbers in the graph's own node table; `lifted[i]`
/// says node `i` was lifted. Each region is ascending and the regions are ordered by their first node.
pub fn residue_regions(lifted: &[bool], edges: &[(u32, u32)]) -> Vec<Vec<u32>> {
    let n = lifted.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(p: &mut [usize], x: usize) -> usize {
        let mut r = x;
        while p[r] != r {
            r = p[r];
        }
        let mut c = x;
        while p[c] != r {
            let next = p[c];
            p[c] = r;
            c = next;
        }
        r
    }
    for &(a, b) in edges {
        let (a, b) = (a as usize, b as usize);
        if a < n && b < n && !lifted[a] && !lifted[b] {
            let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
            if ra != rb {
                parent[ra.max(rb)] = ra.min(rb);
            }
        }
    }
    let mut by_root: std::collections::BTreeMap<usize, Vec<u32>> = std::collections::BTreeMap::new();
    for i in 0..n {
        if !lifted[i] {
            let r = find(&mut parent, i);
            by_root.entry(r).or_default().push(i as u32);
        }
    }
    let mut regions: Vec<Vec<u32>> = by_root.into_values().collect();
    regions.sort_by_key(|r| r[0]);
    regions
}
