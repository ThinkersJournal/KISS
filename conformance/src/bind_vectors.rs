// SPDX-License-Identifier: MIT OR Apache-2.0
//! Bind-time decline vectors: each case carries the bound environment it is evaluated under
//! (KISS-Conform §6.7-0006; the declines are KISS-Contract §6.12).

use crate::bind::bind_expr;
use crate::dispatch_expr::LaunchScalars;

/// One vector: name, expression, the launch scalar `n`, and the expected outcome (`ok` or a
/// decline code).
pub type BindVector = (&'static str, &'static str, i64, &'static str);

/// The pinned cases. `ws_bytes` is in the vocabulary and assigned by none of these environments.
pub const BIND_VECTORS: [BindVector; 12] = [
    ("bound_n1", "ceil_div(n,4)*4", 1, "ok"),
    ("bound_n12", "ceil_div(n,4)*4", 12, "ok"),
    ("bound_n4096", "ceil_div(n,4)*4", 4096, "ok"),
    ("unbound_symbol", "n+ws_bytes", 12, "unbound_symbol"),
    ("negative_extent", "n-6", 5, "extent_out_of_range"),
    ("product_overflow", "9223372036854775807*n", 2, "affine_overflow"),
    ("min_over_minus_one", "(0-9223372036854775807-1)/(0-1)", 2, "build_time"),
    ("constant_ceil_div_overflow", "ceil_div(1,9223372036854775807+1)", 2, "build_time"),
    ("overflow_before_unbound", "(9223372036854775807+n)+ws_bytes", 2, "affine_overflow"),
    ("unbound_before_overflow", "ws_bytes+(9223372036854775807+n)", 2, "unbound_symbol"),
    ("bound_zero_divisor", "8/(n-5)", 5, "division_by_zero"),
    ("bound_negative_ceil_divisor", "ceil_div(8,n-7)", 5, "ceil_div_divisor"),
];

/// The bound environment of a case: rank 2, `n` as stated, one operand of extents `[3,4]` and
/// strides `[4,1]`, offset 0, no workspace size, no parameters.
pub fn bind_vector_env(n: i64) -> LaunchScalars {
    LaunchScalars {
        rank: 2,
        n,
        extents: vec![vec![3, 4]],
        strides: vec![vec![4, 1]],
        idx_extents: vec![],
        off: vec![0],
        ws_bytes: None,
        param: vec![],
    }
}

fn case_json((name, expr, n, expect): BindVector) -> String {
    let value = bind_expr(expr, &bind_vector_env(n), None)
        .map_or_else(|_| "null".to_string(), |v| v.to_string());
    format!(
        "    {{\"name\": \"{name}\", \"expr\": \"{expr}\", \"environment\": {{\"rank\": 2, \"n\": {n}, \
         \"extents\": [[3, 4]], \"strides\": [[4, 1]], \"idx_extents\": [], \"off\": [0], \
         \"ws_bytes\": null, \"param\": []}}, \"expect\": \"{expect}\", \"value\": {value}}}"
    )
}

/// The committed `conformance/corpus/bind_vectors.json`, byte for byte.
pub fn emit_bind_vectors_json() -> String {
    let cases: Vec<String> = BIND_VECTORS.iter().map(|&v| case_json(v)).collect();
    format!(
        "{{\n  \"schema\": \"kiss-bind-vectors-v1.json\",\n  \
         \"generated_from\": \"conformance/src/bind_vectors.rs::emit_bind_vectors_json\",\n  \
         \"clause\": \"KISS-CONFORM-6.7-0006\",\n  \"cases\": [\n{}\n  ]\n}}\n",
        cases.join(",\n")
    )
}
