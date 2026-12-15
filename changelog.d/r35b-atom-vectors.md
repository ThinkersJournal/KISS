kind: **BREAKING**: a closed operand-role set, atan and cos oracle vectors (#465, #373, #511, #875)
---
### Added

- `conformance/src/hp/atoms.rs`: an `Atan` atom (Euler series, with a reciprocal branch for |x| > 1) and its `semantics::atan` front door. `conformance/tests/hp_err_ulps_soundness.rs` checks its `err_ulps` against a 120-digit decimal reference.
- `conformance/corpus/ops-transcendental-edges.json`: interior `cos` and `atan` oracle vectors. `conformance/tests/mint_transcendental_edges.rs` checks them against an independent decimal series (#465). Interior vectors for `erf` and `lgamma` remain open (ROADMAP R3.5).
- KISS-OPS-6.11-0030: the operand-role set is closed, `data`, `cond`, `index`, `address` (#875). A survey of kiss-ref, Unpopped, Fuel and Baracuda found no role string outside it.
- `spec/conform.md`: an informative note after KISS-CONFORM-6.5-0002 saying disjoint manifests are necessary but not sufficient for independence of derivation (#511).

### Changed

- **Breaking:** the Grammar encoder and decoder decline a role token outside the closed set (`Decline::BadRoleToken`, `DecodeDecline::BadRoleToken`), and decline a role with a non-token dtype (`BadRoleDtype`, #373). KISS-GRAMMAR-6.6-0005 and the Grammar §6.1 prose cite KISS-OPS 6.11-0030.
