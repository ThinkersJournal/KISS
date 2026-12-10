// SPDX-License-Identifier: MIT OR Apache-2.0
//! Bind-time decline vectors carry their bound environment (KISS-Conform §6.7-0006).

use kiss_conformance::bind::bind_expr;
use kiss_conformance::bind_vectors::{bind_vector_env, emit_bind_vectors_json, BIND_VECTORS};

// Backs[enforced]: KISS-CONFORM-6.7-0006 — every vector is replayed under the environment it carries and yields its one pinned outcome; the same expression under a substituted environment yields a different one
#[test]
fn test_conform_bind_vector_environment() {
    let committed = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/corpus/bind_vectors.json"))
        .expect("corpus file");
    assert_eq!(
        committed.replace("\r\n", "\n"),
        emit_bind_vectors_json(),
        "stale: cargo run --bin emit_bind_vectors > conformance/corpus/bind_vectors.json"
    );
    for (name, expr, n, expect) in BIND_VECTORS {
        let got = bind_expr(expr, &bind_vector_env(n), None).err().map_or("ok", |d| d.code());
        assert_eq!(got, expect, "{name}");
    }
    // negative control: a harness that substitutes its own environment gets a different verdict.
    let substituted = bind_expr("8 / (n - 5)", &bind_vector_env(12), None);
    assert_eq!(substituted, Ok(1));
}
