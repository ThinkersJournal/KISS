// SPDX-License-Identifier: MIT OR Apache-2.0
//! Regenerate `conformance/corpus/bind_vectors.json` (KISS-CONFORM-6.7-0006). Prints to stdout:
//!
//! ```sh
//! cargo run --bin emit_bind_vectors > conformance/corpus/bind_vectors.json
//! ```
//!
//! `test_conform_bind_vector_environment` asserts the committed file equals this output byte for byte.

fn main() {
    kiss_conformance::cli::basics("emit_bind_vectors", "Prints the committed vector artifact to stdout (no files are written).", &[]);
    print!("{}", kiss_conformance::bind_vectors::emit_bind_vectors_json());
}
