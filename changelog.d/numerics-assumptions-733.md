kind: **BREAKING**: Guarantees `numerics_assumptions` field (finite-inputs, flush-subnormals)
---
- **BREAKING, `contract_version` 7 to 8.** The golden contract corpus (`conformance/corpus/contract_vectors.json`) is regenerated; the version byte and every CRC move.
- **New optional Guarantees field `numerics_assumptions` (KISS-CONTRACT-6.8-0016)**, pinned last after `accumulation_k`: an array from the closed set `finite-inputs`, `flush-subnormals`, strictly ascending, no repeat; `[]` declines; absent means full IEEE 754-2019 behavior.
- **`finite-inputs`** is a caller promise of no NaN or infinity input. The emitter may drop the code that handles them but may not change any result for an input that meets the promise; the result for an input that breaks it is unspecified.
- **Two plain-reading sentences:** the NaN and infinity rules of KISS-Ops (6.2-0003, 6.2-0009, 6.7-0002) bind a kernel only inside its declared domain, and a consumer must not invoke it outside; a kernel declaring `finite-inputs` still produces the IEEE result when a finite input overflows to an infinity mid-operation.
- **`flush-subnormals` with a `bit-stable` `math_fidelity` is a typed decline** (restates KISS-OPS-6.17-0002); `finite-inputs` is accepted with `bit-stable`. KISS-OPS-6.17-0002's last sentence now points at the field.
- Reader `parse_numerics_assumptions` in `conformance/src/wire_fields.rs`; test `test_contract_numerics_assumptions_field`; one accepted and one declined section vector.
