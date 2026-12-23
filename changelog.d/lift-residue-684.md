kind: **BREAKING**: Semantics `lift_residue` field and residue regions identified by node number
---
- **BREAKING, `contract_version` 6 to 7.** The Semantics field set changes and the golden contract corpus is regenerated.** A `declared-op-tag` Semantics now carries the field `lift_residue` after `op_dag` (KISS-CONTRACT-6.4-0012): `[]` when nothing was left un-lifted, otherwise `Residue{<region>; <category>; <ops_version>}` entries; any other kind carries none.
- **A residue region is the ascending list of node numbers** of one maximal connected component of un-lifted nodes, numbered by position in the input vector's own node table (KISS-CONSUME-6.3-0009). The numbers mean something only with that vector; the contract does not bind them to it.
- New reader `conformance/src/lift_residue.rs`, accepted and declined section vectors, and tests in `conformance/tests/contract_lift_residue.rs`.
