# Changelog

`kiss-conformance` (the reference crate and the spec it binds). Pre-1.0, a breaking change moves the
second number.

## 0.41.4 — additive (conformance harness)

- **Conformance harness** (ROADMAP R5.12, one item): `reduce_mean` over axis 1 (only) of a rank-2 tensor is now differenced as `div(reduce(sum, x, axis), extents[axis])`, with two dissimilar C kernels accepted and a divide-by-total-count kernel caught. No spec, corpus or wire change.

## 0.41.3 — interior `lgamma` oracle vectors for negative non-integers (R3.5)

`conformance/corpus/ops-transcendental-edges.json` gains 18 `lgamma` cells at x < 0 (nine points, f32 and f64: -0.001, -0.5, -1.0009765625, -1.5, -3.5, -10.5, -47.5, -100.25, -1000.5), appended after the positive ones so no earlier `tcId` moves. The `Lgamma` atom in `conformance/src/hp/atoms.rs` now takes non-integer x in [-1024, -2^-30]: no reflection through `sin(pi x)` is needed, because its existing recurrence shift gives `ln|Γ(x)| = lnΓ(x+m) - ln|x (x+1) … (x+m-1)|` with the same exactness and error bookkeeping. New `semantics::lgamma` and `semantics::lgamma_f64` answer both signs; `lgamma_pos*` are unchanged. Checked: `conformance/tests/hp_lgamma.rs` (the bound is sound at eleven negative points, against 256-bit references from the reflection formula in mpmath) and `conformance/tests/mint_transcendental_edges.rs` (all 18 cells pinned to the reflection formula). -2.5 and -2.75 are in the atom test but not in the corpus: they sit near zeros of `lgamma`, where CPython's `math.lgamma` is 74 and 355 ULP off, so a vector there would fail ordinary implementations at the 8 ULP floor. Lineage: one author, two methods. Still untested: x < -1024, x > 2^30, and accuracy near the negative zeros. `conformance/corpus/PINS.sha256` is re-pinned. `ROADMAP.md` R5.14 also records that two of its items were already covered by `tools/kiss_comparators.py` and `tools/kiss_tables.py`.

## 0.41.2 — const exact-bits vectors (no byte of the Source kind moves)

- **Vector pair for the exact-bits rule (KISS-OPS-6.12-0002):** the golden op_dag vectors gain four accepted `const` documents (a quiet NaN payload, a signalling NaN, a signed zero, an f64 NaN payload) and two declined spellings (bits longer than the dtype width, no `0x` prefix). No published byte of the Source node kind changes; the golden contract corpus is regenerated for the added vectors.

## 0.41.1 — spec, docs and tools: retired-suite window (8-0008), role-absence convention, ULP second engine, retired clause IDs

- `CONTRIBUTING.md` gains convention 23: a claim that an implementation does not occupy a role names the role and instrument, gives a re-runnable query at a named commit with a positive control, says whether the absence is a decision or a limit, and says what would make it false. It adds no MUST. `ROADMAP.md` R3.7 records the trigger for revisiting a clause: a second claimant.
- `KISS-CONFORM-8-0008` named a "stated support window" that no document stated. It is now twelve months from the release of the superseding version; after that the superseded suite is kept as an archive and need not be runnable. Spec text only: no wire byte, corpus file or code changes. The clause stays `untested` in `conformance/UNBACKED.tsv` (no retirement floor exists to test against).
- `tools/validate_corpus.py` now re-derives the oracle corpus's ULP cells with mpmath (`tools/corpus_ulp.py`), and CI runs it over every bundle that has one. All 222 cells agree. No corpus byte changed (ROADMAP R5.12, ULP part).
- `tools/kiss_sidecar.py` now accepts a sidecar entry with `status: retired` whose ID is still named in the prose but no longer defined, and fails if it is defined again or dropped. `kiss_trace.py` marks a test citing such an ID as a retired cite (KISS-CONFORM-6.2-0003). No clause is retired today and no corpus byte changed (ROADMAP R5.6, retired-ID part).

## 0.41.0 — **BREAKING**: Guarantees `numerics_assumptions` field (finite-inputs, flush-subnormals)

- **BREAKING, `contract_version` 7 to 8.** The golden contract corpus (`conformance/corpus/contract_vectors.json`) is regenerated; the version byte and every CRC move.
- **New optional Guarantees field `numerics_assumptions` (KISS-CONTRACT-6.8-0016)**, pinned last after `accumulation_k`: an array from the closed set `finite-inputs`, `flush-subnormals`, strictly ascending, no repeat; `[]` declines; absent means full IEEE 754-2019 behavior.
- **`finite-inputs`** is a caller promise of no NaN or infinity input. The emitter may drop the code that handles them but may not change any result for an input that meets the promise; the result for an input that breaks it is unspecified.
- **Two plain-reading sentences:** the NaN and infinity rules of KISS-Ops (6.2-0003, 6.2-0009, 6.7-0002) bind a kernel only inside its declared domain, and a consumer must not invoke it outside; a kernel declaring `finite-inputs` still produces the IEEE result when a finite input overflows to an infinity mid-operation.
- **`flush-subnormals` with a `bit-stable` `math_fidelity` is a typed decline** (restates KISS-OPS-6.17-0002); `finite-inputs` is accepted with `bit-stable`. KISS-OPS-6.17-0002's last sentence now points at the field.
- Reader `parse_numerics_assumptions` in `conformance/src/wire_fields.rs`; test `test_contract_numerics_assumptions_field`; one accepted and one declined section vector.

## 0.40.1 — spec: ShapeExpr `Tuple` and `Select`, experimental extensions (additive)

Adds two experimental-range shape-expression constructors, registered through the umbrella extension registry (owner Unpopped, board 740). `Tuple([ShapeExpr, …])` (tag `0x0D`, KISS-OPS-6.20-0013) is an ordered list of shapes, nesting to at most eight `Tuple`/`Select` levels; a gap anywhere inside makes the whole value a gap. `Select(op, value, constant, then, else)` (tag `0x0E`, KISS-OPS-6.20-0014) is the first shape when `value op constant` holds and the second otherwise: one op byte (0 equal, 1 not equal, 2 less than, 3 less than or equal, 4 greater than, 5 greater than or equal), the compared `DimExpr`, an inline signed 8-byte constant, then the two shapes; only the chosen branch is evaluated and a gap in the compared expression is a gap. Both decline malformed blobs with a typed decline. No structure key encodes a shape expression and no existing byte changes. The reference evaluator `conformance/src/shape_expr.rs` gains both, with goldens and declines in `conformance/tests/shape_expr.rs`. Promotion past experimental needs two independent implementations that pass; the reference and kiss-ref count as one.

## 0.40.0 — **BREAKING**: Semantics `lift_residue` field and residue regions identified by node number

- **BREAKING, `contract_version` 6 to 7.** The Semantics field set changes and the golden contract corpus is regenerated.** A `declared-op-tag` Semantics now carries the field `lift_residue` after `op_dag` (KISS-CONTRACT-6.4-0012): `[]` when nothing was left un-lifted, otherwise `Residue{<region>; <category>; <ops_version>}` entries; any other kind carries none.
- **A residue region is the ascending list of node numbers** of one maximal connected component of un-lifted nodes, numbered by position in the input vector's own node table (KISS-CONSUME-6.3-0009). The numbers mean something only with that vector; the contract does not bind them to it.
- New reader `conformance/src/lift_residue.rs`, accepted and declined section vectors, and tests in `conformance/tests/contract_lift_residue.rs`.

## 0.39.0 — **BREAKING**: contract_version 6, wire fields accumulation_k and output_extents, MathFidelity contraction-permitted

- **BREAKING, `contract_version` 5 to 6.** The golden contract corpus (`conformance/corpus/contract_vectors.json`) is regenerated; the version byte and every CRC move.
- **Frame errors (KISS-CONTRACT-6.11-0011):** a `len=007` header, a body overrun and a body over the 2^24 cap each end the bundle as a frame error; earlier siblings are kept.
- **Constant overflow is a build-time fault (6.12-0005):** an expression whose constant operands overflow is declined at build time; one that names a symbol declines at bind time as `affine_overflow`. The `min_over_minus_one` vector now expects `build_time`; a `constant_ceil_div_overflow` vector is added.
- **Tier entries (6.8-0002):** an entry with none of `max_ulp`, `max_relative`, `max_absolute` is not a tier and declines with a typed decline; the three forms are pinned.
- **Canonical expression text (6.6-0006):** decimal literals without leading zeros, no whitespace, one expression per axis.
- **`revision_base` is a four-element array** `[ops, grammar, semver, generator_commit]` (6.9-0009), validated by the provenance reader.
- **New optional Guarantees field `accumulation_k` (6.8-0015)** and **Interface field `output_extents` (6.5-0021, shape check 6.4-0011)**, each pinned last in its section; an accumulator-keyed cell with no `accumulation_k` declines. Accepted and declined vectors for each.
- **New MathFidelity value `contraction-permitted`** (KISS-OPS-6.17-0013): ordinal 3, Classify `<mp>` code `fc`, Announce accuracy-record set `{1, 2, 3}`, Contract spelling without a width. Accepted and declined vectors.
- **Classify:** 6.7-0014 is a MUST (a reader with no arm for a token's version declines it); a rank-1 reduction keyed `rlast` declines (6.6-0009), with a vector.
- **Not in this change:** the representation of the six non-input scalar-source leaves is unchanged.
- Verified by `conformance/tests/contract_wire_fields.rs`, `conformance/tests/contract_tier_entry.rs`, `conformance/tests/bundle_isolation.rs`, `conformance/tests/contract_math_fidelity_width.rs` and the regenerated corpora under `conformance/corpus`.

## 0.38.1 — union batch 5, dtype `s1z4m11` (additive)

- **One dtype token, closed set 38 to 39 (35 usable, 4 reserved):** `s1z4m11` (KISS-CLASSIFY-6.1-0024), a signed 16-bit integer with magnitude up to 2047 (range -2047 to 2047), appended after `u2` so no existing ordinal moves. The clause states width, signedness and range only; its in-memory encoding is not stated. Named for the Unpopped union row U118 (the element type of one matrix-multiply kind; it is not `i16`). Additive: no existing token, key or vector changes; `conformance/corpus/dtype_manifest.json`, `conformance/corpus/opattrs_field_types.json` and `conformance/corpus/structure_key_vectors.json` gain the one row.
- Verified by `test_classify_s1z4m11_token` in `conformance/tests/classify_union_tokens.rs` and the dtype-manifest tests in `tools/test_kiss_dtypes_manifest.py`.

## 0.38.0 — **BREAKING**: `CellOperand` gains `quant_carried` and `symbolic_extent`; the quant record and symbolic_extent are modelled and tested (6.3-0004, -0009, -0010); ROADMAP rows brought current

`conformance/src/derive.rs` models the two operand records the key must not read: `QuantCarried {family, sub_byte_bits, scale_placement}` and `SymbolicExtent {axis, kind}` with `SymbolicKind {scalar, range, affine}` (an uninterpreted tag; `SymbolicExtent::new` is `None` iff `axis >= rank`). **Breaking for a struct-literal consumer:** `CellOperand` has two new public fields, `quant_carried` and `symbolic_extent`, both `None` for an operand that carries neither record. `conformance/tests/classify_operand_records.rs` backs KISS-CLASSIFY-6.3-0004 (the stored extent is the capacity: it keys the index width, 64-bit units), 6.3-0010 (a cell with the record derives byte for byte the key of the same cell without it, for every kind) and 6.3-0009 (family, sub_byte_bits and scale_placement are carried and never keyed; dequant_form is keyed; block_shape reaches the key only as the product). Each test failed under a mutation of its subject before the mutation was removed. `spec/classify.md` 6.3-0009 and 6.3-0009b gain the prose exception that the product of block_shape is keyed as the block length from sk8 (6.6-0022a), which derive.rs already implemented (pm ruling 2026-12-17; no reader obligation or wire byte changes). Floor: harness 570 -> 573, untested 392 -> 389; the three rows leave `UNBACKED.tsv`.

`conformance/cuda/build_and_run.bat` no longer defaults to the absent MSVC toolset 14.29 (no pin unless `KISS_VCVARS_VER` is set) and finds Visual Studio with `vswhere -all`. The device leg still cannot compile on this box (no CUDA-parseable toolset: board 682).

ROADMAP: R3.8, R3.11, R3.12 rows corrected (their children are closed), R1.22 recorded as landed (KISS-CONTRACT-6.12, #792/#797), R1.10/R1.11/R1.15/R5.1/R5.19 carry the 2026-12-17 pm rulings, R1.24/R1.25 the Fuel 2026-12-19 waits. Two doc comments say `c64` instead of the retired `c32`.

## 0.37.14 — Classify tail: the complex interleaved layout is tested (6.1-0012), 6.0-0001 is definitional (0.37.14 proposed; the PM allocates)

`dtype::c64_pack`/`c64_unpack` and `c128_pack`/`c128_unpack` store a complex element as an interleaved `(real, imag)` pair with the real part in the lower-addressed half (components little-endian, which the clause leaves open), and `tests/classify_complex_layout.rs` pins KISS-CLASSIFY-6.1-0012 against hand-written IEEE 754 literals for `(1.0, 2.0)`, so a swapped half fails it. KISS-CLASSIFY-6.0-0001 moves to `definitional` in `UNBACKED.tsv` and 6.8-0017's note names which half is backed (6.8-0008, -0010, -0011) and which is the external gate; no clause text or wire byte changes. ROADMAP R3.2 records the ruling (pm-kernels, 2026-12-17) and the blocker on 6.3-0004, -0009, -0010. Floor: harness 567 -> 568, untested 394 -> 392.

## 0.37.13 — two injectivity clauses and three conventions (KISS#167, board 673 B plus C)

Adds `KISS-GRAMMAR-6.8-0015` (op names to tag serializations are injective, read over `conformance/corpus/op_manifest.json`) and `KISS-CLASSIFY-6.8-0019` (a `target_capability` token identifies one namespace and capability-set pair, and the namespaces in `conformance/registry/namespaces.json` are pairwise distinct), each with a test over the published file in `conformance/tests/wire_identity_injectivity.rs`. The dtype table gets only a set-cardinality test over its 38 tokens, no clause. `CONTRIBUTING.md` gains conventions 20 (identity maps are injective, checked over the published file), 21 (classification maps need not be) and 22 (the diagnostics ladder: comment, test, constructor). No wire field, vector or byte changes; capability bits and decline codes stay unstated.

## 0.37.12 — interior `lgamma` oracle vectors for x > 0 (R3.5b)

`conformance/corpus/ops-transcendental-edges.json` gains 24 interior `lgamma` cells (twelve points at x > 0, f32 and f64: 0.001, 0.25, 0.5, 1.5, 2.5, 3, 4.5, 10, 47.5, 48, 100, 1000), appended after the `erf` cells so no earlier `tcId` moves. They come from a new rigorous `hp` atom, `Lgamma` in `conformance/src/hp/atoms.rs`: the argument is shifted up to y >= 48 by the recurrence, `ln Γ(y)` is summed from Stirling's series with 70 terms (the Bernoulli coefficients are a 256-bit table in `conformance/src/hp/consts.rs`, minted from exact rationals), and the remainder, smaller than the first omitted term, is charged at about `2^-360`. `Log`'s body is now the shared `ln_reduced` so the atom can take the logarithm of a `BigFloat`; `conformance/tests/hp_log.rs` and `conformance/tests/hp_err_ulps_soundness.rs` pass unchanged. `semantics::lgamma_pos` and `semantics::lgamma_pos_f64` answer `2^-30 <= x <= 2^30` (and `1` and `2` as exactly `+0`) and give `None` elsewhere. Checked: `conformance/tests/hp_lgamma.rs` (the bound is sound against 256-bit references from Spouge's formula, a different method; the first Stirling coefficients are `1/12`, `-1/360`, `1/1260`; two mutations of the atom are caught, see the PR) and `conformance/tests/mint_transcendental_edges.rs` (all 24 cells pinned to an independent decimal table). Lineage, stated plainly: one author, two methods, with CPython's `math.lgamma` (its own Lanczos code, not a platform libm) as a second opinion only; it differs from the correctly rounded value by up to 15 ULP at f64 (1.5), so a correct 8-ULP `lgamma` passes these cells and that implementation does not. `lgamma` at x < 0 and x > 2^30 stays untested. `conformance/corpus/PINS.sha256` is re-pinned.

## 0.37.11 — CONTRIBUTING convention 19, a lookup miss is a finding (KISS#165, board 674 B)

`CONTRIBUTING.md` gains evidence convention 19: a lookup miss on a value an instrument extracted as an instance of the thing it checks is a finding, never a skip. It records the three fixed instances (`tools/kiss_tables.py` twice, the `tools/kiss_trace.py` floor parser), points at `docs/options-165-unrecognized-value-is-not-a-pass.md` for the options, and carries its own revisit trigger (a fourth instance, or a low-noise detector). CONTRIBUTING only: no clause, no lint, no byte change.

## 0.37.10 — interior `erf` oracle vectors (R3.5a)

`conformance/corpus/ops-transcendental-edges.json` gains 16 interior `erf` cells (eight points, f32 and f64: 0.0625, 0.5, 1, -1, 2, 3, 5, 5.9), appended after the existing cells so no earlier `tcId` moves. They come from a new rigorous `hp` atom, `Erf` in `conformance/src/hp/atoms.rs` (Maclaurin series; the cancellation of about `e^(x^2)` is charged into `err_ulps` term by term), with the constant `2/sqrt(pi)` as a 1152-bit table in `conformance/src/hp/consts.rs` that `conformance/tests/hp_consts.rs` recomputes in full from a raw big-integer Machin and `isqrt`. `semantics::erf` and `semantics::erf_f64` answer `|x| >= 6` as `+-1` (erfc(6) is under half the spacing below 1). Checked: `conformance/tests/hp_erf.rs` (the bound is sound against 256-bit references from a different method; the 256- and 1024-bit evaluations agree; dropping the term errors from the bound makes the soundness test fail with `UNSOUND`, erf(5)), and `conformance/tests/mint_transcendental_edges.rs` pins all 16 cells to an independent decimal series. Lineage, stated plainly: one author, two methods, with libm as a second opinion only; libm `math.erf` is not correctly rounded and differs by 1 ULP at f64 erf(0.0625) and erf(5.9). `lgamma` interior points are not minted yet. `conformance/corpus/PINS.sha256` is re-pinned for the edges file.

## 0.37.9 — docs

`ROADMAP.md` rows R1.9, R1.12, R1.13 and R1.19 brought to what `origin/main` 7be92d4e says, each with the evidence read: R1.9 done by #582 (math_fidelity ordinals pinned, `not_emitted` empty), R1.12 closed (KISS#298 is CLOSED), R1.13 done by #782 and #783 (Interface `output_layouts`), R1.19 answered by `squeeze` (KISS-OPS-6.11-0022). KISS#316 and #426 stay open until the filer confirms. R1.11 is unchanged: it is still a real wire decision. Roadmap text only: no spec, vector or byte change.

## 0.37.8 — docs

Two options notes for the parked R3.7 normative items: `docs/options-165-unrecognized-value-is-not-a-pass.md` (KISS#165: what is already fixed at 6b406ae9, four options, a recommendation, questions for CireSnave) and `docs/options-155-conformance-claim-names-roles.md` (the RFC KISS#155: what KISS says today, four options, a recommendation, questions). No clause text, tool or byte changes.

## 0.37.7 — docs

New options note `docs/options-167-wire-identity-injectivity.md` for KISS#167 (injectivity of wire identities): what KISS states and checks today per wire identity (measured at 6b406ae9), four options, a recommendation and three questions for CireSnave. No clause text, test or byte changes.

## 0.37.6 — ledger

R3.2 field 8: the `reduce` coordinate of `conformance/corpus/structure_key_vectors.json` now has a discriminating pair. On a unit frame `[1,1]` the reduced axis does not change an operand sub-key, so reducing axis 0 (`x01`) and axis 1 (`rlast`) give tokens equal in every field but the reduce field; both are derived by `derive_structure_key` and added as `reduction_unit_frame_axis0` and `reduction_unit_frame_axis1` in `conformance/src/reference_vectors.rs` (corpus regenerated with `emit_structure_key_vectors`: 36 -> 38 positive vectors, nothing else moved). `conformance/UNDISCRIMINATED.tsv` no longer lists field 8, so `tools/kiss_pairs.py` reports 0 `unauthored` debt. KISS-CONFORM-6.14-0001 and -0004 stay `untested`, with their reasons rewritten: the tool measures one vector file, the clauses bind the whole vector set. No spec text and no existing token changed.

## 0.37.5 — docs

`CONTRIBUTING.md` drafting rules gain the convention of KISS#319: a normative condition MAY be unquantified IFF the obligation it serves is checkable by effect without the quantity (the test is whether a separate effect-checkable obligation exists; say which is mechanism and which is the obligation; worked instance `KISS-CONFORM-6.5-0009`). `ROADMAP.md`: the open-issue count 139 -> 17 (at 6b406ae9, 2026-12-16), the R3.7 row records the reduce pair (#881), the written convention, and that #165, #155, #167, #319 and #409 were closed by the issue clock as scheduled, not done. Process text only: no spec clause, vector or byte changed.

## 0.37.4 — additive

New `Envelope::try_encode()` in `conformance/src/announce.rs`: the checked producer path. It returns `EncodeError::ProfilesOverCap { got }`, `ProfilesNotAscending` or `ZeroLiveProfile` for an envelope whose profile set breaks the 16-profile cap, the ordering or the `>= 1` rule, and otherwise serializes it with `encode`. `encode` is unchanged and no wire byte moves. It backs KISS-ANNOUNCE-7.1-0003; test `conformance/tests/announce_producer_cap.rs` (`test_announce_producer_never_exceeds_profile_cap`), written red first, green with the code. Ratchet harness 566 -> 567, untested 395 -> 394; the 7.1-0003 row left `conformance/UNBACKED.tsv`; `conformance/COVERAGE_FLOOR.tsv` and `conformance/README.md` moved together.

## 0.37.3 — docs

`docs/design-fdx-phase-out.md` group B (FDX phase-out): -0007 and -0008 aligned to Fuel's shipped `check_v13_signed_stride_oob` (`fuel-ir/src/dlpack/validate.rs` at `fa883ac3f`, read by Fuel, not run) on four points (PM ruling A, 2026-12-16): unscaled byte offset, `ceil(bits/8)` byte width for sub-byte and quant operands, `ndim == 0` / null / no buffer unchecked, decline `StrideRangeOutOfBounds`. -0008 follows `check_v9_buffer_refs` (bytes, `<=`, `BufferRefOutOfRange`); -0009 is withdrawn (no alignment clause until Fuel enforces one) and -0010 is limited to bundle sub-views as Fuel's `check_v10_bundle` ships (PM ruling C, 2026-12-16), with one open question line for a pointer-pair rule and enforced 256-byte alignment. Design note only: no clause, vector or byte changes.

## 0.37.2 — ledger

R3.2 tail: the five `untested` rows in `conformance/UNBACKED.tsv` with an empty reason now have one. `tools/kiss_pairs.py` declares KISS-CONFORM-6.14-0002 and -0003 through `--emit-coverage` and the ledger records them `lint:kiss_pairs`; KISS-CONFORM-6.14-0001 and -0004 stay `untested` with the reason that field 8 (reduce) of `conformance/corpus/structure_key_vectors.json` is recorded `unauthored` debt in `conformance/UNDISCRIMINATED.tsv`, so neither is met outright; KISS-SYNTH-6.4-0001f records what was searched. Floor `conformance/COVERAGE_FLOOR.tsv` lint 44 -> 46, untested 397 -> 395, `conformance/README.md` moved with it. No spec text, wire byte or test changed. Verified: `tools/kiss_trace.py --ratchet --base-ref origin/main` at the floor, `tools/kiss_readme_coverage.py` clean, `tools/test_kiss_pairs.py` OK, `tools/kiss_pairs.py` unchanged output.

## 0.37.1 — docs

ROADMAP R3.7 (#239) status in `ROADMAP.md`: items 1-2 recorded done (#278 backing-vs-mention is already enforced by `tools/kiss_trace.py`, #187); item 3 has no decline subject; #165 clause and #155 RFC wait on CireSnave. Roadmap text only: no spec, tool or byte change. Verified with `tools/kiss_trace.py --ratchet`, `tools/kiss_readme_coverage.py`, `tools/kiss_sidecar.py --check` and `tools/kiss_ops.py`, all clean.

## 0.37.0 — **BREAKING**: a closed operand-role set, atan and cos oracle vectors (#465, #373, #511, #875)

### Added

- `conformance/src/hp/atoms.rs`: an `Atan` atom (Euler series, with a reciprocal branch for |x| > 1) and its `semantics::atan` front door. `conformance/tests/hp_err_ulps_soundness.rs` checks its `err_ulps` against a 120-digit decimal reference.
- `conformance/corpus/ops-transcendental-edges.json`: interior `cos` and `atan` oracle vectors. `conformance/tests/mint_transcendental_edges.rs` checks them against an independent decimal series (#465). Interior vectors for `erf` and `lgamma` remain open (ROADMAP R3.5).
- KISS-OPS-6.11-0030: the operand-role set is closed, `data`, `cond`, `index`, `address` (#875). A survey of kiss-ref, Unpopped, Fuel and Baracuda found no role string outside it.
- `spec/conform.md`: an informative note after KISS-CONFORM-6.5-0002 saying disjoint manifests are necessary but not sufficient for independence of derivation (#511).

### Changed

- **Breaking:** the Grammar encoder and decoder decline a role token outside the closed set (`Decline::BadRoleToken`, `DecodeDecline::BadRoleToken`), and decline a role with a non-token dtype (`BadRoleDtype`, #373). KISS-GRAMMAR-6.6-0005 and the Grammar §6.1 prose cite KISS-OPS 6.11-0030.

## 0.36.2 — region oracle vectors; a moved NaN under a ULP class (#352)

### Added

- KISS-CONFORM-6.5-0018: a second bundle schema, `kiss-oracle-region-vectors-v1.json`, for a vector whose output is produced by more than one op. `kiss-oracle-vectors-v1.json` and its rows are unchanged, and a v1 reader declines the new schema.
- `conformance/corpus/region-select-exp-nan.json`: `select(c, exp(x), a)` at f32, with moved and computed NaN rows under class `ULP`.
- `compare_fused_reduced_f32` classifies a fold together with its epilogue (KISS-OPS-6.16-0011, #438).
- `compare_output` applies §6.8-0008 precedence and then the §6.8-0010 per-row NaN refinement; `region_vectors::load` reads the new bundle.

## 0.36.1 — lint: the forbidden `Normalizes:` form is rejected (#307)

### Changed

- `tools/kiss_comparators.py` rejects a dimension of KISS-CONFORM-6.8-0012's admissibility declaration that states neither a token group nor "absent from the compared value entirely", and a declaration that no longer says it of the computation. The clause's informative note says so. No clause, code or wire bytes change.
- KISS-OPS-6.17-0009: a `sum` reference-value evaluator (`conformance/src/reduction_reference.rs`) and its test back the reference-value half of the clause; coverage harness 560 to 561.
- KISS-CONTRACT-6.5-0008: `parse_count_unit` (`conformance/src/contract.rs`), checked by `parse_interface_block`, declines any `count_unit` other than `elements` or `vectors_x<w>` with `w` at least 1 in canonical decimal; coverage harness 561 to 562.

## 0.36.0 — union batch 4: dtypes `i2` and `u2` (CireSnave board 637)

### Breaking

- **Two dtype tokens, closed set 36 to 38 (34 usable, 4 reserved):** `i2` (range [-2, 1]) and `u2` (range [0, 3]), four per byte, element 0 in the two low bits (KISS-CLASSIFY-6.1-0023). Appended last: no earlier ordinal and no existing key byte moves; `sk8` stays. Names only: no 2-bit matrix operation is added. Source: NVIDIA/cutlass `integer_subbyte.h` and `subbyte_reference.h` at `4c307811`; the packing order has that one source.

## 0.35.1 — the affected set is built from emit and parse (#484)

### Changed

- `CONTRIBUTING.md`: the affected set of a normative change is built from what each party's code emits or parses, measured, not from its name or a clause number. Docs only: no spec text, code or bytes change.

## 0.35.0 — union batch 3: dtype `f8ue5m3` (CireSnave board 501 "A")

### Breaking

- **One dtype token, closed set 35 to 36 (32 usable, 4 reserved):** `f8ue5m3` (KISS-CLASSIFY-6.1-0022), the unsigned FP8 E5M3 scale: exponent 5, mantissa 3, bias 15, no infinity, single NaN `0xFF`, range [0, 114688]. A scale type, so not a valid operand-0 dtype (6.6-0021). Appended last: no earlier ordinal and no existing key byte moves; `sk8` stays. Source: NVIDIA/cutlass `float8.h` `float_ue5m3_t` at `4c307811`; the bias has that one source.

### Fixed

- Earlier text said CUTLASS has no UE5M3 (KISS-CLASSIFY-6.1-0020 provenance, the union batch 2 list, the dtype audit). That was wrong: `float_ue5m3_t` is in `float8.h` at `5c179ede`, the commit 6.1-0020 cites.

## 0.34.1 — two more untested clauses backed

### Coverage

- Behavioural tests for KISS-OPS-6.13-0004 (declared attributes and the `reduce_var` value rules) and 6.17-0008 (the float accumulator rule of `matmul` only). Per-conjunct rows list what stays uncited (#400).

## 0.34.0 — the variance of an empty reduction is NaN

### Breaking

- KISS-OPS-6.13-0004 and 6.11-0027: `reduce_var` over an empty reduction (`reduced_count = 0`) is NaN with or without `bessel_correction`, so `reduce_std` is NaN too. With the correction the formula previously gave `-0`.

### Coverage

- Behavioural tests for KISS-OPS-6.11-0009 (`gather` only), 6.12-0002, 6.12-0003 (`ln2`, `sqrt2` and `pi/2` only) and 6.17-0006, whose ledger notes said `conformance/` had no subject to run. Per-conjunct rows list what stays uncited (#400).

## 0.33.0 — complex division: the sign of a zero in the denominator counts

### Breaking

- KISS-OPS-6.18-0006 now follows the Annex G sample method. `(a, b)` with a non-NaN lane over `(±0, ±0)` is `copysign(∞, c)·a + i·copysign(∞, c)·b` (it was `copysign(∞, a) + i·copysign(∞, b)`, for a nonzero finite numerator only; an infinite one gave NaN in both lanes): `(2+3i)/(-0+0i)` is now `-∞ - ∞i`, and a zero numerator lane is now NaN, not an infinity.
- A finite numerator over a complex-infinity denominator now has pinned zero signs, `(+0)·(a·c₁ + b·d₁) + i·(+0)·(b·c₁ − a·d₁)`; a lane whose sum overflows is NaN. The reference took the signs from the numerator alone.

## 0.32.0 — seven withdrawn credits repaid with behavioural tests (#458)

### Breaking

- New public variant `RecordDecline::DeterminismClassMismatch`: `check_record_consistency` now declines a record whose Capabilities and Guarantees `determinism_class` differ, as KISS-CONTRACT-6.7-0004 already required.
- `parse_capabilities_block` now declines a `determinism_class` outside the three canonical tokens (`BadFieldValue`).
- `parse_guarantees_block` now declines a `math_fidelity` that `parse_math_fidelity` rejects (`BadFieldValue`), as KISS-CONTRACT-6.8-0004 and -0004a already required.

### Other

- `test_contract_capabilities_determinism_from_ops` now tests KISS-CONTRACT-6.7-0004 against the reader; harness coverage 548 -> 549. `test_contract_math_fidelity_imported` does the same for KISS-CONTRACT-6.8-0004: 549 -> 550.
- New `tests/contract_section_behaviour.rs`: KISS-CONTRACT-6.3-0001, -6.4-0001, -6.6-0001, -6.8-0006 and -6.8-0007 are tested against the reference reader and writer; harness coverage 543 -> 548. No spec or byte change.
- The reference reader `parse_guarantees_block` now declines a `cost_provenance` other than `declared` or `measured` (`BadFieldValue`), as KISS-CONTRACT-6.8-0006 already required; it accepted any value before.
- New reference encoder `dtype::mx_element_encode` for the three MX element types; `test_ops_cast_odd_cases_pinned` now checks the `nan-no-nan-dst` conjunct of KISS-OPS-6.21-0004 against it (#400).
- `CONJUNCTS.tsv` lists KISS-OPS-6.20-0002 (#400); new tests cover every binary operator, positional operand references and the closed tag set. The four producer-side conjuncts stay uncited.
- New `test_ops_structural_empty_axis` backs the four empty-axis results of KISS-OPS-6.11-0018 per conjunct (#400); harness coverage 551 -> 552.
- `CONJUNCTS.tsv` lists KISS-OPS-6.11-0004, -0007, -0008 and -0025 (#400); `test_ops_reduce_keepdim_broadcast` now checks that `prefix_scan` keeps the length. The conjuncts with no runtime subject stay uncited.
- `CONJUNCTS.tsv` lists KISS-OPS-6.15-0001 (#400).
- `CONJUNCTS.tsv` lists KISS-OPS-6.13-0005 (#400); `test_ops_pow_full_domain` now checks the signed `+0` results bit-exactly, negative integer exponents, and agreement with the exp-log reference on a positive base.
- `test_ops_complex_branch_sign_exact` now checks the sign of a zero REAL component in both directions, backing the `zero-sign-re` conjunct of KISS-OPS-6.18-0017 (#400).
- New `test_ops_scatter_dest_operand` backs the dest-retention and accumulation-base conjuncts of KISS-OPS-6.11-0016 (#400); its output-shape conjunct stays uncited. Harness coverage 550 -> 551.
- `CONJUNCTS.tsv` lists KISS-OPS-6.2-0005, -6.2-0006 and -6.18-0012 (#400).
- `CONJUNCTS.tsv` lists KISS-OPS-6.18-0005 and -6.18-0006 (#400).
- The reference `semantics::cdiv` now returns a complex infinity for a complex-infinity numerator over a finite nonzero denominator, as KISS-OPS-6.18-0006 already required; it returned NaN in both lanes for, e.g., `(inf + i·inf) / 1`.
- `CONJUNCTS.tsv` lists KISS-OPS-6.15-0002, -6.18-0003, -6.18-0004 and -6.20-0004 (#400); `cadd` and `csub` are now checked for signed zero per lane.
- `CONJUNCTS.tsv` lists KISS-OPS-6.6-0004, -6.13-0007, -6.20-0003 and -6.20-0006 (#400); new assertions cover `last` on a rank-0 operand and a NaN in either `hypot` operand.
- `CONJUNCTS.tsv` lists KISS-OPS-6.7-0001, -6.10-0005 and -6.11-0005 (#400), with tests for each rounding direction on both signs, the bit-count atoms having no decomposition, every scatter combine at a runtime index and on an out-of-bounds write, and `scatter_add` decomposing to `scatter`.
- `CONJUNCTS.tsv` lists KISS-OPS-6.4-0005, -6.5-0003, -6.6-0003, -6.7-0002, -6.10-0003 and -6.11-0010 (#400); the float scatter max/min NaN test now covers both the scattered and the already-held NaN for both combines.

## 0.31.1 — document-only test credits withdrawn (#458); more per-conjunct rows (#400)

- New informative `docs/audit-458-document-bound-credits.md`: 58 of 578 test-backed clauses were `document:`, 35 of them binding an implementation.
- Those 35 are now `decredited` (note prefixed `document:`) and their tests renamed `doc_lint_*`: harness coverage 578 -> 543. A coverage correction, not a change to any obligation; no spec or byte change.
- `CONJUNCTS.tsv` lists KISS-OPS-6.11-0002, -6.21-0003 and -6.21-0004; new `structural::{scatter_i32, reduce_i32, reduce_u32}` and `Combine::class_int`.

## 0.31.0 — a closed set of op-evaluation decline codes (R1.20)

### Breaking

- New KISS-OPS §6.22 (6.22-0001..0003): a typed decline of an op evaluation or OpAttrs encoding carries one of thirteen codes (KISS#420).
- New KISS-CONFORM-6.7-0007: a negative vector for one pins a code other than `not-implemented`, and its input meets exactly one condition.
- KISS-OPS-6.19-0037: a window vector longer than `MAX_RANK` is declined `rank-exceeded`, by encoder and reader (KISS#431).

### Other

- New module `eval_decline`. No bytes, wire or corpus change.

## 0.30.1 — per-conjunct trace rows for four Ops clauses (#400)

- `CONJUNCTS.tsv` lists KISS-OPS-6.4-0001, -0003, -0004 and 6.11-0006, so a test of one half no longer reads as covering the whole clause at freeze time. 6.11-0006's integer `atomic-add` conjunct has no test yet and `--freeze-ready` reports it.
- New test `test_ops_add_sub_mul_float_ieee`: the float half of 6.4-0001 had no test citing it.
- README and ROADMAP: the corpus SHA-256 pins are checked in CI (#846).

## 0.30.0 — a bind-time decline vector carries its bound environment (R1.22)

### Breaking

- New KISS-CONFORM-6.7-0006: a decline vector for a bind-time obligation MUST carry the bound environment it is evaluated under, and a harness MUST pass it unchanged.

### Other

- New corpus file `bind_vectors.json` (11 cases) with its emitter `emit_bind_vectors`. No existing corpus byte moves.
- Wording: KISS-OPS-6.16-0006 and its restatements spell the `b1` binary-GEMM accumulator `i32`, not `s32`.

## 0.29.0 — an OpAttrs encoder declines instead of panicking (R1.20)

### Breaking

- New KISS-OPS-6.19-0050: an OpAttrs encoder that produces no blob for a request MUST answer with a typed decline, never a panic (KISS#433).
- `opattrs::{reduce_axes_reduction, reduce_axes_scan, window_param_vector, encode_reduce, encode_prefix_scan, encode_reduce_var, encode_reduction_family, encode_norm_axes, encode_iota, encode_avg_pool, encode_im2col}` return `Result<_, Decline>`.
- `opattrs::Decline` gains `Unencodable { field }`.

### Other

- No bytes, wire or corpus change.

## 0.28.0 — one canonical decimal form in a contract document; the unreachable edge-case-field condition is removed (R1.17)

### Breaking

- KISS#451: every decimal number a contract document spells (integer values, `len=<N>`, a blob's `<n>`, the `<w>` of `vectors_x<w>`) is canonical: no leading zero, no `+`, no `-0`; a reader declines any other spelling (KISS-CONTRACT-6.11-0001). `<w>` is at least `1` (KISS-CONTRACT-6.5-0008). `read_document` and the bundle framer now decline `len=042` and `len=+42`.
- This pins a spelling the Draft §6.11 left open; it is not a schema change under KISS-CONTRACT-8-0002 and `contract_version` stays `5`. No golden or corpus byte moves.

### Other

- KISS#454: KISS-CONTRACT-6.4-0004 and 6.10-0002 no longer say what an edge-case policy field must equal; no schema has such a field. The prohibition on restating the policy is unchanged.

## 0.27.0 — a decline vector is an input to reject, not an output to reproduce (R1.21)

### Breaking

- KISS-CONFORM-6.3-0010(a): `decline_vectors` no longer require a producer to reproduce them. An implementation that reads an entry's input MUST reach its pinned decline, and a producer MUST NOT emit that input (KISS#395).

### Other

- `spec/namespaces/cuda.md` names `baracuda-cuda-emit` as the emitter; it named `unpopped-cuda`, which is not on crates.io (KISS#510).
- No bytes, wire or corpus change.

## 0.26.0 — `dtype_token()` returns the §6.1 spellings (R3.19); three Ops wording defects closed (R1.18); comment hygiene (R3.12)

### Breaking

- `IntDtype::dtype_token()` returns `"i8"` for `i8` and `"i16"` for `i16`; it returned the retired names `"s8"` and `"s16"`. Code that compares or stores the old strings must change. The other six tokens are unchanged.

### Other

- KISS#402: `f8e4m3fn` has a single NaN *class* with no quiet/signaling distinction, and both `0x7F` and `0xFF` are NaN (KISS-OPS-6.16-0004, KISS-CLASSIFY-6.1-0010 and their restatements). KISS-OPS-6.16-0010's vacuity is as to quietness only.
- KISS#399: the §6.4 preamble says "float dtypes" there includes `bf16`, `f8e4m3fn` and `f8e5m2`, as KISS-OPS-6.16-0009 already assumes for `neg` and `abs`.
- KISS#436: an informative note says the §6.12 value leaves and the §6.20 `DimExpr` shape grammar are separate grammars. The leaf set is unchanged.
- KISS#147: 26 comment lines in `conformance/src` respelled from retired dtype names.
- No bytes, wire or corpus change.

## 0.25.1 — conformance: the `cast` reference classifies the union batch 1 dtypes

`cast::is_float_dtype` now includes `f128`, `f8e3m4` and `f8ue4m3`, and `cast::is_integer_dtype` includes `i128`, `u128`, `i256` and `u256`, so `check_cast` refuses a wrapping float-to-integer cast for them as KISS-OPS-6.21-0004 already requires. A test classifies every `DTYPES` token. No spec, corpus or stored byte change.

The 0.24.7 heading below was never released as a version of its own; its change shipped in 0.25.0.

## 0.25.0 — union batch 2: reserved dtype `f8e4m3b15` (board 585)

### Breaking

- The closed dtype set grows from 34 to 35 tokens (KISS-CLASSIFY-6.1-0021). A reader of this version MUST recognize `f8e4m3b15` and typed-decline it as reserved, not as unknown. Code that matches `DTYPES` or `RESERVED_DTYPES` by array length no longer compiles; the `target_dtype` ordinal range of `cast` grows to 35.
- No existing token's bytes move and `structure_key` stays `sk8` (6.7-0007, 8-0003). The batch notice on board 585 said `sk8` -> `sk9`; that was wrong.

## 0.24.7 — spec: §6.18 states the `cmul` recovery trigger as KISS's own condition; no behaviour change

KISS-OPS-6.18-0005, the §4 Annex G reference entry and the `cmul` doc comment in `semantics.rs` no longer call the recovery trigger "verbatim": no source for that claim is on record. The condition is unchanged and the Annex G citation stays. No bytes, test or corpus change.

## 0.24.6 — ci: cargo-deny-action 2.1.4

CI only: `EmbarkStudios/cargo-deny-action` 2.1.3 -> 2.1.4 in `.github/workflows/conformance.yml` (dependabot, KISS#854). No spec, corpus or crate change; verified by the PR's cargo-deny check passing on the new pin.

## 0.24.5 — spec: matmul addend input (KISS-OPS-6.13-0012, Draft); no bytes

New clause KISS-OPS-6.13-0012 in `spec/ops.md`: a `matmul` MAY carry one addend as `input(2)`, a dense row-major `[M,N]` tensor added after the K-sum in the accumulator's type; the reference decomposition then ends `add(reduce(sum...), input(2))`. No `alpha`/`beta` field, no role hint, no structure-key change; a two-input `matmul` is unchanged. Draft, not Breaking, no stored byte moves (CireSnave 2026-11-27, board 521 "B"). The `matmul` row of the 6.13 table, the sidecar entry and the clause-test row follow. Test: `conformance/tests/matmul_addend_input.rs` (`test_ops_matmul_addend_input`), written red first (failed on e2d7ef95 with "KISS-OPS-6.13-0012 is in spec/ops.md"), green with the clause. Ratchet harness 570 -> 571, lint 44, untested 381 (floor and README figures moved together). Also `docs/options-vulkan-coopmat-scope-and-subgroup-size.md` (options note, nothing decided): cooperative-matrix scope and subgroup range gaps in the Vulkan vocabulary. Also `spec/namespaces/vulkan.md` V-18 (Draft, PM ruling 2026-11-27, Q1 = C, Q2 = B, no bytes): a `cm-` tuple names a Subgroup-scope shape, other scopes are omitted whole and reported in `unnamed_types` as `vulkan:scope:<n>`, the subgroup range is a kernel internal. Tests `test_vulkan_cm_subgroup_scope` (red first, failed with "V-18 ... is in spec/namespaces/vulkan.md") and `test_vulkan_cm_tokens_bytes_unchanged` (golden: all 8 existing `vulkan:` tokens of the corpus and the Classify annex and the tuple/subgroup grammar are byte-identical to e2d7ef95).

## 0.24.4 — spec: sign-of-zero exception (6.0-0002), out-of-range index delivery and skip rule (6.11-0004/-0005); no bytes

Two PM-ruled semantics edits to `spec/ops.md`, no stored byte moves. KISS-OPS-6.0-0002 gains an exception: a float `max`/`min` reduce or scan returning a zero from folded +0.0 and -0.0 yields a zero, value-equal (byte-equality not promised), matching `canon_signed_zero` in `conformance/src/structural.rs`. KISS-OPS-6.11-0004 pins the outcome of a read decline (delivered before the result can be consumed; flag, pre-validation or op-not-offered all conformant; the declined lane's value unspecified, never a fault) and 6.11-0005 states that every `scatter`-decomposed write op (`scatter_add`, a later `index_add`) skips an out-of-range write. Decision notes: `docs/options-reduce-max-min-signed-zero.md`, `docs/options-oob-index-gaps.md`. No new clause id, codec field, token or corpus vector. Records board 521 "B" (KISS 771 Q3: the contraction addend is an ordinary [M,N] input, nothing added to the key, no bytes) in `docs/options-771-contraction-precision-and-accumulate-into-c.md` and `docs/options-ru2-contraction-generalisation.md`, with proposed (not yet spec) clause text.

## 0.24.3 — docs: union batch 2 is empty (no byte moves)

`docs/union-batch-2-list.md` records that batch 2 has no candidate: `f8ue5m3` has no primary-source bias and no consumer row, the `c` role hint waits on board 521, batch roles are already covered by KISS-CLASSIFY-6.6-0023, the scale-factor output is later, Slang is ruled with no bytes. `i2`/`u2` and `mxint8` are considered and not proposed (decline rows only). Informative; nothing is minted and no stored byte moves.

No batch 2: asks read, nothing byte-altering listable; c role hint = board 521.

## 0.24.2 — dtype audit s5/s6, #847 advisory fixes, CodeRipper 0.48.1 pin (no byte moves)

`docs/dtype-completeness-audit.md` reads PTX ISA 9.5 (no `.s128`/`.u128`; `.b128` is bits only), PTX Tables 52 and 53 and CUTLASS `mma_sm100_desc` type codes (the `f4e2m1` descriptor code is 5 under `.kind::mxf8f6f4` and 1 under `.kind::mxf4`, so a descriptor code is not a dtype token), and is updated for kiss-conformance 0.24.0: the seven tokens `f128`, `i128`, `u128`, `i256`, `u256`, `f8e3m4` and `f8ue4m3` close the audit's wide-integer and `ue4m3` gaps; `ue5m3` stays a gap. `conformance/src/dtype.rs` and `conformance/tests/dtype_layout.rs` carry the #847 advisory fixes L2 to L5, N2 and N3 (decode range assert, `lsb_unpack` panic doc, f6 sign tests, ROADMAP grep). `.github/workflows/conformance.yml` pins CodeRipper's `portfolio.yml` to `467fd259` (CodeRipper 0.48.1) in its own commit. Verified: `cargo test` in `conformance/`, `tools/kiss_trace.py --ratchet`, `tools/kiss_readme_coverage.py`.

## 0.24.1 — docs: options note for Slang precision and NaN-mode (union batch 2, RULED by the PM; no byte moves)

`docs/options-slang-precision-nan-mode.md` is an informative options note for Unpopped's Slang rows 50 and 52, moved out of union batch 1. It reads shader-slang/slang at `0e393b37` (`docs/command-line-slangc-reference.md` lines 513 to 543 and 1260 to 1276, `include/slang.h` lines 833 to 848 and 4540 to 4547): Slang's modes are per target, NaN/Inf/denormal behaviour sits inside `precise`, and no rounding or NaN switch was found. The PM ruled on 2026-11-26: modes are a contract guarantee with `<mp>` unchanged (A now), per-op `{round, ftz, approx}` later only if a consumer asks (D), options B and C not taken, and no NaN-mode coordinate. No normative text and no stored byte changes. Open fact, not needed for the ruling: whether any Slang target honours `-fp-mode` or `-denorm-mode-*` per entry point.

## 0.24.0 — **BREAKING**: union batch 1, seven new dtype tokens and the K role set (CireSnave board 501 "A", board 515)

CireSnave, board 501 (2026-11-26, verbatim): *"501: A"* (a standing OK for UNION changes only: one batch at a time, listed beforehand, reported afterwards; `CIRESNAVE-EXPECTATIONS.md` 6.35). Board 515 (the list of this batch with its veto window), verbatim: *"515: Batch 1 is fine.  I will not be vetoing it.  It can be removed from my decisions file."* The schema label does not change: `sk8` stays (the precedent is 68dc233, which added three tokens additively with no `sk` bump), no existing token's bytes move, and the three earlier accumulator ordinals are untouched because the new tokens are appended after `f6e3m2`.

**What changes.**
- **Seven dtype tokens, closed set 27 to 34 (31 usable, 3 reserved):** `f128` (IEEE-754 binary128, 6.1-0018), `i128`, `u128`, `i256`, `u256` (6.1-0017), `f8e3m4` (IEEE-style FP8 E3M4, bias 3, infinity and NaN, 6.1-0019; taken from LLVM `APFloat` `semFloat8E3M4` and ml_dtypes, which agree; **Mojo's own docstring says finite-only (no infinity) and disagrees**, so a Mojo reader following its docstring reads `0x70` as NaN where this release says infinity; the finite-only variant and the MLSys 2024 E3M4 are not adopted, being byte-incompatible) and `f8ue4m3` (the unsigned NVFP4 scale, bias 7, no infinity, NaN `0x7F`, range `[0, 448]`, a scale type like `f8e8m0`, 6.1-0020, sourced to NVIDIA/cutlass `5c179ede` `float8.h` and `exmy_base.h` by line). Appended in this order after `f6e3m2`, so the 1-based §6.1 ordinals 28 to 34 are new and ordinals 1 to 27 are unchanged. The OpAttrs `target_dtype` field therefore accepts the values 28 to 34 and `accumulator` the float ones among them (28, 33, 34); both declined them before: `opattrs_field_types.json` moves. None of the seven is reserved. UE5M3 (PTX Table 53, not in CUTLASS) is NOT in this batch.
- **K is a role set (6.6-0023a):** `ContractionRoles` gains `k_more` (further K axes); the K size class and divisibility come from the product of every declared K extent. A cell with one K axis derives the bytes it always did; a cell that could not be declared (two or more K axes) now derives. Malformed further axes decline `ContractionAxisInvalid`.
- **Not in this batch (board 515):** the Slang precision and NaN-mode item moves to batch 2 as an options note first; a derived major-ness pair (no, until a collision is named); a compute-dtype hint (as 771 Q3 is ruled); a scale-factor output (later).

**Breaking, per consumer** (consumer facts are from each consumer's own report where one exists; the rest are UNVERIFIED by this lane and named as such).
- **unpopped:** `ElementKind` is not `non_exhaustive`, so seven new variants break every external exhaustive match; new rows plus codec vectors come from this release (`corpus/dtype_manifest.json`, the vectors named `union_*`). `ContractionAxes` roles and `ContractionKey { k, batch }` keep their shape; K sets are expressed by declaring more `ContractedK` axes.
- **fuel:** `element_kind_to_dtype` must map the seven rows or decline them by name.
- **baracuda-cuda-emit / -parse, vulkane-*, bonefish, fishstringer / slang-emit, rockfish (UNVERIFIED):** they break only if they match exhaustively on unpopped `ElementKind` or on KISS dtype tokens; an unknown token is a decline by name. Each must decline the seven until it lowers them.
- **kiss-ref (this lane's `kiss-ref-core`):** the closed set and codec gain the seven tokens to keep byte-match against `dtype_manifest.json` and `structure_key_vectors.json`.
- **fireline (UNVERIFIED):** reads tokens only if it validates dtype spellings; recheck its closed list.
- **Rust API of this crate:** `ContractionRoles` gains a field (`k_more`), so struct-literal constructions break; `structure_key::DTYPES` is `[&str; 34]`, `SCALE_DTYPES` is `[&str; 3]`, and `structure_key::UNION_BATCH1_DTYPES`, `dtype::{wide_int_bounds, f128_class, f8e3m4_decode, ue4m3_decode}` are new.

**Corpora regenerated** (`emit_*`; pins recomputed by `tools/kiss_corpus_pins.py --write`): `dtype_manifest.json` (34 rows), `structure_key_vectors.json` (recognition set 34, usable 31), `structure_key_derivation_vectors.json` (13 new vectors, every contraction cell now spells `k_more`), `opattrs_field_types.json` (dtype ordinal ranges 34). Every new token has format vectors with provenance in `tests/classify_union_tokens.rs`.

## 0.23.3 — conformance: f4e2m1/f6 library codec, RU.1 and RU.2 roadmap rows (Unpopped's IR-union asks)

`conformance/src/dtype.rs` gains the MX element codec (`lsb_pack`, `lsb_unpack`, `f4e2m1_pack`, `f6_pack`, `mx_element_decode`, `f4e2m1_decode`, `f6e2m3_decode`, `f6e3m2_decode`) so an implementation can be differenced against the packing that KISS-CLASSIFY-6.1-0014/-0015 pin; `conformance/tests/dtype_layout.rs` carries `test_dtype_codec_mx_elements_round_trip` (mutation-checked). The packing is checked against a second source, NVIDIA/cutlass `include/cutlass/subbyte_reference.h`, and agrees. `ROADMAP.md` gains section RU (RU.1 element and numerics tokens, RU.2 Contraction schema and `StructureKey`) from Unpopped's `docs/ir-union-asks.md`, each row marking what is byte-altering and waits on a ruling; finding recorded: the NVFP4 scale (unsigned UE4M3, per 16 elements) has no token. `docs/options-ru2-contraction-generalisation.md` is the RU.2 options note, measured with the reference deriver (a 2x3, a 3x2 and a 1x6 batch derive the same token; a column-major operand is already distinct in the key). No spec text and no wire byte changes; no token minted.

## 0.23.2 — tools: the corpus sha256 pins are recorded and checked (ROADMAP R5.21)

`conformance/corpus/PROVENANCE.md`, `REUSE.toml` and `tools/kiss_spdx.py` said the corpus JSON is sha256-pinned, but no tool or CI step computed or compared a hash. `conformance/corpus/PINS.sha256` now holds one pin per corpus file (31), and `tools/kiss_corpus_pins.py` fails on a changed, an unpinned or a missing file (`--write` re-pins after a deliberate regeneration; a hash folds CRLF to LF so a CRLF checkout is not a difference). `tools/test_kiss_corpus_pins.py` seeds each of the three differences and a malformed pin line, and runs the live corpus; both run in the `traceability` workflow beside the sidecar check. A regeneration PR now moves its pins in the same diff, so a silent corpus change shows in review. No spec or wire text changes.

## 0.23.1 — CI pins: portfolio.yml and cargo-deny-action

`.github/workflows/conformance.yml`: the CodeRipper `portfolio.yml` pin moves from `c72a6e03` to `dc45e3632ab9f471292458e5ccba5f375084a70a` (installs CodeRipper 0.47.15; coderipper main is 0.47.21), and `EmbarkStudios/cargo-deny-action` moves from 2.1.1 to 2.1.3 (`17aeb3c839e42274e2b8adf721c8c65edfdc74dd`, folded from dependabot #844). No spec, corpus or wire change; no #843 follow-ups owed.

## 0.23.0 — **BREAKING**: board 476, KISS-Kernel is dissolved; Contract `contract_version` 5 (Dispatch loses two fields, two optional fields added); Announce device record gains `cooperative_launch`; op_facts schema v2

CireSnave's 2026-11-21 rulings on boards 475 and 476 ("476: Go with your recommendations for the rest."; "Rather than making the two internal fields optional, remove them. KISS should provide no way to enforce anything on the internals of a kernel."). **KISS-Kernel is deleted**: `spec/kernel.md`, its sidecar, `tools/kiss_kernel_refs.py` with its test, and `conformance/tests/kernel_refs.rs`; KISS-KERNEL-6.1-0001 and KISS-KERNEL-8-0001 are retired and their IDs are never reused. The "Kernel-governed" tags and the 6.22 table leave KISS-Ops (the scatter atomic order and reach are no longer stated anywhere in KISS; Ops keeps only the pinned results), the umbrella and README lose the KISS-Kernel row, and the three board 450/459 working documents are marked superseded. `conformance/corpus/op_facts.json` is now schema `kiss-op-facts-v2` with the `kernel_rules` field removed (a reader that hard-rejects `kiss-op-facts-v1` must accept v2). **Contract, `contract_version` 4 to 5** (KISS-CONTRACT-6.1-0008, 8-0002): the Dispatch section declares exactly `{invocation_domain, workgroup_sizing, count_to_grid}` or the geometry-agnostic sentinel; `thread_mapping`, `addressing_rule` and the grid-stride-only rule are removed, so KISS-CONTRACT-6.6-0004 and 6.6-0008 are retired (IDs burned, tests `test_contract_thread_and_addressing` and `test_contract_reserved_tile_mapping` removed). Added: optional Capabilities field `requires_co_resident_launch` (6.7-0007, pinned after `cost`, `true` or `false`, absent is `false`), optional Guarantees field `entry_exit_visibility` (6.8-0014, pinned after `cost_provenance`, `caller-ordered` or `visible-at-exit`, absent is `caller-ordered`, token spelling is the spec author's, CireSnave has not seen it), and a short visibility table with one clause (6.5-0020). No read/write footprint field was added (CireSnave: no). **Announce** (KISS-ANNOUNCE-6.6-0012): every device record gains a trailing u8 `cooperative_launch` (1 offered, 0 not), so every `DVRS` body changes. The kiss_trace ratchet gains `base_proven_map_from_ref` so retiring a proven clause is a recorded move, not a regression. Corpora `contract_vectors.json` and `announce_vectors.json` are regenerated. The two scope and placement notes (boards 474 and 475) are folded in. Caveat: the control rules (barrier, total integer division, atomic old value) exist in no audited spec, so the audit of other specs had no in-spec positive control.

## 0.22.0 — **BREAKING**: board 481, KISS-Ops and KISS-Emit state outcomes, not the means (a conforming kernel may now do more)

CireSnave's 2026-11-21 rulings A1-A7 and C2, applied in `spec/ops.md` and `spec/emit.md`. A1: KISS-OPS-6.5-0004 (no mask-multiply rewrite of `select`) is removed and its ID is burned, with `test_ops_select_no_mask_multiply`; the raw-bit result stays pinned by KISS-OPS-6.5-0002. A2: KISS-OPS-6.10-0006 drops the truncate-or-direct-load menu and keeps the truncated result and independence from DAG sharing. A3: KISS-OPS-6.13-0004 drops the two-pass/Welford algorithm and keeps `reduce_var >= +0` and no NaN in `reduce_std` through cancellation. A4: KISS-OPS-6.18-0006 drops the ban on routing `cdiv` through real `div` and keeps the Annex G results and the pinned infinity signs. A5: KISS-OPS-6.18-0012 drops the composition of governed `clog`/`cmul`/`cexp` and keeps the principal value, `cpow(z, 0) = 1 + 0i` and the three zero-base results. A6: KISS-OPS-6.18-0015 binds the component dtype only for exact-byte complex ops; a ULP/tolerance op is bound by its declared tolerance. A7: KISS-OPS-6.21-0002 drops the intermediate-dtype sentence and keeps single rounding of the exact source value. C2: KISS-EMIT-6.4-0001, -0002 and -0003 drop the neutral-driver-MUST-NOT halves; the emitter-must-supply placement (C1) stays. The mask-multiply test and the "mandated polynomial" assertion of `test_emit_transcendental_spelling_emitter_supplied` are removed; every outcome test is unchanged. D1 (PM approved the three rewrites as proposed): KISS-SYNTH-6.1-0004a now says a request whose declared length exceeds the remaining input draws a typed decline and no other effect; KISS-SYNTH-6.6-0001b says a provider's response depends only on the bytes the framing declares; KISS-SYNTH-6.3-0002 drops the word "build" (6.3-0003 and `test_synth_build_on_miss_is_jit` unchanged); the tests are kept. B1: KISS-CONTRACT-6.8-0012 drops the calibration-record requirement (method, corpus, margin of at least 1) and `KISS-OPS-6.11-0024`'s pointer to it; the declared ULP-of-A band, `k` declared per kernel, the absolute band and the exact-equality zero band stand, and a kernel may now declare `k` without a record. K3 is not adopted; its measurement is an addendum to `docs/options-r1-16-reassociation-band.md`. Ambiguity: the ruling said to remove the "3rd sentence" of KISS-OPS-6.18-0006; by count the means sentence (no routing through real `div`) is the 2nd, and that is the one removed, its pinned-infinity-sign outcome kept. Not touched: D2, D3, board 476.

## 0.21.0 — **BREAKING**: vulkan vocabulary 8 names the four OCP Microscaling component types

Added `conformance/deny.toml` (copied from fishstringer; `all-features = true`) and a `cargo-deny` job in `.github/workflows/conformance.yml` (pm-kernels TASK). `cargo deny --manifest-path conformance/Cargo.toml check` run locally at origin/main 4ac8803: advisories ok, bans ok, licenses ok, sources ok (license-not-encountered warnings only). `ROADMAP.md` R3.17: the `[wait: sk7 batch close]` marker became `[go]` and the target `sk8` (the batch closed; sk8 shipped in 0.18.0, #822), noting the sizing predates sk8. `conformance/tests/contract_golden.rs`: the `serialize_op_dag` example now uses a real gather's attributes (`axis=0, oob_policy=clamp, index_operand=1, index_dtype=i32`) instead of `axis=k, oob=clamp`, which KISS-Ops does not have (the defect fixed in the Appendix C lines by #835); the serializer renders attributes as given, so no byte moves; `cargo test --test contract_golden` 7 passed. `docs/dtype-completeness-audit.md`: the Vulkan "after 348" row was wrong (vulkane, vk.xml parse at header 368: `VK_EXT_shader_ocp_microscaling_types` adds four tokens the namespace does not name, plus `MXINT8_EXT`, a new naming-list item 8); CUDA rows annotated with unpopped's recall (not read from the PTX ISA). SYCL rows (2.4) annotated with bonefish's grep of the oneAPI 2026.1 headers: half complex `ext::oneapi::experimental::complex<sycl::half>` exists (the `c32` gap recurs); Intel FP8 and 4-bit int not found there. OpenCL rows (2.5) annotated with openclownfish's 3-device check: no `bfloat16` type exists in the headers read or on any device. HIP rows (2.3) annotated with rockfish's check of the vendored ROCm 7.2.4 `hipDataType` enum: `bool` is not a HIP data type, `HIP_R_8F_UE8M0` was missing, and the complex family is wider than `c64`/`c128` (a GAP candidate needing a ruling); no hardware checked. No spec, corpus or wire byte moves.

Vocabulary version 7 to 8 in `spec/namespaces/vulkan.md` (V-17): `f8e8m0`, `f6e2m3`, `f6e3m2` and `f4e2m1` now spell the `VK_EXT_shader_ocp_microscaling_types` component types (registry extension 673, `VK_HEADER_VERSION` 368) in a `cm-` tuple. A device that reports a tuple using one of them gains it in its `vulkan:` token (version 7 omitted it whole under V-7), so cached version 7 tokens for such devices stop matching; the asserted version (KISS-CLASSIFY-6.8-0009) attributes it. `VK_COMPONENT_TYPE_MXINT8_EXT` stays unnamed (no KISS dtype; a GAP row in `docs/dtype-completeness-audit.md`). `conformance/corpus/structure_key_vectors.json`, `conformance/src/reference_vectors.rs` and `conformance/tests/classify_unnamed_types.rs` move to 8. Scheduled on the pm-kernels ruling of 2026-11-19 (vulkane-kernel-emit-8b-2); the `<arith>` field is unchanged. Also corrects stale schema-version text: `spec/classify.md` KISS-CLASSIFY-6.6-0004, its 6.6 field table and the section 8 introduction said 5 (and a test comment said 4) while KISS-CLASSIFY-6.4-0003 and the `test_classify_structure_key_field_layout` assertions say 8 (sk8); no token byte moves. Adds `docs/options-r26-linalg-factorization.md` (ROADMAP R2.6 options note, informative: no clause, nothing built; Fuel confirmed no consumer).

## 0.20.0 — **BREAKING**: new sub-standard KISS-Kernel (skeleton); `kernel_rules` added to `conformance/corpus/op_facts.json`

Board 450 (CireSnave, 2026-11-16: "A...but only as long as the necessary references are kept in place so readers know when recommendations are available") created KISS-Kernel, the kernel-body sub-standard. This is the skeleton and the references; **no barrier, atomic, fence, collective or race rule is stated**, because the six choices that gate them are board 459 (`docs/kernel-body-eleven-choices.md` records all eleven).

Added: `spec/kernel.md` (front-matter, informative sections, a reserved section map, KISS-KERNEL-6.1-0001 and the freeze gate KISS-KERNEL-8-0001) and `spec/sidecar/kernel.json`; umbrella section 2.1 paragraph and two STRUCTURAL edge rows (Classify and Ops to Kernel), counts nine to ten; the KISS-Ops "Downstream edges" row and a new section 6.22 "Kernel-governed ops" table (`scatter`, `scatter_add`), with a `*Kernel-governed:*` pointer appended to KISS-OPS-6.11-0006, -0010 and -0024 (no clause's obligation changes); the tool lists (`kiss_trace`, `kiss_freeze_gate`, `kiss_scoped_cites`, `kiss_tables`, `kiss_uncited`, `kiss_bundle`); and `tools/kiss_kernel_refs.py` (a lint: a governed op with no pointer, a pointer with no table row, or a table row naming a section absent from kernel.md fails it) with `tools/test_kiss_kernel_refs.py` (six mutation tests), and `conformance/tests/kernel_refs.rs` (the same check, independently, Proven by mutation).

Bytes: `conformance/corpus/op_facts.json` gains one `kernel_rules` line per op (the sections that govern it; `[]` for the other 126) and a `fact_clauses` entry; `schema` stays `kiss-op-facts-v1` (additive; the Rust reader looks fields up by key). No digest, manifest, golden, wire or `structure_key` byte moves. Coverage floor: harness 564 to 565, proven 25 to 26. KISS-Conform's own text still says "eight other sub-standards"; its coverage set is not extended to KISS-Kernel until a rule section is published (KISS-KERNEL section 9).

Ratchet: the floor moved harness 564 to 565 and proven 25 to 26 (lint 44 and untested 381 unchanged). Up is the improvement: one more clause is backed by executable code (KISS-KERNEL-6.1-0001) and one more is Proven by a demonstrated mutation; the untested count did not rise (KISS-KERNEL-8-0001 is `attested`, like KISS-ANNOUNCE-8-0004). `kiss_trace.py --ratchet --base-ref origin/main` reported the floor as stale (coverage improved past it) and passes at the new floor. Each of KISS-OPS-6.11-0006, -0010 and -0024 carries a Draft-change note for its pointer sentence. KISS-Conform's coverage of KISS-Kernel is deferred (ROADMAP R5.23).

Also `docs/kernel-body-eleven-choices.md`, an informative decision draft recording the eleven kernel-body choices (board 417 and 450 close 9, 11 and the exclusion half of 1; KISS-OPS-6.4-0002 and 6.10-0004 close 3; the PM ruled 7 and 10; 1, 2, 4, 5, 6 and 8 are board 459). It states no clause text and moves no existing byte.

Also folds dependabot #680: `actions/setup-python` 7.0.0 to 7.1.0 (`6d4fd22b20465ccc0f7354476588e8df7c9ca0e0`) in `.github/workflows/conformance.yml` and `traceability.yml`; #680 is closed with a pointer here.

## 0.19.2 — **Added**: `conformance/corpus/opattrs_field_types.json`, the per-field type table of every OpAttrs field

FireLine's second reader of `op_identity` (Contract 6.11-0009) could decide the structure of a line but not `op-identity-bad-value`, because no corpus JSON said whether a `u8` field is a flag, an enum, a count or a dtype, what its vocabulary is, or its range. `conformance/corpus/opattrs_field_types.json` (schema `kiss-opattrs-field-types-v1`, generated by `cargo run --bin emit_opattrs_field_types` from `spec/ops.md` 6.19.2 and 6.19.3) carries per op and field: `kind` (flag, enum, count, dtype, accumulator-dtype, axis-set, vector), the enum `vocab`, the dtype `accepts` list (the float-only accumulator rule and the `matmul` integer accumulators already applied), and the range rule (axis below MAX_RANK = 8, `index_operand` below 16, `prefix_scan` exactly one axis). It is a new file: no existing corpus byte, wire byte, golden or digest moves. The generator asks the reference reader about every stated fact (every vocab token, every dtype, the flag and count spellings, each axis-set bound) and fails the build on any disagreement; that discipline fired on the first run (`gather.axis` is not 0..=255). `test_opattrs_field_types_table_is_fresh_and_complete` binds the committed file to the generator.

Also rewrites `HANDOFF.md` for the 0.19.1 state (current state, not a log; the day's one PR carries it, per the PM).

## 0.19.1 — corpus fix: the ndx positive vector's index operand is u32, not f32

`cell_class_ndx_index_role_declared` in `conformance/corpus/structure_key_vectors.json` spelled its index operand as `f32`, outside the legal index dtypes `{u32, i32, i64}` of KISS-OPS-6.11-0009 (reported by Fuel's sk8 deriver, fuel#683). The class `ndx` comes from the declared index role, so the token's class is unchanged; only the middle operand's dtype sub-key changes: `co/00/v4/d16/f/f32` to `co/00/v4/d16/f/u32`, and the vector note says so. Regenerated with `emit_structure_key_vectors` (diff is exactly that vector); the §6.5-0015 worked example in `spec/classify.md` carries the same token and is corrected with it. `u32` now appears in a positive vector, so the pinned "usable dtypes appearing anywhere" count in `conformance/tests/structure_key_vectors.rs` moves 12 to 13 (coverage improved, as the guard asks). `conformance/corpus/structure_key_derivation_vectors.json` already used `u32` for this case. Consumers that vendor the corpus (Fuel, Fireline, Baracuda) re-vendor; a deriver that hard-codes this token must change its expected string.

## 0.19.0 — **BREAKING** (namespace `vulkan:` vocabulary 6 -> 7): `<arith>` names `a64`, `af32`, `af64`

`spec/namespaces/vulkan.md` (maintainer-owned annex, KISS-CLASSIFY-6.8-0004) moves to vocabulary version 7 as the maintainer (vulkane) proposed it: three `<arith>` atomics names (`a64` = 64-bit integer atomics on buffer AND shared memory, `af32`/`af64` = buffer atomic float add), new V-16 forbidding inference between them and `i64`/`f64`, a section-4 baseline row and version-7 paragraph. All three feature bits predate the baseline (`VK_HEADER_VERSION` 348), so the section-4 rule bumps the version as written. A device that has 64-bit atomics changes token (`arith-dot8-f16` becomes `arith-a64-dot8-f16`). `conformance/src/reference_vectors.rs` `NAMESPACE_VOCAB_VERSIONS` and the `namespace_vocabulary_versions` stamp in `conformance/corpus/structure_key_vectors.json` move 6 to 7 (one line; arity stays 5); `conformance/tests/classify_unnamed_types.rs` follows. Verified: `cargo test` in `conformance/` has no failing result line; the ratchet floor does not move (561/44/384, proven 24). Sample tokens and the `arith` alphabet of the namespace manifest are regenerated by vulkane after this lands.

## 0.18.12 — docs: options note for board 449 (the outside-view metrics a kernel passes across the seam)

Added `docs/options-outside-view-metrics.md`: after CireSnave's board 449 ruling (outside-view metrics, not kernel internals; the flops/bytes class-and-terms form is withdrawn), what the Contract already carries for accuracy, precision, reproducibility, speed and memory with the clause that defines each, what is missing (only speed has a provenance tag; no unit on cost; no declared workspace size; the tier field layout is unpinned), and per metric one candidate form with options A/B/C, the byte effect and a recommendation, merging Fuel's and FireLine's consumer answers. Docs only; nothing is built and the golden `cost = 1` is unchanged.

## 0.18.11 — spec+conformance: op_identity text spelling pinned (Contract 6.11-0009, board 451), with op_identity vectors

CireSnave ruled board 451 on 2026-11-16, verbatim: "451: 1: A.  2: A.  3: A.  4: A." Contract 6.11-0009 now pins the `{...}` list of an `op_identity` line: every field of the op's OpAttrs record is written, defaults included, in the KISS-Ops canonical field order of its `spec/ops.md` 6.19.3 row; a key is the field name, an enum value its 6.19.2 name, a number a canonical decimal, a dtype its KISS-Classify token (`compute-dtype` for an accumulator at the compute dtype), a flag `true` or `false`, and an axis set or window vector a bracketed list such as `[0,1]` (never `rall`/`rlast`). The former "default-eliding" presence rule is struck, and a line that omits, repeats, mis-orders or invents a field is declined. Contract 6.3-0004 now says that "reduced to the bare name" is a producer obligation (the document does not carry the advertisable-op list), so a reader decides only what the line shows.

The two Appendix C golden lines named a variable, a field and an op KISS-Ops does not have (`gather{axis=k, oob=clamp}`, `scan{op=add}`); they are now `gather{axis=0, oob_policy=clamp, index_operand=1, index_dtype=i32}` and `prefix_scan{monoid=sum, reduce_axes=[0], exclusivity=inclusive, accumulator=compute-dtype, math_fidelity=bit-stable}`. The golden document (`op_identity = add`) and its crc are unchanged.

Added `conformance/src/op_identity.rs` (the reader, schema parsed from `spec/ops.md`, no per-op table), `conformance/corpus/op_identity_vectors.json` (13 accept and 30 decline lines over eight typed declines; regenerate with `cargo run -q --bin emit_op_identity_vectors`) and `conformance/tests/contract_op_identity.rs`, which backs `test_contract_text_op_identity`, `test_contract_op_identity_full_tag_or_bare_ops_dag` and `test_contract_op_identity_carries_distinguishing_attrs` and also reads every `op_identity` line the Contract spec shows. Not changed: the `op_dag` node example `Op{gather; axis=k, oob=clamp; []}` (Contract 6.11-0007, `conformance/tests/contract_golden.rs`) has the same defect and is a separate item.

## 0.18.10 — docs: design note for board 450 (how a reader of KISS-Ops finds the kernel-body standard)

Added `docs/kernel-standard-discoverability.md`: for CireSnave's ruling on board 450 (option A, on the condition that the references stay in place), the four references named exactly: umbrella and Ops "Downstream edges" registration (edge label STRUCTURAL recommended), a binding `Kernel-governed:` pointer at every governed op, a `kernel_rules` field in `conformance/corpus/op_facts.json` with its byte and digest effects stated (no digest, manifest, golden or wire byte moves), and the `tools/kiss_kernel_refs.py` check with mutation tests that keeps the condition from rotting. Docs only; no spec byte changes.

## 0.18.9 — op_decomposition.json: per-op resolution to the primitive floor, with resolver tests for Contract 6.4-0005 / 6.4-0010

Added `conformance/corpus/op_decomposition.json`, generated by `tools/kiss_op_decomp.py` from the §6.13 and §6.18 tables of `spec/ops.md` (CI regenerates it and fails on a diff, as for `conformance/corpus/op_facts.json`). Per op: `kind`, `level` (0 for a floor op, strictly decreasing along every edge), `direct` references and the `floor` closure; plus `outcomes[]`, the `resolved` / `deferred` (a needed contract is unavailable, naming the smallest missing op) / `decline` (not a KISS-Ops op) vectors a resolver must reproduce. The reference resolver `conformance/src/op_resolve.rs` walks the `direct` edges only and `conformance/tests/contract_op_resolve.rs` backs `test_contract_semantics_resolves_to_floor` and `test_contract_semantics_resolution_outcomes`.

Finding: `avg_pool` and `im2col` have §6.13 rows whose body is prose naming one op (`reduce_mean`, `gather`), so `tools/kiss_ops.py` reads zero references for them and its decomposition checker passes them vacuously. The generator reads that first backtick span as the one reference. No spec byte changes; no wire change.

## 0.18.8 — docs: options note for the text spelling of op_identity (Contract 6.11-0009)

Added `docs/options-op-identity-spelling.md`: four open points in the `op_identity` text spelling (attribute order, defaulted attributes, value and key spellings, form (a) versus (b)), each with options A/B/C, what it does to bytes, and a recommendation, for CireSnave's decision through the PM. It also records that the two Appendix C golden lines (`gather{axis=k, oob=clamp}`, `scan{op=add}`) name a variable, a field and an op that KISS-Ops does not have. No spec byte changes; the vectors for 6.3-0003/-0004 wait on the answers.

## 0.18.7 — CI: CodeRipper portfolio workflow pinned to 0.47.5

`.github/workflows/conformance.yml` calls the shared `portfolio.yml` at coderipper `c72a6e03479d914de8ea8a73609ba73e93a0de92` (0.47.5, was `d14a22b6` 0.9.14). The repo carries no `.coderipper.toml` and no `check <rule>` or `--skip-rule` text, so `migrate-rule-ids.py` has nothing to rewrite here. The job stays advisory, not a required check.

## 0.18.6 — spec: op_dag and Identity-consistency rulings recorded (draft change, no new field)

Records the PM's 2026-11-15 rulings as *Draft change* notes beside KISS-CONTRACT-6.4-0007 (empty `op_dag`: declined under `machine-checkable-IR`, allowed and exempt under `declared-op-tag`), 6.4-0002 (root compared to `op_identity` by bare op name) and 6.3-0006 ("any op" is any `Op` node; the per-op facts are `conformance/corpus/op_facts.json`), with the table in `rfcs/op-dag-contract-rulings-2026-11-15.md`. They match the behaviour pinned by the `op_dag_vectors` of KISS#828 and built by FireLine, so no vector or reader changes.

## 0.18.5 — contract vectors for the op_dag and Identity consistency (additive, draft-tracking)

Adds the `op_dag_vectors` key to `conformance/corpus/contract_vectors.json`: 10 whole-document accept vectors and 29 single-fault decline vectors for KISS-CONTRACT-6.11-0007, 6.4-0002, 6.4-0007 and 6.3-0006, requested by Fireline (fireline#60, before it wires its op_dag reader into `read_contract`). Declines carry a `(section, tag)` pair: `semantics` with `op-dag-malformed`, `op-dag-bad-source`, `op-dag-child-not-earlier`, `op-dag-multiple-roots` (root not last), `op-dag-unknown-op`, `op-dag-empty`, `bad-semantics-kind`; `record` with `op-identity-root-mismatch` and `cell-class-unsupported-by-op`. The accept set covers `ctr`, `ndx` and `rdc` on ops that declare the fact (a carrier, a scan through its inner carrier, `argmax`, a pool), a fusion whose only contraction is a non-root op, every `Source` tag with a `Bind` node, a shape-decided class that asks nothing of the op, and an empty `declared-op-tag` DAG. The class check reads `conformance/corpus/op_facts.json`, generated from `spec/ops.md`; there is no per-op table in the reader.

The reference reader gains the rules: `conformance/src/op_dag.rs` (parse, order, `Source` spelling, op names, identity and cell-class assertion) is called from `section_vectors::read_full_document`, and the generator states each vector's expected pair, so a vector the reader does not decline as stated fails the build. Rulings pinned in the artifact's `rulings_pinned` note, for the PM and CireSnave to confirm or reverse: (1) a `machine-checkable-IR` Semantics with an empty `op_dag` is declined (a complete IR has a root, 6.4-0007 and 6.4-0002); (2) a `declared-op-tag` Semantics may carry an empty `op_dag` and is then exempt from the 6.3-0006 assertion, and is checked like any DAG when it has nodes; (3) for a fusion the class requirement is met by any `Op` node, never by a `Source` or `Bind`; (4) the `op_identity` is compared to the root by bare op name only: identity-bearing attributes and the operand-role tuple are not checked by these vectors. Tests: `conformance/tests/contract_op_dag.rs` backs `KISS-CONTRACT-6.11-0007`, `6.4-0002`, `6.4-0007` and `6.3-0006` (the last two of the three rows leave `conformance/UNBACKED.tsv`). Additive: no existing vector or tag changes; vendors re-vendor `contract_vectors.json`.

## 0.18.4 — op_facts.json gains declares_reduce_axis (additive, draft-tracking)

`conformance/corpus/op_facts.json` gains three per-op fields so a consumer deciding the `rdc` cell class (KISS-Classify 6.3-0006) no longer reads a null `reduce_axes` as "no axis": `declares_reduce_axis` (the op fixes a reduce, scan or sort axis), `reduce_axis_source` (`opattrs` when the op's own schema holds `reduce_axes` or `norm_axes`, `inner_carrier` when KISS-OPS-6.19-0036 sends it to the inner carrier of its reference decomposition, null otherwise) and `reduce_axis_inner_carriers` (the `reduce`, `prefix_scan` or `sort_network` that decomposition reaches, transitively). `cumsum`, `cumprod` and `cummax` resolve to `prefix_scan`; `argmax` and `argmin` to `sort_network`; `avg_pool` and `max_pool` to `reduce`. `matmul` also reports `reduce` (its decomposition folds K), so a consumer that treats contraction as `ctr` ahead of `rdc` (6.5-0015 rule order) keeps its answer. The generator reads the 6.13 decomposition graph; `avg_pool`'s row names a bare op rather than a call, which the stock reader of `tools/kiss_ops.py` misses, so `tools/kiss_op_facts.py` adds that case. `reduce_axes` keeps its meaning (own OpAttrs field only). Existing fields and the file path are unchanged; consumers that vendor the file re-vendor. `tools/test_kiss_op_facts.py` pins the scan, argmax, pool and non-declaring cases.

## 0.18.3 — per-op structural facts file (additive, draft-tracking)

Adds `conformance/corpus/op_facts.json` (schema `kiss-op-facts-v1`), generated from `spec/ops.md` by `tools/kiss_op_facts.py`, so a consumer building the cell class (KISS-Classify §6.3-0006) or the op DAG (§6.4-0002) reads per-op structure instead of hand-copying prose. One entry per op (128 at this version): `family`, `carrier` (§6.19-0003), `opattrs` (field names in canonical wire order, §6.19.3), `reduce_axes` (`reduce_axes`, `norm_axes` or null; §6.11-0011), `is_contraction` and `structured_op` (§6.13-0009), `index_operand_role` (§6.11-0012), plus a `fact_clauses` map naming the clause each fact comes from. It sits beside `conformance/corpus/op_manifest.json`, not under `spec/sidecar/`, because `tools/kiss_sidecar.py --check` treats every file there as a clause sidecar. Nothing is authored: the generator cross-checks the carrier set against the schema table and the clause-listed op sets against the manifest, and exits non-zero when ops.md moves. CI regenerates and diffs it; `tools/test_kiss_op_facts.py` pins the byte match and two mutation controls (a dropped carrier row, a mis-spelled structured op). `argmax`/`argmin`/`avg_pool`/`max_pool`/`matmul` carry no axis-set OpAttrs field, so their `reduce_axes` is null: the axis lives in the decomposition, not the record.

## 0.18.2 — docs: RFC per-operand-dtype-sk8 marked adopted, ROADMAP R1.26 updated

Docs only. `rfcs/per-operand-dtype-sk8.md` status now says adopted and shipped as sk8 (0.18.0, #822); `ROADMAP.md` R1.26 records that the block length is keyed and what remains open.

## 0.18.1 — docs: rewrite HANDOFF for the 0.18.0 state

Informative, no normative text. `HANDOFF.md` rewritten for main 11407f72 (conformance 0.18.0): the sk8 state, the stamp procedure, the kiss-ref interim-owner task, the consumer follow-ups, and the two WAITs that remain. No spec or vector changes.

## 0.18.0 — **BREAKING**: sk8 batch: per-operand dtype in every structure_key sub-key, block length keyed, x<n> removed, matmul accuracy bound replaces precision_tag

**Breaking** Draft change to KISS-Classify, KISS-Ops, KISS-Contract and KISS-Announce, one re-derivation for consumers (CireSnave boards 430 Q2 "2a" and Q5 "b", 443, 444, 2026-11-13 and 2026-11-14; plan `docs/plan-sk8-batch.md`). (1) **Classify `sk7` to `sk8`:** every per-operand sub-key carries its operand's dtype as a mandatory sixth component, before the optional `dl`/`dc` (`spec/classify.md` KISS-CLASSIFY-6.6-0007, 6.6-0015 replaced, 6.7-0004); the first sub-key's dtype must equal field 2 (`PrimaryDtypeMismatch`), a reserved dtype in any operand declines, and a `ctr` `<wdt>`/`<out>`/`q<sdt>` must be a dtype some sub-key carries (`OperandDtypeDisagrees`); a quantized `ctr` cell keys the block length `g16`|`g32` after `q<sdt>` (6.6-0022a, 6.7-0006; the product of the weight's `block_shape`, closed set {16, 32}, the group axis implied and not keyed; `BadBlockLength`, `BlockLengthMissing`, `BlockLengthUnsupported`); `sk7` is re-derived, never decoded (6.7-0014). (2) **No `x<n>` escape** (KISS-CLASSIFY-6.6-0026, `spec/namespaces/vulkan.md` V-7, Vulkan vocabulary version 6): a Vulkan tuple with an unnamed component type is omitted whole, and the Announce device record gains a trailing `unnamed_types` list (KISS-ANNOUNCE-6.6-0011, `MAX_UNNAMED_TYPES` 64, `MAX_UNNAMED_ID_LEN` 256). (3) **Ops:** the `matmul` OpAttrs blob is `accumulator`, `math_fidelity`, `accuracy_kind` (none, max_ulp, max_relative, max_absolute) and a `u64` LE `accuracy_value`, eleven bytes, replacing the 0.17.0 `precision_tag` (KISS-OPS-6.19-0049, 6.17-0011: a kernel is admitted iff it declares a same-kind tier no looser than the request); a kernel advertising a reduced-mantissa cell for any op must declare a tier (KISS-OPS-6.17-0012, KISS-CONTRACT-6.8-0002 carve-out); 6.17-0006 is a measuring reference only; the float accumulator stays the requester's floor. Corpora regenerated with the `emit_*` bins: `structure_key_vectors`, `structure_key_derivation_vectors`, `contract_vectors` (the Appendix C golden is now `KISC kiss-contract 4 len=1304 crc32=2854c69d`, 1349 bytes), `dtype_manifest`, `opattrs_vectors`, `opattrs_value_vectors`, `announce_vectors`. Floor: harness 554. No Unpopped code reads or writes a non-`none` `precision_tag` (Unpopped@9be7e15e).

## 0.17.7 — docs: plan for the sk8 breaking batch (board 443)

Informative, no normative text. `docs/plan-sk8-batch.md` plans the one 0.18.0 release that carries the per-operand dtype key change, the `x<n>` removal, removal of `precision_tag` and the optional requested accuracy bound on `matmul` (CireSnave board 443, 2026-11-14): exact blob, clause and corpus changes, the order of work, and who re-vendors. No spec or vector changes.

## 0.17.6 — docs: options note for board 440 (seam-only audit of precision_tag and the other strategy-naming items)

Informative, no normative text. `docs/options-440-seam-only-audit.md` applies CireSnave's 2026-11-14 rule (KISS specifies what crosses the seam, never how a kernel achieves it) to `spec/ops.md`, `spec/contract.md` and `conformance/`: it marks each strategy-naming item seam or internal, proposes what a requester states and a kernel declares in place of `precision_tag`, checks how a fused kernel's contract describes a compound operation, and lists five open questions for CireSnave. No spec or vector changes.

## 0.17.5 — docs only, HANDOFF rewritten for the 0.17.4 state

Docs only. `HANDOFF.md` is rewritten (a rewrite, not an append) for the state after #818: FireLine's five contract-vector requests landed as 0.17.4 and their task is removed; the issue sweep is the next unblocked task, and the three WAIT timers are unchanged. No spec, vector or code change.

## 0.17.4 — contract section vectors for FireLine (additive artifact keys, stricter section reader)

Additive to `conformance/corpus/contract_vectors.json`: a `section_vectors` key carries whole seven-section documents (header v4) in two sets, built by the library from the Appendix C blocks with one change each. Accept vectors (6): a strided `add` signature in the §6.11-0006 descriptor layout (extents, strides, `n`; the `launch_scalars` tail equals the signature tail), the five-field Dispatch (`invocation_domain`, `workgroup_sizing`, `count_to_grid`, `thread_mapping`, `addressing_rule`), `output_layouts` present, `human_annotation` present, `in_place = input:0` and `input:1` with non-empty `in_place_eligible_variants`. Decline vectors (49): the V11 stride descriptor declared `scalar`, a five-slot descriptor, Dispatch with a field missing, out of order, beside the sentinel, or with an unparseable, out-of-vocabulary or unsubscripted expression, `output_layouts` not last, `human_annotation` before `op_dag`, `in_place` = `false` / `input:01` / `input:`, and for each of Identity, Semantics, Interface, Capabilities, Guarantees, Provenance one dropped field, unknown key, swapped keys, repeated key, non-UTF-8 byte and CR line. Each decline carries `section` and a stable kebab-case `expect` tag (`SectionDecline::wire_tag`, `DispatchDecline::wire_tag`, `SignatureDecline::wire_tag`), never `Debug`.

Reader changes the vectors needed: `parse_section_block` now declines a repeated key (`DuplicateField`), a non-UTF-8 block (`NotUtf8`, was `BadHeading`) and a line carrying CR (`MalformedLine`; it used `str::lines()`, which silently stripped the CR and accepted CRLF against §6.11-0001); new `parse_semantics_block` (§6.4-0001 `{semantics_kind, op_dag, human_annotation?}`), `parse_positional_signature` and `SignatureDecline` (a launch class 1/2 must be `rank`, 3/4 `scalar`), and `read_full_document` in `conformance/src/section_vectors.rs`. The golden document's bytes do not move; `coverage_note_496` item (i) now points at the new key instead of saying the five-field path is never exercised.

Open for the PM/CireSnave: the tag names and the `ptr_<dtype>` pointer `type_token` and `i32` `n` spellings are this lane's picks (told to FireLine), and §6.11-0006 pins no decline for a wrong `array_len_kind`, so `array-len-kind-mismatch` is a reading of §6.5-0004a, not a quoted rule. The golden document's `positional_signature = []` at rank 2 is intentional (the #495 byte-pinned values); the strided document carries the complete signature. An `in_place = input:2` of two inputs vector was dropped after FireLine's diff: §6.5-0009 pins no operand-count rule, so a reader may accept it. Tests: `conformance/tests/contract_section_vectors.rs`.

## 0.17.3 — docs: HANDOFF rewritten for the 0.17.2 state

Docs only. `HANDOFF.md` is rewritten (a rewrite, not an append) for the state after the 0.15.9 to 0.17.2 batch: what landed, the stamp procedure, the unruled items (board 440, the sk8 and backward RFCs, kernel-body scope), FireLine's five contract-vector requests as the first task, and the three WAIT timers. Verified: `python tools/kiss_trace.py --ratchet --base-ref origin/main` and `python tools/kiss_readme_coverage.py` clean.

## 0.17.2 — docs: options note for KISS#771 (contraction precision policy, accumulate-into-C)

Informative, no normative text. `docs/options-771-contraction-precision-and-accumulate-into-c.md` answers the 2026-11-04 triage promise: the precision tag is already decided (board 427 "1: A", implemented in the 0.17.0 batch as `precision_tag` in the `matmul` OpAttrs); it recommends keeping the tag out of the `structure_key` for sk7 and carrying a key field as an open item for the sk8 RFC, adding `tf32`, `bf16x3` and `f16-accum` to the maintainer-owned vocabulary only when an emitter ships a bounded cell, and admitting a dense `[M,N]` extra input for accumulate-into-C. Verified: `python tools/kiss_trace.py --ratchet --base-ref origin/main` and `python tools/kiss_readme_coverage.py` clean.

## 0.17.1 — spec: KISS-CONTRACT-6.5-0009 pins the `in_place` spelling, `none` or `input:<k>` (Draft change)

Draft change. `spec/contract.md` KISS-CONTRACT-6.5-0009 pinned no spelling for the Interface `in_place` field: its prose said `none` while the golden document said `false`, and nothing spelled an aliased input. It is now exactly `none` or `input:<k>`, `<k>` the 0-based index of the aliased operand among the input operands in the canonical operand order (KISS-CLASSIFY-6.6-0014), decimal without leading zeros; any other spelling is a typed decline. The golden document (`conformance/corpus/contract_vectors.json`, the Appendix C Interface block, `conformance/src/contract.rs`) says `in_place = none`, so its body length and crc32 move. New reader `parse_in_place` and `SectionDecline::BadFieldValue` in `conformance/src/contract.rs`, and the test `test_contract_in_place_declared` in `conformance/tests/contract_section_schemas.rs`, which backs the clause for the first time (the unbacked ledger and the coverage floor move: harness 538 to 539, untested 391 to 390). Approved by the PM on FireLine's finding, 2026-11-13. Verified: full `cargo test --no-fail-fast` green, `python tools/kiss_trace.py --ratchet --base-ref origin/main`, `python tools/kiss_readme_coverage.py` and the sidecar check clean.

## 0.17.0 — **BREAKING**: matmul gains accumulator, math_fidelity and precision_tag; the tuple-state reductions welford, online_softmax and argmax (boards 426 6 A, 427)

**Breaking** Draft change to KISS-Ops, one re-emit for consumers (CireSnave boards 426 6 "A", 427 "2) d)" and "1: A", 2026-11-12). (1) `matmul` becomes a carrier op: its OpAttrs blob, empty until now, is three bytes `accumulator`, `math_fidelity`, `precision_tag` (`spec/ops.md` KISS-OPS-6.19-0049, the §6.19.3 row, the carrier lists); a `matmul` over an integer compute dtype may take a signed 32- or 64-bit integer accumulator, summed exactly and exact-byte (KISS-OPS-6.17-0010, relaxing the float-only wording of 6.17-0008 for `matmul`); `reduce` is unchanged. (2) A `precision_tag` sub-vocabulary `{1=none, 2=3xtf32, 3=fp8-fast-accumulate}` in the maintainer-owned vocabulary, with the duty to declare a bound and no recipe pinned (KISS-OPS-6.17-0011). (3) The `reduce` `monoid` enum gains `5=welford`, `6=online-softmax`, `7=argmax` (KISS-OPS-6.19-0014), each returning one packed tensor with a trailing state axis, with state, identity, merge, finalise, layout and vectors (KISS-OPS-6.11-0026 to 6.11-0029; a rank-`MAX_RANK` operand with keepdim declines). (4) KISS-CLASSIFY-6.6-0025: a tuple-state reduction is presented without its state axis, so no `structure_key` byte moves; a state axis left in declines with `StateAxisPresented`. New `conformance/src/packed_reduce.rs`, `conformance/corpus/packed_reduction_vectors.json`, `conformance/tests/packed_reduce.rs`, `conformance/tests/matmul_attrs.rs`, `conformance/tests/classify_packed_presenter.rs`; the OpAttrs vectors `conformance/corpus/opattrs_vectors.json` and `conformance/corpus/opattrs_value_vectors.json` regenerated (population 295 to 308). The clauses cite `bitcast` (KISS-OPS-6.21-0005) for the count and index lanes, which lands in a separate PR. Verified: full `cargo test --no-fail-fast` green, `python tools/kiss_trace.py --ratchet --base-ref origin/main`, `python tools/kiss_ops.py --corpus-coverage`, `python tools/kiss_readme_coverage.py`, the sidecar and the clause lints are clean; the coverage floor moves harness 537 to 545.

## 0.16.0 — **BREAKING**: avg_pool, max_pool and im2col `padding` becomes `padding_lo` and `padding_hi` (board 426 5 A)

**Breaking** Draft change to KISS-Ops (CireSnave board 426 5 "A", 2026-11-12). The single symmetric `padding` vector of `avg_pool`, `max_pool` and `im2col` is replaced by two window-parameter vectors, `padding_lo` then `padding_hi`, so an asymmetric padding is expressible. `spec/ops.md` KISS-OPS-6.13-0004, 6.13-0010 (output extent `floor((n + p_lo + p_hi - D) / s) + 1`, tap at `o*s - p_lo + j*d`), 6.13-0011, 6.19-0007, 6.19-0023, 6.19-0032 and 6.19-0033, the three schema rows, the `im2col` decomposition row, Appendix D item (d) and the Appendix E goldens are updated, with a new asymmetric golden; a two-axis `avg_pool` or `im2col` blob grows from 37 to 46 bytes and a `max_pool` blob from 36 to 45, and no existing blob decodes under the new schema. `conformance/src/opattrs.rs` (`encode_avg_pool`, `encode_im2col`), `conformance/src/window.rs` (`Axis`), `conformance/src/opattrs_value.rs`, the vectors `conformance/corpus/opattrs_vectors.json` and `conformance/corpus/opattrs_value_vectors.json` (population 295 to 307), and the tests `conformance/tests/opattrs_golden.rs` (`e2_avg_pool_square_46_bytes`, new `e2_avg_pool_asymmetric_padding_46_bytes`), `conformance/tests/ops_window_overlap.rs` (new `test_ops_window_asymmetric_padding`) and `conformance/tests/opattrs_value_vectors.rs` follow. Consumers that emit these OpAttrs must re-emit. Verified: full `cargo test --no-fail-fast` green, `python tools/kiss_trace.py --ratchet --base-ref origin/main`, `python tools/kiss_ops.py --corpus-coverage`, `python tools/kiss_readme_coverage.py` and the clause, sidecar and citation lints are clean.

## 0.15.25 — spec: Contract 6.7-0003 names the `index_width` spelling (`ix32` / `ix64`)

Wording clarification, no byte moves. KISS-CONTRACT-6.7-0003 in `spec/contract.md` said `index_width` is one of the KISS-Classify `{idx32, idx64}` codes, while the golden document in `conformance/src/contract.rs` and the structure_key tokens write `ix32`; KISS-CLASSIFY-6.5-0005 in `spec/classify.md` already fixes the token codes as `ix32` / `ix64`. The clause now says the field is spelled as those token codes, so the clause, the golden and `conformance/corpus/contract_vectors.json` agree (raised by FireLine). Verified: `python tools/kiss_trace.py --ratchet --base-ref origin/main` and `python tools/kiss_readme_coverage.py` clean.

## 0.15.24 — spec: `bitcast` joins the primitive floor (Draft change, board 427 "B")

Draft change, additive. KISS-OPS-6.21-0005 in `spec/ops.md` adds `bitcast`: one operand, a `target_dtype`, same bit width only; a pure bit move that keeps NaN payloads, the quiet/signalling bit, the sign and signed zeros, and whose round trip is the identity on every pattern. Sub-byte, MX, `f8e8m0`, reserved, complex and bool dtypes and a width change are typed declines (`BitcastDecline` in `conformance/src/structural.rs`). KISS-OPS-6.19-0048 pins its OpAttrs blob as one `target_dtype` byte (`encode_bitcast` and `decode_bitcast` in `conformance/src/opattrs.rs`). It joins the closed primitive floor (6.3-0001, 7.3-0002), the manifest `conformance/corpus/op_manifest.json` and the vector files `conformance/corpus/opattrs_vectors.json` and `conformance/corpus/opattrs_value_vectors.json`. The tests are `test_ops_bitcast_semantics` and `test_ops_opattrs_bitcast_schema` in `conformance/tests/bitcast_op.rs`. Verified: full `cargo test --no-fail-fast` green, `python tools/kiss_trace.py --ratchet --base-ref origin/main` and `python tools/kiss_readme_coverage.py` clean.

## 0.15.23 — tools: track conformance/Cargo.lock so the stamp tool's `cargo metadata --locked` works

Tooling only. `conformance/Cargo.lock` was listed in `conformance/.gitignore`, so the PM stamp tool (`tools/stamp-at-merge.sh`, which runs `cargo metadata --locked` on `conformance/Cargo.toml`) failed with exit 101 and could not stamp any KISS PR. The lockfile is now committed and the ignore entry removed; the crate is `publish = false` with no dependencies, so there is nothing to drift, and `tools/stamp-version.py` updates the tracked lock's version entry. Verified: `cargo metadata --locked --format-version 1 --manifest-path conformance/Cargo.toml` exits 0 on the branch.

## 0.15.22 — spec: `cast` odd cases pinned and Appendix D items resolved (Draft change, board 426)

Draft change, result rules only; no byte of any blob or key moves. KISS-OPS-6.21-0004 in `spec/ops.md` now pins the cases Appendix D item 12 left open (CireSnave board 426 "8: A", adopt what Unpopped does): NaN into a destination with no NaN (the MX element types) is `+0`, NaN into an integer is `0`, a float into an integer always saturates and `saturation = none` for a float source is a typed decline (`CastDecline::WrapOfFloat` in `conformance/src/cast.rs`), overflow into an IEEE float follows the rounding direction, and a non-nearest `rounding` into `bf16` or `f16` is allowed; KISS-OPS-6.21-0003 amended. Appendix D items 1, 2, 3, 4, 7 and 9 record the board 426 answers (the declared tier is the sole accuracy gate, 6.8 table informative; trailing-axis norm confirmed; no `transpose` or `permute` op). The test `test_ops_cast_odd_cases_pinned` in `conformance/tests/cast_atom.rs` replaces the unpinned negative control. Verified: full `cargo test --no-fail-fast` green, `python tools/kiss_trace.py --ratchet --base-ref origin/main` and `python tools/kiss_readme_coverage.py` clean.

## 0.15.21 — spec: `iota`, a zero-operand counting op (Draft change, board 422 A)

Draft change. New op `iota` in `spec/ops.md` (KISS-OPS-6.11-0025, OpAttrs blob KISS-OPS-6.19-0047, shape rule in 6.20-0011): no operands, OpAttrs `target_dtype` (u8), `extents` (vec) and `axis` (u8), the value at each element is its coordinate along `axis` as `target_dtype`; it joins the primitive floor and the carrier-op list, with the op manifest `conformance/corpus/op_manifest.json`, the OpAttrs vectors `conformance/corpus/opattrs_vectors.json` and `conformance/corpus/opattrs_value_vectors.json` regenerated, the encoder and decoder in `conformance/src/opattrs.rs`, the reference in `conformance/src/structural.rs`, and the tests in `conformance/tests/iota_op.rs`. CireSnave ruled this on board 422 (A). Verified: full `cargo test --no-fail-fast` green, `python tools/kiss_trace.py --ratchet --base-ref origin/main`, `python tools/kiss_ops.py --corpus-coverage` and `python tools/kiss_readme_coverage.py` clean.

## 0.15.20 — spec: KISS-CLASSIFY-6.6-0024 a request states its input types accurately (Draft change, board 430 Q4)

Draft change; no byte of any key moves and no request field is added. New clause KISS-CLASSIFY-6.6-0024 in `spec/classify.md` (sidecar `spec/sidecar/classify.json`, matrix row, test `test_classify_request_states_input_types` in `conformance/tests/classify_request_types.rs`): a consumer deriving a `structure_key` MUST state each operand's dtype, extents and strides as the operand actually is, and a provider has no obligation for a buffer that differs from what the request stated. It sits beside KISS-CLASSIFY-6.6-0012 and states the precondition KISS-CLASSIFY-6.6-0015 left implicit. At this schema version the reference deriver witnesses it for operand 0 and the contraction weight, accumulator, output and scale dtypes; a non-primary operand of a non-contraction cell is not a key position, which the test pins as a control that flips at `sk8` (`rfcs/per-operand-dtype-sk8.md`). CireSnave ruled this on board 430 Q4 (2026-11-13). Also records that no catalog-vs-compiler capability bit will be defined (board 430 Q3) in `rfcs/sk4-schema-event.md` and `docs/options-r5-10-sk4-deferred-scope.md`. Verified: full `cargo test --no-fail-fast` green (156 test binaries), `python tools/kiss_trace.py --ratchet --base-ref origin/main` and `python tools/kiss_readme_coverage.py` clean; the coverage floor moves harness 537 to 538.

## 0.15.19 — spec: KISS-CONTRACT-6.8-0012 cites the realized non-contraction field (Draft change, board 433 A)

Draft change, no obligation changes. `spec/contract.md` KISS-CONTRACT-6.8-0012 said the key carries the accumulator class via "the deferred non-contraction coordinate of §6.7-0012"; that coordinate is realized (KISS-CLASSIFY-6.7-0013), so the clause now says "the non-contraction accumulator-and-mode field of §6.7-0013 (realizing §6.7-0012)". CireSnave ruled option A on board 433 (verbatim "433: A"); ROADMAP R5.18's `contract.md` row. The option note `docs/options-r5-18-contract-6-8-0012-wording.md` records the ruling. Verified: `spec/sidecar/contract.json` keys on clause IDs only, `conformance/tests/atomic_add_band.rs` reads a different phrase, and `python tools/kiss_trace.py --ratchet --base-ref origin/main` and the clause-form, clause-position and scoped-cite lints are clean.

## 0.15.18 — docs: RFCs for per-operand dtype (sk8), every operation carries its backward, and the data-type completeness audit

Docs only, informative, nothing frozen. Three documents for CireSnave's board 430 rulings of 2026-11-13: `rfcs/per-operand-dtype-sk8.md` (a dtype in every per-operand sub-key of the `structure_key`, what replaces KISS-CLASSIFY-6.6-0015, the migration, the four-party re-derivation plan, removing the `x<n>` and `Other(n)` escape with an Announce device-record marker, `u16` and `u64` kept); `rfcs/every-operation-carries-its-backward.md` (a backward is a sequence of ordinary operations, no pre-named backward operations, the closure check of the 126-op catalog, five worked examples); and `docs/dtype-completeness-audit.md` (the device data types of Vulkan, CUDA, HIP, SYCL, OpenCL and Metal against the vocabulary, the naming list for sk8, and the urgent-update process; device-side rows are from the author's knowledge, not fetched, and are tagged for the owners to verify). The next schema event is `sk8` (the tree is at `sk7`). Verified: documents only, `python tools/kiss_trace.py --ratchet --base-ref origin/main` clean.

## 0.15.17 — docs: board 430 Part 2 rulings applied (mark promised, DLPack, u16/u64 stay, README and umbrella enforcement statements)

Docs and informative statements only; no normative clause or obligation changes. CireSnave's board 430 Part 2 rulings, 2026-11-13: (1) the certification mark is a promise (`DESIGN.md` section 3, `spec/umbrella.md` 8.4, `ROADMAP.md` R5.20 for what it certifies and who issues it); (2) `README.md` gains a section on cache key versus join key and why KISS chose a join key, and "How coverage is enforced", which states what CI actually enforces (the coverage ratchet in `tools/kiss_trace.py`, the partly automated freeze gate in `tools/kiss_freeze_gate.py`, no published results registry yet) with figures stamped `e84b36a`; the "build fails on any untested MUST" statements in `spec/umbrella.md` (65, 179) and the front matter of the nine sub-standards under `spec/` are annotated as enforcement corrections, and the normative MUST clauses of KISS-Conform are untouched; (3) `PRIOR-ART.md` section 4 reworded, DLPack was a starting point and KISS owns its token set, no token changes; (4) `u16` and `u64` stay, so `docs/kiss-convergence-reconciliation.md` D4 and #9 are closed and `rfcs/per-operand-dtype-sk8.md` does not prune them. `ROADMAP.md` R5.16 updated and R5.21 added (a CI check of the corpus sha256 pins, scheduled). Verified: `python tools/kiss_readme_coverage.py`, the clause-form, clause-position, sidecar and scoped-cite lints, and `python tools/kiss_trace.py --ratchet --base-ref origin/main` are clean.

## 0.15.16 — docs: R5.18 stale statements corrected

Docs only. Corrected statements that contradicted `origin/main` (ROADMAP R5.18): the clause and coverage figures and the "fails the build" wording in `DESIGN.md`, `tools/README.md`, `conformance/README.md` and `conformance/TESTABILITY.md` (figures stamped at `e84b36a`, live figures by `python tools/kiss_trace.py --report`); the D7, #477 and schema-version rows in `docs/kiss-convergence-reconciliation.md`; the historical `78/106` anchor in `docs/conformance-architecture.md`; the `math_precision` note in `docs/design-263-cell-class.md`; the `ctr` scope note in `docs/sk6-vector-changes.md`; and ROADMAP R5.18 marked done. No spec clause changed. Verified: `python tools/kiss_readme_coverage.py`, `python tools/kiss_trace.py --ratchet --base-ref origin/main` and `python tools/kiss_version_sync.py` are clean.

## 0.15.15 — 2026-11-12 (proposed; tooling only, PM allocates; renumbered again because #801 took 0.15.13 and #802 is 0.15.14)

- Tooling only: the fragment-and-stamp kit (CireSnave standing order, 2026-11-12). `tools/stamp-version.py`, `tools/check-fragment.py`, `.github/workflows/changelog-fragment.yml`, `changelog.d/README.md`, and `tools/stamp-current.txt` naming `conformance/Cargo.toml`. From the next PR on a branch adds one `changelog.d/<topic>.md` fragment and never edits a version line or `CHANGELOG.md`; the gate stamps the allocated number. KISS tracks no `Cargo.lock` and pins its version nowhere else, so `tools/stamp-extra.txt` is not needed; `tools/kiss_version_sync.py` reads what the stamp writes and is unchanged. No spec, vector or code change.

## 0.15.14 — 2026-11-12 (proposed; docs and one read-only script; PM allocates; after #801's 0.15.13)

- Docs only. `docs/options-414-kiss-graph.md`: options note and clause **skeleton** for a KISS-Graph sub-standard (CireSnave 2026-11-12, verbatim via the PM: *"414: C."*); six decisions with recommendations (G1-G6), nothing binding. `docs/onnx-1-17-attribute-audit.md`: the 72 ONNX 1.17 ops matched to KISS-Ops by name (44 exact + 28 alias), the 22 with attributes, 50 attributes tallied (E 23, R 9, G 15, U 3; 7 distinct gaps). `docs/onnx-audit/onnx_attr_audit.py`: the read-only script that rebuilds the counts. No spec, vector or code change.

## 0.15.13 — 2026-11-12 (proposed; PM allocates; Draft change, CireSnave 2026-11-12 board 417 "A")

- **A floating-point `atomic-add` now has a stated tolerance: the 6.8-0012 band (KISS-OPS-6.11-0024; KISS-CONTRACT-6.8-0012 widened to name it).** CireSnave, verbatim: *"417: A."* (adopt the float atomic add band in v1, bound defined as 6.8-0012 defines it so the clauses agree). **Draft change:** before, the `scatter` `atomic-add` combine on a float dtype was declared order-invariant/nondeterministic (6.11-0006, 6.0-0004) with no bound; now its tolerance is `k(S,A) * N * eps_A * |max partial sum|` per destination position, `S = A =` the destination dtype, with the reference the ascending-source-index evaluation starting from `dest[j]` (6.17-0009), absolute (never result-relative), exact where the band is 0. 6.11-0006 and 6.17-0008 name the new clause. Integer `atomic-add` stays exact.
- This moves no wire byte and no `structure_key` byte. The kernel-body scope note (`docs/kernel-body-scope-note.md`) item 9 and sec 4 are updated to say ruled. In-kernel atomics will cite 6.11-0024 when that layer exists; Unpopped's `gamma_(n-1) * sum|x_i|` band is a different (order-bounding) formula and is not adopted.
- `conformance/src/tolerance.rs`: `atomic_add_cell_f32`, `atomic_add_admits_f32`, six vectors in `conformance/corpus/atomic_add_band_vectors.json` (emitter `emit_atomic_add_band_vectors`); tests `test_ops_scatter_atomic_add_band`, `test_contract_accumulator_tolerance_band (the name 6.8-0012 already carried; it had no test)`.

## 0.15.11 — 2026-11-12 (proposed; PM allocates; Draft change, PM ruling 2026-11-12 "option a")

- **Contract §6.12 gains two bind-time codes: `division_by_zero` (KISS-CONTRACT-6.12-0007) and `ceil_div_divisor` (KISS-CONTRACT-6.12-0008).** A `/` whose divisor names a launch-scalar symbol and evaluates to zero, and a `ceil_div` whose such divisor is zero or negative, now decline at bind time. **This changes a MUST's decline kind:** before, a zero or non-positive divisor read from the environment was classified `build_time` (it came out of the evaluator as a `ParseError`); a divisor that names no symbol (`n / 0`) stays a build-time fault. §6.6-0009(b)(c) and the subscript rule are unchanged (an out-of-bounds subscript stays build-time).
- `conformance/src/dispatch_expr.rs`: `Decline::DivisionByZero { bound }` and `Decline::CeilDivDivisor { bound, value }` replace two `ParseError` spellings; `conformance/src/bind.rs`: `BindDecline::{DivisionByZero, CeilDivDivisor}` and one `classify`. Tests `test_contract_bind_division_by_zero`, `test_contract_bind_ceil_div_divisor`; the marking test now also reads -0007/-0008. FireLine to be told when this lands.

## 0.15.9 — 2026-11-12 (proposed; docs only, PM allocates)

- Docs only: HANDOFF.md rewritten for the 0.15.8 state (#796 scope note and #797 slot_overlap landed; kernel-body waits on CireSnave, board 417). No spec, vector or code change.

## 0.15.8 — 2026-11-12 (proposed; number per the PM, after #796's 0.15.7)

- **Bundle slot non-overlap is now registered and implemented (KISS-CONTRACT-6.5-0019, R1.22 / board 378 follow-up).** The clause already said slots MUST NOT overlap at bind time; it now names its typed decline `slot_overlap` (§6.12-0002) and defines overlap as intersecting **byte hulls** (a conservative rule: interleaved slots are refused). No new clause, field, vector or `structure_key` byte; PM allocated the decline name, 2026-11-12.
- `conformance/src/bind.rs`: `check_slot_overlap`, `BindDecline::SlotOverlap`; test `test_contract_bind_slot_overlap`.
- PM-requested additions: an informative note in 6.5-0019 that the byte-hull rule is deliberately conservative (a later minor may relax it to element-level intersection) with its one refused-but-valid example, and a new vector family `conformance/corpus/slot_overlap_vectors.json` (emitter `emit_slot_overlap_vectors`, test `test_contract_slot_overlap_vectors`) whose `interleaved_valid_refused_v1` case pins that v1 behaviour.

## 0.15.7 — 2026-11-12 (proposed; docs only, PM allocates)

- Docs only. `docs/kernel-body-scope-note.md`: scope-and-process proposal for a kernel-body layer (Unpopped IR as source; KISS#768, #769). Informative, no clause, no vector, nothing ruled; every item waits on CireSnave via the PM.

## 0.15.6 — 2026-11-11 (proposed; docs only)

- Docs only: HANDOFF.md rewritten for the 0.15.3 state (R1.22 group A and union list done; LoRA scope answer recorded; WAIT lines kept). No spec, vector or code change.

## 0.15.5 — 2026-11-11 (proposed; docs only, number per the PM, after #793's 0.15.3)

- Docs only. `spec/ops.md` Appendix A.6 (informative): a low-rank adapter delta `y = base(x) + (alpha/r)*B(A x)` is a composition of existing ops (`matmul`, `matmul`, `mul`, `add`). **No op, attribute, clause, vector or sidecar entry is added**; adapter identity and lifecycle are runtime concerns outside this standard (PM/CireSnave ruling, option A, 2026-11-11).

## 0.15.3 — 2026-11-11 (proposed; docs only, number per the PM, after #792's 0.15.2)

- Docs only. **No normative text changes**: `spec/classify.md` §6.4-0002 has its parenthetical file reference repointed from `docs/union-coverage-unpopped.md` (Flag 1) to `docs/union-coverage-master.md` (F9); the clause's words, its constant (`16`) and its test are untouched.
- `docs/union-coverage-unpopped.md` is retired (deleted; last text at `3fa8d11`) now that the Unpopped lane has confirmed the Part 3 row mapping (2026-11-11). Five corrections from that check are applied to Part 3 of `docs/union-coverage-master.md` (row 7 adds I1; row 8 drops C5; row 13 pooling mapped to D3 + C4b; row 28 notes H5; row 35 is G4 only). Other docs that cited the old file now name it as retired with its last ref.

## 0.15.2 — 2026-11-11 (proposed; number per the PM, after #791's 0.15.1)

- **Contract §6.12 "Bind-time obligations" (KISS-CONTRACT-6.12-0001..-0006; R1.22, board 379 "1"; FDX phase-out group A).** The class of obligations whose verdict needs a bound environment: the definition, the "at bind time" marking rule, `unbound_symbol`, `extent_out_of_range`, `affine_overflow` and the evaluation order. Additive: no field, no vector and no `structure_key` byte moves.
- `conformance/src/bind.rs` (`bind_expr`, `BindDecline`) is the reference, with `test_contract_bind_*`. `dispatch_expr::Decline` gains `Overflow` (an overflow was a `ParseError`; the tests that pinned it now pin `Overflow`).
- Not in this PR: Conform §6.7-0006 (a decline vector carrying an environment), the `bind_vectors.json` family and its emitter, and group B (buffer-bounds clauses).

## 0.15.1 — 2026-11-11 (proposed; docs only, PM allocates)

- HANDOFF.md rewritten for the 0.15.0 state (FDX phase-out landed, board 404 V6/V21, ONNX finding, WAIT lines). No spec or code change.

## 0.15.0 — 2026-11-10 (number per the PM, after #789's 0.14.0; BREAKING wire, pre-1.0 so the second number moves)

- **The Classify `quant` record carries `block_shape`, a list of block extents per axis, in place of the scalar `block_elems` (FDX V6; board 404 "1: B", CireSnave 2026-11-10: "list of sizes per axis").** `{family, sub_byte_bits: u8, block_shape: u16[rank], scale_placement, dequant_form}` in the §6.3 field table and KISS-CLASSIFY-6.3-0009, the sidecar projection row `quant_block.block_size` -> `block_shape`, and new KISS-CLASSIFY-6.3-0009b: exactly `rank` entries in operand axis order, each at least 1, elements per scale is their product; a wrong length or a `0` entry is a typed decline (§6.7-0009). A one-dimensional block of `N` along axis `a` is `N` at position `a` and `1` elsewhere. Classify states nothing further: whether an entry must divide its axis, how a trailing partial block is scaled and which shapes a `family` permits belong to the registry entry (§4). Not keyed (§6.3-0009 unchanged).
- **Why breaking:** a `quant` record written with the scalar `block_elems` no longer matches the record; a reader must read a list, and the one-number form is a length-mismatch decline on any operand of rank other than 1.
- **Conformance:** `quant_block::block_elems(rank, &[u16])` models the shape rule (`BlockShapeDecline::{RankMismatch, ZeroExtent}`) with test `test_classify_quant_block_shape`; sidecar entry for 6.3-0009b; the table-projection test and the UNBACKED row use the new name; README `test_fns` 898 (on top of #789).
- **Not in this PR:** a wire encoding of the `quant` record (Classify carries it abstractly; no codec models it yet).

## 0.14.0 — 2026-11-10 (number proposed; the PM allocates at gate time; BREAKING wire, pre-1.0 so the second number moves)

- **`gather` gains the `reject` out-of-bounds policy (FDX V21; board 404 "2: A", CireSnave 2026-11-10).** `oob_policy` ordinal `4` = `reject`, in KISS-OPS-6.19-0015 and the §6.19.2 tables, KISS-OPS-6.11-0004 (an out-of-bounds or negative index under `reject` ends the `gather` in a typed decline naming the first bad index position, never a skip, clamp or fill, and no partial output), and the Grammar clauses that restate the set (6.2-0001, -0004, -0006). `reject` is a `gather` read policy only: `scatter` stays fixed `skip` and a pool or `im2col` boundary fill does not carry it. **No exemption value is added**: a consumer whose index operand carries an in-band unmapped marker (a paged block table's sentinel) uses `skip`, `clamp` or `zero-fill`, or validates the marker out first; an in-OpAttrs sentinel field would be a further wire change and is not ruled.
- **Why breaking:** ordinal `4` was an out-of-set value a reader declined; it is now a legal `gather` policy, so a reader built before this version declines a blob a current writer emits. No existing byte moves.
- **Conformance:** `OobPolicy::Reject` (ordinal 4) and `decode_gather` accepts it; the oracle `structural::gather_f32_reject` (first out-of-bounds position as `Err`) with test `gather_reject_declines_first_out_of_bounds_index`; the generated OpAttrs value corpus gains one vector (`gather` `oob_policy=reject`, blob `00 04 01 01`; 294 to 295, later tcIds shift by one); README `test_fns` 897.
- **Not in this PR:** the kiss-ref evaluator change (separate repo, follows this version).

## 0.13.3 — 2026-11-09 (number proposed; the PM allocates at gate time; docs only)

- **`docs/design-fdx-phase-out.md`** (new, design with draft clause text; no spec change): maps Fuel's 22 FDX validators (V1..V22) to KISS clauses, drafts the bind-time buffer-bounds clauses (V3, V8, V9, V12, V13), and lists the quant (V5, V6) and paged-gather (V18..V21) decisions that need CireSnave. Ruling: "FDX should have been phased out in favor of a KISS standard." (CireSnave, 2026-11-09).

## 0.13.2 — 2026-11-09 (number proposed; the PM allocates at gate time; docs only)

- **Classify §4 (External quantization-token registry), informative:** the coherence rules between `family` and `scale_placement` belong to the registry entry for the family, not to Classify (FDX validator V5; option (i) of `docs/design-fdx-phase-out.md` section 4, ruled by the PM 2026-11-09, no byte change). No clause is added or changed.

## 0.13.0 — 2026-11-09 (number per the PM; BREAKING wire, pre-1.0 so the second number moves; based on main)

- **BREAKING (Contract Interface `output_layouts`, `bundle` slot): every slot now states its data type and shape** (CireSnave, board 396, verbatim "396: A"). A slot is `name:dtype[e0,e1,…]=layout@offset` (was `name=layout@offset`), all parts mandatory: `dtype` a KISS-Classify dtype token, the shape one §6.6-0006 expression per axis (`[]` for rank 0). Where the layout form states a rank (`dense_order`, `strided`, a nested layout's top-level mode count) the shape must have that many axes. Unknown dtype and a rank disagreement are typed declines (`UnknownSlotDtype`, `SlotShapeRank`). `bundle` exists only since 0.12.0, so no earlier spelling is in the wild. The motivation is Fuel's FKC bundle slots, which carry dtype and shape.
- **Spec:** KISS-CONTRACT-6.5-0019 (the slot grammar and rank rule; the non-overlap check stays bind-time and now has both inputs it needs).
- **Reference:** `layout.rs` (`Slot { dtype, shape }`, `split_top` counts `[` `]`); `bundle` golden vector in `contract_vectors.json` regenerated (**readers regenerate their copies**).
- **Readers:** Contract readers that parse a bundle (Fuel FKC `bundle` mapping) take the new spelling; Unpopped's pasted nested vectors are unchanged.
## 0.12.3 — 2026-11-09 (number proposed; the PM allocates at gate time; docs only)

- **`docs/union-coverage-master.md`** (R5.7, informative): adds the missing verdict row **I1** (normalisation family: EXPRESSED, `norm_axes` mask, `eps` param, `gamma`/`beta` operands), re-reads **D1** and **D2** at 0.12.0 (EXPRESSED as an output's layout guarantee; an input's nested layout or swizzle is not stated), and corrects the row count to 49 (46 grid rows + C4b, F9, I1). Other rows stay as read at `d47b99e`. No spec change.

## 0.12.2 — 2026-11-07 (number allocated by the PM; docs only)

- **HANDOFF** rewritten for the 0.12.1 state (#781, #782, #783 and kiss-ref#64 landed; the 782 WAIT dropped; the open FireLine ownership question recorded). No spec, code or artifact change.

## 0.12.1 — 2026-11-07 (number proposed; the PM allocates at gate time; additive, test and artifact only; based on main)

- **Golden contract vectors for `output_layouts` (board 378 follow-up):** `contract_vectors.json` gains an `output_layout_vectors` object, one Interface block (hex) per layout form (`-`, `dense`, `dense_order`, `same_as`, `strided`, nested, swizzled nested, `bundle`, `none`) under a stated reader context, built by `contract::output_layout_vectors` (the library, not the test). No spec change and no wire byte moves; `test_contract_output_layout_golden_vectors` parses every block and element.

## 0.12.0 — 2026-11-07 (number proposed; the PM allocates at gate time; BREAKING wire, DRAFT; based on main)

- **BREAKING (Contract Interface, pre-1.0 so the second number moves): an optional `output_layouts` field, pinned last, states each output operand's layout guarantee** (board 378 "B", board 393 "393: i", R1.13, KISS#316). Absent = the layout the caller supplied, so no existing contract moves; a Contract reader MUST parse the field and decline a count different from the output-operand count.
- **Spec (Contract):** KISS-CONTRACT-6.5-0014 (the field, per-output array, count mismatch declines, not a `structure_key` field), -0015 (seven closed forms; an unknown form refuses the guarantee, not the contract), -0016 (canonical no-space text; `dense`, `dense_order`, `same_as`, `strided`), -0017 (nested `shape:stride`, integer leaves only, congruent, depth 16), -0018 (`swz(B,M,S)(…)`), -0019 (`bundle(name=layout@offset,…)`). 6.5-0001 and 6.11-0005 name the optional field.
- **Reference:** `layout.rs` (`parse_output_layouts`, `parse_layout`), `contract.rs` optional trailing field in `parse_section_block`; `tests/contract_output_layouts.rs`.
- **Readers:** Contract readers (Fuel FKC `layout_guarantee` maps `contiguous` to `dense`, `same_as(x)` to `same_as(i)`, `bundle` to `bundle(…)`; Unpopped states its `Layout` through the nested form). Bundle slot non-overlap is a bind-time check.

## 0.11.0 — 2026-11-07 (number proposed; the PM allocates at gate time; BREAKING op set, DRAFT; based on main)

- **BREAKING (the op set, pre-1.0 so the second number moves): `squeeze` and `unsqueeze` join the primitive floor (45 to 47 ops, vocabulary 124 to 126)** (board 380 "B plus C" as amended, board 392, R1.19, KISS#426). CireSnave 2026-11-07, verbatim: "392 (a): one-byte mask. (b): A. (c): The question here is whether an empty mask bases its result rank on the extents like PyTorch or simply refuses the request.  What are the pros and cons to doing it PyTorch's way?" then "Refuse the empty rank." So: (a) the axes operand is a plain `u8` subset mask (bit `k` = axis `k`; no `reduce_axes` sentinel, so the bytes do not depend on the rank), (b) A: the #725 removal of `unsqueeze` is reversed, `squeeze` and `unsqueeze` keep those names, `transpose` and `permute` stay prohibited, (c) the empty mask is a typed refusal for both ops, so the output rank is the operand rank minus the popcount and never depends on the extents.
- **Spec (Ops):** KISS-OPS-6.11-0022 (`squeeze`: named axes must have extent 1, bits preserved, empty mask / out-of-range bit / non-extent-1 axis refused, and the `keepdim = 0` result equals `squeeze` of the `keepdim = 1` result), KISS-OPS-6.11-0023 (`unsqueeze`: mask over OUTPUT axes, output rank at most `MAX_RANK`, `unsqueeze(squeeze(x, S), S) = x`), KISS-OPS-6.19-0046 (one `axes` byte per op, `0x00` reserved; carriers 26 to 28). 6.3-0001, 6.19-0003, the §6.19.3 table, the op table and 6.20 name the two ops; the 6.20-0011 sentence now says a rank change of a node result is the `squeeze`/`unsqueeze` pair and only `transpose` and `permute` are prohibited. Existing ops' bytes do not move.
- **Reference:** `structural.rs` `squeeze_shape`/`unsqueeze_shape`/`squeeze_f32`/`unsqueeze_f32`, `opattrs.rs` `encode_axes_mask`/`decode_axes_mask`; corpus regenerated (`op_manifest.json` 126 ops, `opattrs_vectors.json` 28 carriers, `opattrs_value_vectors.json` 294 vectors); tests in `tests/squeeze_unsqueeze.rs` (the refused-empty vectors, the identity over 1,434 shape/axis-set cases, the five worked byte rows). Harness floor 517 to 520.
- **Readers:** every OpAttrs reader gains two schemas, every shape-oracle reader two shape rules; kiss-ref's `op_manifest.json` re-vendor adds two ops (126) and its coverage gate needs an evaluator for each (data movement, as kiss-ref#61).

## 0.10.0 — 2026-11-07 (number proposed; the PM allocates at gate time; BREAKING wire, DRAFT; follows the 0.9.3 batch, based on main)

- **BREAKING (Announce wire, pre-1.0 so the second number moves): `revision_hash` is a 1-byte length (8 to 64) then that many bytes, and the availability `list_version` moves 2 to 3** (R1.24 Q4, KISS#26; CireSnave 2026-11-06, verbatim: "310: Q1: A. Q2: A. Q3: A. Q4: go with your recommendation", the PM's recommendation being the bounded leading-length field). KISS-Announce 6.3-0003 is rewritten (it said "exactly 32 bytes"); the field is the same in an availability record (6.3-0005), a contract-query request and a response identity block (6.4-0001, 6.4-0011), so Synth's provision frames change with it. A reader declines a length outside `[8, 64]` (`RevisionHashLenOutOfRange`) before reading and a short input (`Truncated`); equality (6.3-0007) is over the whole value and two values of different length differ; "highest revision" (6.4-0012, Synth 6.3-0005) orders bytes lexicographically with a proper prefix first. 6.3-0012 retires `list_version` 2 as it did 1 (a v2 record has no length byte, so reading it as v3 desynchronizes every later record). Informative rule stated in 6.3-0003: no other field changes width; a fixed-size record stays fixed where records must be indexable, and another field takes this pattern only where a measured cost justifies it. A 32-byte hash is written as `20` then 32 bytes, so an existing provider's value is unchanged and gains one byte. Code: `RevisionHashLenOutOfRange`, `MIN/MAX_REVISION_HASH_LEN`, `read_revision_hash`/`write_revision_hash`, `revision_hash: Vec<u8>` in `AvailabilityRecord`, `Identity` and `VerifyLedger`, `LIST_VERSION = 3`; corpus `announce_vectors.json` regenerated; goldens in `announce_golden`, `synth_handshake_availability`, `synth_request_decline`, `synth_decline_taxonomy` re-stamped; `test_announce_revision_hash_is_32_bytes` becomes `test_announce_revision_hash_bounded_length` (8, 32 and 64; lengths 0, 7 and 65; truncation; the identity block). **Readers:** Announce, Synth and Fuel/Baracuda/Unpopped codecs write and read the length byte, bump `list_version` to 3, decline 1 and 2, and regenerate their goldens.
- **Spec (Announce, additive): KISS-ANNOUNCE-7.2-0013, the handshake does not negotiate an op vocabulary** (R1.24 Q1 A, KISS#10; the same CireSnave answer, which came after he re-opened Q1 on 2026-10-26). No Announce frame carries an op list; `SPEAKS_OPS` says only that a side speaks Ops; an unknown op is resolved on the consumer's side by its reference decomposition (Ops 7.3-0001), and a reader MUST NOT decline a record or a handshake because its `op_identity` is unknown; a provider-private op spelling is an adapter, not a second namespace. Backed by `test_announce_op_vocabulary_not_negotiated`. R1.24 Q2, Q3, Q5, Q6 and Q7 landed earlier (0.6.1 to 0.6.5).

## 0.9.3 — 2026-11-07 (number proposed; the PM allocates at gate time; BREAKING wire, DRAFT; part of the 0.9.0 batch, based on main)

- **BREAKING (OpAttrs layout, pre-1.0 so the second number moves): `softmax`, `log_softmax`, `rms_norm` and `layer_norm` take a `norm_axes` axis mask, not a single `norm_axis`** (Ops Appendix D.11 (i); CireSnave 2026-11-07, verbatim: "PyTorch's normalized_shape allows LayerNorm over several trailing axes.  As such, Unpopped's IR must as well.  If Unpopped's IR can express that then KISS must have the ability to decribe it at the seams where it applies." and, choosing the encoding, "391: B"). The field is a `u16` LE in exactly the §6.19-0020 `reduce_axes` encoding (any non-empty subset; `0xFFFF` every axis, `0xFFFE` the lone trailing axis of a rank > 1 operand, otherwise the subset mask), so the four blobs go from one byte to two (6.19-0031). 6.13-0008 states that several axes are taken together (the statistics over all selected axes at once) and that `gamma`/`beta` have the normalized sub-shape (the selected axes' extents in ascending axis order, contiguous or not), presented in the frame with stride 0 elsewhere. Goldens: `softmax` rank 2 last axis `FE FF`; `layer_norm` axes `{1,2}` rank 3 `06 00`; `rms_norm` axes `{0,2}` rank 4 `05 00`; all axes `FF FF`. Code: `encode_norm_axes`, `normalized_sub_shape`, `norm_param_offset`, `layer_norm_ref`; the Ops lint (`tools/kiss_ops.py`) and its test follow the new cell; corpus `opattrs_vectors.json` and `opattrs_value_vectors.json` (180 to 212) regenerated; harness 506 to 507 (6.13-0008 is now backed). **Readers:** decode the four schemas as a `u16` axis mask, apply the joint-statistics and sub-shape rules; Unpopped's SKU vocabulary already uses a suffix-axis bitmask. No `structure_key`, Grammar or Contract byte moves.
## 0.9.2 — 2026-11-07 (number proposed; the PM allocates at gate time; BREAKING wire, DRAFT; part of the 0.9.0 batch, based on main)

- **BREAKING (shape-expression vocabulary, pre-1.0 so the second number moves): a `Max` operator in the `DimExpr` size expressions, the zero clamp** (board 358; CireSnave verbatim: "358: A"). `BinOp` gains `max` (6.20-0002), tag `0x0C` in the §6.20-0005 tag space, serialized exactly as `Add` (6.20-0012). `Max(e, Const(0))` keeps a computed size non-negative, so the window output extent of 6.13-0010 is `Max(Add(Div(Sub(Add(n, 2p), D), s), 1), 0)` and "no window fits" is `0` and never negative (input 2, window 8, stride 1, dilation 1, padding 0 is `-5` before the clamp, `0` after; the board text quoted `-4`, which is not what the 6.13-0010 formula gives for those values). A gap in either operand is a gap. Code: `Dim::Max`, `TAG_MAX`; tests `test_shape_expr_max_clamp` and a grid test of the window extent written in the vocabulary against the closed form; harness +1. **Readers:** accept tag `0x0C` (a core reader declined it before) and evaluate `max`; no existing blob changes. Unpopped (#214) waits on this.
## 0.9.1 — 2026-11-07 (number proposed; the PM allocates at gate time; BREAKING wire, DRAFT; part of the 0.9.0 batch, based on main)

- **BREAKING (OpAttrs layout, pre-1.0 so the second number moves): `keepdim` and `stability` become real flags; `argmax`/`argmin` gain a `tie_rule`; five more reduction-family ops become carriers** (Ops Appendix D.11 (h) and R1.19; CireSnave 2026-11-07: "Make both real flags now.  I know it's more work across the board but it allows substantially more flexibility both now and in the future.", then Q1 a, Q2 rank 0, Q3 agree, Q4 a, Q5 "add the three-value enum", Q6 a). `keepdim = 0` removes the reduced axes (rank drops; all axes gives rank 0), `keepdim = 1` is today's behaviour (6.11-0008); `stability = 0` admits any tie order (6.11-0007); `argmax`/`argmin` carry `keepdim` then `tie_rule` `{1 lowest (default), 2 highest, 3 any}` (6.11-0021, 6.19-0044, 6.19-0045); `reduce_mean`, `reduce_norm2`, `logsumexp`, `any`, `all` become carriers of `reduce_axes` then `keepdim` (6.19-0043, 6.19-0036 shrinks to the scans). Defaults stay `1`, so every existing blob keeps its bytes and meaning; the carrier set grows 19 to 26. Classify: no key field; a `keepdim = 0` op is presented through its keepdim view (6.6-0009 and example (c) say so). Code: `reduce_output_shape`, `sort_network_conforms`, `arg_extreme`, `TieRule`, `encode_reduction_family`, `encode_arg_reduce`; the value-vector `keepdim` special case is gone; corpus `opattrs_vectors.json` (26 carriers) and `opattrs_value_vectors.json` (180 to 252 vectors) regenerated; harness 506 to 511. **Readers:** accept `keepdim = 0` and `stability = 0` (a `0` was rejected before), decode the seven new schemas, implement the rank-dropping shape rule and the tie rules; the multi-axis `norm_axes` change (D.11 (i)) is NOT in this entry.
## 0.9.0 — 2026-11-07 (number proposed; the PM allocates at gate time; BREAKING wire, DRAFT; part of the 0.9.0 batch)

- **BREAKING (wire, pre-1.0 so the second number moves): one `Source` node kind carries the six non-input scalar-source leaves** (board 361 and 376; R1.15, KISS#411). Grammar: new node kind `Source { tag, payload }` with the closed tag set `{1 const, 2 param, 3 coord, 4 reduced, 5 extent, 6 reduced_count}` (6.4-0013), its record `kind = 0x02` (6.8-0014), `input(i)` stays `Bind`; **the in-band frozen-shape schema version moves 1 to 2** (6.8-0013), so every Grammar golden re-stamps. Contract: 6.4-0009 and 6.11-0007 add `Source{<tag>; <source_attrs>}`. Ops: 6.12-0001/-0002 name the carriage, and a `const` keeps its exact bits (a NaN payload, a subnormal, a signed zero). Extension rule: a further leaf needs a Ops clause and a new appended ordinal; an unknown tag is a typed decline. Code: `SourceLeaf`, `Node::Source`, `ParsedNode::Source`, `render_source_node`; corpus `grammar_vectors.json` gains S1..S6 (the NaN-payload `const` and one per other leaf). New tests `test_grammar_source_leaf_kinds`, `test_grammar_wire_source_record_layout`, `test_grammar_extract_targets_param_leaf`; harness 506 to 509. **R3.18 (CireSnave 2026-11-07, verbatim: "I'm going to guess the intent for that was A...but that's my best guess."):** the scalar-bearing node is the param leaf (the `Source` node tagged `param`); an extract record must end at one and its `param_slot` equals the leaf's `index`, else a typed decline (6.4-0014; `param_leaf_path` derives the canonical path). **Readers:** every Grammar reader accepts stamp 2 and kind `0x02`, declines an unknown tag, and re-stamps its goldens; every Contract reader parses `Source{…}` nodes in `op_dag`. No `structure_key`, OpAttrs or Classify byte moves.
## 0.8.2 — 2026-11-07 (number proposed; the PM allocates at gate time; docs only)

- **Docs: `docs/union-coverage-master.md`, the KISS verdict column for Unpopped's union master list** (CireSnave 2026-11-07 via the PM). Informative, no spec or byte change. One row per Unpopped grid id (A1..H6, 46 rows plus the new C4b and F9), each EXPRESSED / BY COMPOSITION / NEEDS / NO WAY / SCHEDULE-ONLY with the clause cited; options for every NEEDS row (F3 accumulator precision, G3 cast, G4 fma, D4 combiner and tuple state, C4/C4b fill and padding, F4/F7, F9). Replaces `union-coverage-unpopped.md` as the view once the Unpopped lane confirms the row mapping. Also in this docs PR: `docs/options-r5-7-multi-axis-norm.md` (B mask, ruled "391: B" and built in #779), `docs/design-board-380-squeeze-unsqueeze.md`, `docs/design-board-378-output-layout-forms.md`, and `docs/plan-interface-crates-kiss-formats.md` (board 295, the plan for FireLine).

## 0.8.1 — 2026-11-05 (number proposed; the PM allocates at gate time; BREAKING spec, HELD for the sk7 batch; stacked on #724 (0.8.0))

- **BREAKING (spec, pre-1.0 so the second number moves): the F1 ops, option B** (union-coverage finding F1, ROADMAP R5.7, board 304; the PM's approval 2026-10-29: add `cast` and `concat`, remove `transpose` and `unsqueeze`, "one way to say one thing"). **HELD with the `sk7` batch.** Ops: `cast` is a new primitive-floor conversion atom (new §6.21, clauses 0001-0004: one operand, same shape, destination from OpAttrs; one rounding of the exact value in one of four directions; a saturation attribute `none`/`clamp`; fp8 and MX destinations accept nearest-even and clamp only; the cases Appendix D item 12 leaves open are not pinned) and `concat` is a new structural access atom (6.11-0020: pure data movement, bits preserved). The floor grows by two (6.3-0001, §2.7 catalog). OpAttrs: carriers `cast` (`target_dtype`, `rounding`, `saturation`) and `concat` (`axis`); two new frozen enums `cast_rounding` and `cast_saturation` (6.19-0041, 6.19-0042); the carrier set is now 19. Shape rules: `cast` is `SameAs(0)`, `concat` sums the axis extent (6.20-0011). **Removed:** `transpose` and `unsqueeze` are no longer named by the shape oracle (6.20 preamble); 6.20-0011 states that no such op exists and that a transposed or axis-inserted operand is a stride and role-hint view (a consumer or producer that minted either op token must stop). 6.16-0003 gains the exception for a `cast` that names another rounding mode. Appendix D item 12 records the open values for CireSnave (NaN into a no-NaN format, NaN into an integer, out-of-range float into an integer, overflow into an IEEE float, `bitcast`, `cast` into `bf16` with a non-nearest mode); the recommendations there are Unpopped's implemented behaviour (#144) and are not normative. Code: `cast.rs` (reference rounding, saturation and declines), `concat_f32`, `encode_cast`/`decode_cast`/`encode_concat`/`decode_concat`, generic OpAttrs encoder fields; corpus: `op_manifest.json`, `opattrs_value_vectors.json` (167 to 180 vectors), `opattrs_vectors.json`. New tests in `tests/cast_atom.rs` and `tests/structural_access.rs`; harness 483 to 490, untested 393 to 394 (6.21-0004 is a negative rule, recorded). No `structure_key` field moves; the OpAttrs bytes of existing ops are unchanged.

## 0.8.0 — 2026-11-05 (number proposed; the PM allocates at gate time; BREAKING wire, HELD, batch with the other sk7 changes; based on main)

- **BREAKING (wire, pre-1.0 so the second number moves): the `structure_key` bump `sk6` to `sk7` for one change, `MAX_OPERANDS` 8 to 16** (CireSnave 2026-10-29: "Raise the limit", via the PM [TASK]; asked for by the Unpopped lane for a 9-operand causal conv1d, union-coverage table Flag 1). **HELD: do not merge or publish alone; the PM batches `sk7` with the other key-affecting changes (padding low/high, matmul attrs, the cast options) and says when the batch is closed.** Classify 6.4-0002 (`MAX_OPERANDS` MUST equal 16; test renamed `test_classify_max_operands_is_16`), 6.4-0003 (`STRUCTURE_KEY_VERSION` 7, prefix `sk7`), 6.7-0002, 6.7-0014 (the `sk6` retirement policy: no `sk6` decoder in the reference, a bounded `sk6` arm MAY be kept through `sk7`) and every Appendix token move; Ops 6.19-0037 co-versions the OpAttrs `MAX_OPERANDS` to 16 (no OpAttrs byte changes; `index_operand` now ranges `0..15`). Code: `SCHEMA_VERSION = 7`, `MAX_OPERANDS = 16` in `structure_key.rs`, `opattrs.rs`, `opattrs_value.rs`. Corpus regenerated (`structure_key_vectors.json`, `structure_key_derivation_vectors.json`, `contract_vectors.json` golden bytes and crc, `dtype_manifest.json`); every token changes only in its prefix. New vectors: positives at 9 and 16 operands (a reader capped at 8 or at 15 fails), declines at 17 operands and a persisted `sk6` token. Per-vector list: `docs/sk7-vector-changes.md`. **Consumers:** re-vendor, emit `sk7`, accept 9 to 16 operands, decline 17; anything persisting an `sk6` token re-derives (the change moves no field, but do not assume it). `envelope_version`, `contract_version` and `list_version` are unmoved.

## 0.7.13 — 2026-11-04 (number proposed; the PM allocates at gate time; based on main)

- **Docs only (no spec text, no bytes; ROADMAP R1.13 and R1.19, KISS#316 and #426; CireSnave boards 378 and 380, 2026-11-04 via the PM: widest expressibility):** `docs/options-r1-13-output-layout-guarantee.md` (Fuel `layout_guarantee` measured against KISS and Unpopped's layout types; seven forms; recommend a closed-sum field in Guarantees with an extension rule) and `docs/options-r1-19-axis-dropping-reductions.md` (a cited survey of keepdims across NumPy, PyTorch, ONNX, Triton, TVM, XLA, MLIR, with five rows marked unverified; recommend `squeeze`/`unsqueeze` primitives plus a non-primitive `reduce_drop`).

## 0.7.12 — 2026-11-04 (number proposed; the PM allocates at gate time; based on main, 0.7.11 is #772)

- **Docs only (no spec text, no bytes; ROADMAP R1.22, KISS#424; CireSnave board 379 "1", 2026-11-04 via the PM):** `docs/design-r1-22-bind-time-obligations.md`, the design for a bind-time obligation class, explicit reader obligations and the instrument (a `bind` reference plus a `bind_vectors.json` family as Modality 4 with an input environment). Maps FDX's four realize-time checks to KISS obligations; draft clause text only, staged as design note, then clauses, then instrument.

## 0.7.11 — 2026-11-04 (number proposed; the PM allocates at gate time; based on main)

- Corpus bytes, provenance member only (CireSnave 2026-11-04 via the PM, board 377 "Fix now"; KISS#218; ROADMAP R1.28): `dtype_manifest.json` and `op_manifest.json` now say `generated_from` = the tool that emits them (`tools/kiss_dtypes.py`, `tools/kiss_ops.py`, each with its `--emit-manifest` command) instead of the spec file they read, completing what 0.6.19 did for the two structure-key vector files. `generated_from` is part (c) PROVENANCE under KISS-CONFORM-6.3-0010: no entry, count or schema member moves, and a consumer may not rely on the value. Regenerated with the two tools; the delta is exactly that one line in each file. Vendors (Fuel, Baracuda, Unpopped, Vulkane, kiss-ref) re-vendor the two files and update any hash pin. ROADMAP R1.28 drops its stale `[wait: #218 byte move]` (the byte move landed in 0.6.19, #713).

## 0.7.10 — 2026-11-03 (PM-allocated)

- **Docs:** `HANDOFF.md` WAIT lines rewritten in `lane-restart` format (`WAIT: <event> | check: <cmd> | wake: <UTC>`) so `lane-restart waits` parses and arms them. No spec or wire change.

## 0.7.9 — 2026-11-01 (number proposed; the PM allocates at gate time; based on main)

- **Docs:** `HANDOFF.md` rewritten for the 0.7.8 state (R1.27 done; WAIT lines for board 361/358, the sk7 batch, and the 2026-11-08 `OPS-6.3-0002` ratification; the full conformance `cargo test` named as a push gate). No spec, corpus or wire change.

## 0.7.8 — 2026-11-01 (number proposed; the PM allocates at gate time; based on main)

- **Clause defined + test (ROADMAP R1.27):** `KISS-CONFORM-6.5-0011`, the capability half of the RFC's Pattern B, was cited by two shipped tools and `rfcs/` and defined nowhere in `spec/`; it is now defined (RFC text verbatim; the RFC allocation is marked landed) and `KISS-CONFORM-6.5-0016`'s "allocated and not yet defined" sentence points at it. New test `test_conform_harness_negative_controls` (cross-platform, CPU): for each of the three comparators (exact-byte, ULP-tolerance, order-invariant) an independently written correct candidate is accepted everywhere and a deliberately incorrect one (zero-sign normalising add; a large-argument `exp` off by declared-bound+1 ULP; a sum dropping its last element) diverges on **exactly** the inputs violating the pinned behaviour, a control showing it does not diverge elsewhere; a fourth comparator class breaks the build until a control exists. Mutation-checked: exact-byte compare by float equality, ULP bound +2, and order-invariant tolerance x1e6 each turn it red. Scope stated: the comparator layer, not the Windows-gated foreign-C legs. Floor harness 498->499, clauses 1007, test fns 862. No corpus or wire change.

## 0.7.7 — 2026-11-01 (number proposed; the PM allocates at gate time; based on main)

- **Clause re-quantification (ROADMAP R1.27, KISS#229):** `KISS-EMIT-6.3-0004` quantified the §6.5 neutrality audit over the *operator*, but the counterexample is dtype-shaped (`+` renders for `f32` and not for `c64`/`c128` on the same C-family target, where the carrier is a struct), so the audit could only record something false or something over-broad. The audited unit is now the **(operator, operand dtype) pair**: a pair is driver-may-spell only after the audit proves it identical on every claimed target where it applies, else emitter-must-supply. Per the editor's analysis and kiss-ref's cosign on #229: a further divergent axis joins the key rather than leaving the decision exempt (no enumerated tuple), and `KISS-EMIT-6.5-0001` requires the manifest to record **identical / not identical / not applicable** per pair and claimed target, *not applicable* explicit and distinct from *not identical* (never by omission). The `c64`/`c128` × C-family case is recorded as a known negative entering the audit. `6.4-0005`, `6.5-0002`, §2.3 and §2.5 are aligned. `test_emit_infix_operators_gated_on_audit` and `test_emit_neutrality_audit_manifest_is_freeze_precondition` gain assertions on the new text (both fail on the 0.7.6 wording). No corpus or wire change; the audit itself is still unperformed.

## 0.7.6 — 2026-11-01 (number proposed; the PM allocates at gate time; based on main)

- **Clause re-scope (ROADMAP R1.27, KISS#500, KISS#512 §3.6):** `KISS-OPS-6.3-0002` bound "every conforming consumer" to the 43-op floor while ops.md never defined the term. It now binds a party that **claims conformance to KISS-Ops as a consumer of op-semantics (evaluate)**, per umbrella §3.6; ops.md §3 gains a *Consumer of op-semantics* entry; a pure wire parser or a partial evaluator making no such claim is outside it, and non-recognized non-primitive ops are still resolved by decomposition (§6.14-0004). **Membership basis is by claim: PM provisional, awaiting architect ratification**, so a reversal is a visible spec amendment. The umbrella §3.6 "until then" sentence is updated. Test status unchanged (`untested`, UNBACKED). No corpus or wire change.

## 0.7.5 — 2026-11-01 (number proposed; the PM allocates at gate time; based on main)

- **Clause (ROADMAP R1.27, KISS#260, architect ruling A):** `KISS-CONFORM-6.13-0002` obliged proof that "the two" `SeamHello` reference seeds are byte-identical while KISS-Announce schedules them to converge to one, so the clause became unsatisfiable (or a self-comparison) on convergence. It is re-anchored on the property: at least two implementations meeting the freeze gate's dissimilarity bar (umbrella §5.3, defined there, not restated) reproduce the envelope byte-identically via golden hex; the two seeds are the current instances, and their frozen bytes in `conformance/SEAM-SEED-ATTESTATION.md` are the reference after convergence. The other limbs (Appendix-B checklist, foreign reader, negative vectors) are untouched. Honest consequence: discharging it needs a second implementation meeting the bar, which is the existing foreign-reader blocker; the clause stays `blocked` and the UNBACKED note says so. No corpus or wire change.

## 0.7.4 — 2026-11-01 (number proposed; the PM allocates at gate time; based on main)

- **Clause wording (ROADMAP R1.27, KISS#194):** `KISS-CONTRACT-6.8-0005` said the `audited_status` derivation "reads" `bit_stability`, a dependency §6.8-0009's rule never had (it keys on a named `reference_function` and a declared bound). Settled as loose drafting: the derivation MUST NOT set the field and takes no input from it. The reference `derive_audited_status` already behaved so; `test_contract_audited_derivation_rule` now asserts it (the derived value is the same across all three `bit_stability` values, on both arms), and mutated to read the field it fails. Binds a contract-reading implementation's derivation only; no corpus or wire change.

## 0.7.3 — 2026-10-31 (number proposed; the PM allocates at gate time; based on main)

- **Clause (ROADMAP R1.16, KISS#413; PM picks 2026-10-31: K1, D1, defect-2 fix):** `KISS-CONTRACT-6.8-0012` now (1) names the schedule: `|max partial sum|` is the maximum absolute running partial of the §6.17-0009 reference evaluation itself, not the candidate's schedule and not a supremum; (2) requires a calibration record (method, corpus, margin of at least 1) for each declared `k(S,A)`, pinning that it exists and never a value, and not a contract field; (3) states that a zero band is exact equality. New `conformance/tests/accumulator_zero_band.rs` runs the zero-band argument (zero ascending partials imply zero inputs, incl. subnormals) for f32 and f64 sums over every sequence of length 4 or less from a 16-value pool, with a flush-to-zero control where the claim is false; born red against the wrong claim (2770 counterexamples, first a lone subnormal). The clause stays `untested` (UNBACKED note now PARTIAL; the test does not cite it). Comparator semantics only; no corpus or wire change. Options note `docs/options-r1-16-reassociation-band.md` records the choices; K3 stays the fallback if kiss-ref's data show K1 cannot be calibrated stably.

## 0.7.2 — 2026-10-31 (number proposed; the PM allocates at gate time; based on main)

- **Clause (ROADMAP R1.15, KISS#412):** `KISS-CONTRACT-6.4-0011` forbade one verdict for a surfaced shape gap and required none, so a two-valued check (Fuel's `shape_consistent`, and this reference's own, which returned `true` for a gap whatever the declared shape) satisfied it. It now states the verdict: **undetermined**, neither inconsistent nor verified, with three outcomes the interface must be able to express. Reference: `ShapeVerdict` and `shape_verdict` added; `shape_consistent` now means *verified* (a gap is `false`). `test_contract_output_shape_consistency` now asserts the verdict over four different declared shapes against a gap (the declared shape is never read on that arm); mutated to return Consistent for a gap, it fails. Binds a consumer's shape check; no corpus or wire change. R1.15's other half (KISS#411, how the seven §6.12 leaves are represented) is NOT done as a clause: the choice changes the serialized `op_dag` bytes and waits on a ruling. Options note `docs/options-r1-15-scalar-source-leaf-representation.md` (recommendation: leaf tokens as `Op` nodes, no new node kind).

## 0.7.1 — 2026-10-31 (number proposed; the PM allocates at gate time; based on main)

- **Docs only:** ROADMAP R1.27 no longer lists a top-level key-set pin for `structure_key_vectors.json` as open: `test_reference_artifact_normative_surface_is_declared` (KISS-CONFORM-6.3-0010) already classifies all 21 top-level members and fails on an unclassified or phantom one. No clause, corpus or code change.

## 0.7.0 — 2026-10-31 (number proposed; **Breaking** pre-1.0, so the second number moves; the PM allocates at gate time; based on main)

- **New wire messages and clauses (ROADMAP R1.33, R1.36; CireSnave board 355 "D"):** KISS-Announce section 6.6 adds the device-query protocol: `DVRQ` request, `DVRS` response, `DVDC` decline, FEAT bit 35 `DEVICE_QUERY`, and the normalised per-device record (opaque `device_id`, `target`, `store_dtypes`, `compute_dtypes`, accuracy records keyed `(op, math_fidelity, dtype)` with a `max_ulp`). Kernels keep declaring their dtype sets; effective support is the intersection (KISS-ANNOUNCE-6.6-0009) and a kernel looser than its device's bound under the same key is declined (6.6-0010). A reader declines a record that contradicts itself (accuracy for a dtype the device does not compute on, compute outside store, a spelling outside the Classify table, a non-canonical set). KISS-ANNOUNCE-7.2-0012 assigns bit 35; 6.2-0014 and 6.2-0016 now count eight messages. **Byte-altering:** three new frames, one new capability bit, and `announce_vectors.json` gains three golden frames (eight total); an existing speaker that does not advertise bit 35 is unaffected on the wire. `conformance/src/device_query.rs` is the reference codec; `docs/device-capability-survey-2026-10-31.md` is the per-backend documentation check (CUDA, Vulkan, OpenCL, SYCL, HIP verified in part; Metal and CPU UNVERIFIED). README figures re-derived (clauses 1006, harness 498, test fns 859, Announce 59 of 96); harness floor 487 to 498.

## 0.6.55 — 2026-10-31 (number proposed; the PM allocates at gate time; based on main)

- **Docs only:** HANDOFF rewritten for the R1.32-R1.37 work, the sycl namespace, `KISS-OPS-6.13-0010/-0011` and `KISS-CONFORM-6.5-0016`; board 355 (R1.33/R1.36 carrier) recorded as unruled. No clause, corpus or code change.

## 0.6.54 — 2026-10-31 (number proposed; the PM allocates at gate time; based on main)

- **Clause (ROADMAP R1.27, first item):** `KISS-CONFORM-6.5-0016` (an enumeration that cannot complete is an error, never a silently empty or truncated result) was cited by `test_conform_sweep_incompleteness_is_surfaced` and defined nowhere in `spec/`; its text was allocated in `rfcs/derive-and-discriminate-2026-08-08.md`. It is now defined in `spec/conform.md`, verbatim, apart from the cross-reference to 0011, marked `ALLOCATION LANDED` in the RFC. That test's `Backs[enforced]` line named `KISS-CLASSIFY-6.5-0011` (the index-width clause) by mistake and now names 0016. `KISS-CONFORM-6.5-0011` (negative controls for the harness) stays allocated in the RFC, undefined: no test of it exists. Binds the suite's instruments, not a seam consumer; no corpus or wire change. Harness-tested 486 to 487, clauses 994 to 995.

## 0.6.53 — 2026-10-31 (number proposed; the PM allocates at gate time; based on main)

- **Clauses (ROADMAP R1.37, CireSnave board 345 "B"):** `KISS-OPS-6.13-0010` pins the pooled window view's output extent per axis, `⌊(n + 2p − D) / s⌋ + 1` with `D = d·(k − 1) + 1` (0 when no window fits; a zero `window_size`, `stride` or `dilation` is not expressible), and `KISS-OPS-6.13-0011` requires every output window to have at least one in-bounds tap: a condition over the window attributes and the operand extent, exact for all shapes (the attribute-only bound `2·p ≤ k` is not, at dilation above 1). A violating shape is not expressible: a producer MUST NOT write it, a reader MUST decline it. No OpAttrs byte moves. Tests `test_ops_window_output_extent` and `test_ops_window_overlap_declined` hold the closed form (`conformance/src/window.rs`) against a brute-force scan over 12 x 6 x 4 x 4 x 12 axis shapes, with the `n=1, k=2, d=2, s=1, p=1` negative control declined at window 0. README figures re-derived (clauses 994, harness 486, test fns 848).

## 0.6.52 — 2026-10-31 (number proposed; the PM allocates at gate time; based on main)

- **Docs only:** `docs/options-r1-36-37-accuracy-and-window.md`, the options notes with recommendations for ROADMAP R1.36 (guaranteed-accuracy declaration: a provider-level record keyed by op, MathFidelity mode and dtype, with a floor rule against kernel Guarantees) and R1.37 (window overlap). Finding for R1.37, by brute force over small shapes (scratch script, assumed output extent, which `spec/ops.md` does not state): `2*pad <= window_size` leaves no empty window at dilation 1 but 12 counterexamples at dilation above 1, so the exact rule needs the operand extent. No clause, corpus or code change.

## 0.6.51 — 2026-10-31 (number proposed; the PM allocates at gate time; based on main)

- **Docs only (ROADMAP R1.36, R1.37):** the two rows from CireSnave's board-338 Q4 and Q5 rulings: (Q4) a declaration format for guaranteed accuracy per op and precision mode, by backend and per kernel through a backend (KISS defines the format, never the numbers); (Q5) the window-overlap rule, a pool/`im2col` window must overlap at least one real input element, violating shapes not expressible. Each is options-first; no consumer MUST without his word. No clause, corpus or code change.

## 0.6.50 — 2026-10-31 (number proposed; the PM allocates at gate time; based on main)

- **Docs only (ROADMAP R1.35):** a row for the finding from the R1.32 options note: the op-family tag is normative (KISS-OPS-6.1-0003) but is not the move/compute class, and the class of `neg`/`abs` depends on the dtype kind (float sign edit versus integer wrapping arithmetic). The R1.32 options note is refined to class per (op, dtype kind). No clause, corpus or code change.

## 0.6.49 — 2026-10-31 (number proposed; the PM allocates at gate time; based on main)

- **Docs only:** `docs/options-r1-32-34-seam-mechanisms.md`, the options note with a recommendation for ROADMAP R1.32 (move/compute classification), R1.33 (backend dtype-compute declaration) and R1.34 (contract vector width). Findings: the ops catalog's family column is not the move/compute class (`neg`/`abs` are filed `arithmetic`); a per-dtype Announce bitset does not fit the 16 core FEAT bits; a width already exists as the derived per-operand `vL` (Classify 6.5-0009) plus the contract's `count_unit`, with no clause relating the two. No clause, corpus or code change; every option that binds a consumer or moves wire bytes waits for CireSnave.

## 0.6.48 — 2026-10-30 (number proposed; the PM allocates at gate time; based on main)

- **Docs only (ROADMAP R1.32-R1.34):** three design-first rows from CireSnave's board-338 ruling: (1) specify which base operations only move bits and which compute, (2) a mechanism for a backend to declare the dtypes it can compute on, (3) a mechanism for a kernel contract to state its vector width. Each row is an options note with a recommendation first; no consumer MUST without his word; KISS states no list of backend capabilities and no width value. Q4 and Q5 of the Unpopped seams note are still his and get no row. No spec, corpus or code change.

## 0.6.47 — 2026-10-30 (number proposed; the PM allocates at gate time; based on main)

- **Namespace, additive; not Breaking:** registers `sycl` (status `registered`, maintainer bonefish) in `conformance/registry/namespaces.json` and adds the maintainer-owned annex `spec/namespaces/sycl.md` (grammar `sycl:spir64` | `sycl:intel-gpu-<arch>`, 36 tokens, `-` admitted by KISS-CLASSIFY-6.8-0005). Informative about status: nothing produces `sycl:` tokens yet; the 6.8-0014 witness proves reachability of a token only and no admitted-set claim is made (`sycl:spir64` beside a device token is unmeasured). KISS pins only the grammar and the match rule (6.8-0004); the token set is Bonefish's (`bonefish-sycl-emit` `TOKENS`). `ArchSku` is the Unpopped lane's call. No clause, test or corpus change.

## 0.6.46 — 2026-10-30 (number proposed; the PM allocates at gate time; based on main)

- **Docs only:** `HANDOFF.md` rewritten for the KISS lane (state after #738-#743: the corpus bundles `ops-ulp-edge.json` and `ops-move-wide-nan.json`, R3.18, R5.19, the Unpopped seams ruling, the target-token ruling, the 2026-11-01 issue sweep). No spec, corpus or code change.

## 0.6.45 — 2026-10-30 (number proposed; the PM allocates at gate time; based on main)

- **Corpus, additive, informative; NO consumer obligation; not Breaking** (PM ruling on the Unpopped normative-seams Q1, move/compute boundary; stays derived per implementation, no new MUST): new `conformance/corpus/ops-move-wide-nan.json`, minted by `kiss_mint --write` (the other bundles regenerate with no diff): 16 exact-byte cells, `neg`/`abs`/`copysign` on a signaling NaN, a rich-payload quiet NaN and a negative quiet NaN, plus one finite control, at `f32` and `f64`. It is the wide counterpart of `ops-narrow-move-nan.json` (which carries only the narrow floats), so the MOVE side of the boundary sits beside the compute side already in `ops-transcendental-nan.json` (a signaling NaN through `exp`/`log`/`sin` yields a quiet NaN, 6.16-0010). Checked by `conformance/tests/mint_move_wide.rs` against a typed-integer sign-edit model and for discrimination (the signaling-NaN cells differ from a quieted result by the quiet bit); mutation: a `neg` that also sets the f32 quiet bit fails it at tc 1 (left 4290772993, right 4286578689). **Not carried, and why:** KISS-OPS-6.16-0011 (a reduction with a `post`, a row-reduction with an epilogue, traced to the observable output) needs a composite cell shape; a cell has one scalar input per role and a fold needs a vector. 6.16-0009's own text is about the narrow floats; the wide cells rest on 6.8-0010(a) (a moved NaN is exact-byte), which is a reading, not a clause on f32/f64 sign edits. Nothing in the spec requires a consumer to run the file. Consumers re-vendor the corpus once at the sk7 close.
## 0.6.44 — 2026-10-30 (number proposed; the PM allocates at gate time; based on main)

- **Corpus, additive; NO consumer obligation; not Breaking for a conformance consumer** (Part of KISS#20 item 3, ROADMAP R1.29; PM ruling C): new `conformance/corpus/ops-ulp-edge.json`, minted by `kiss_mint --write` (now twelve bundles; the other eleven regenerate with no diff): 56 `ulp_distance(a, b)` cells (14 edge pairs at each of `f16`, `bf16`, `f32`, `f64`) expecting a `u64`, the cells minted through `ulp_key` and checked by `conformance/tests/mint_ulp_edge.rs` against an independent signed-integer model (the check fails when `ulp_key` is replaced by the raw pattern: `a=0x8000 b=0x0`, left 32768, right 1). NaN is not in the file (no key). **Nothing in the spec requires a consumer to run the file**; an informative note after KISS-CONFORM-6.8-0002b says so. Whether a SHOULD follows waits until Fuel, Baracuda and Unpopped have adopted it; #20 stays open until Fuel confirms it consumes it. Consumers re-vendor the corpus once at the sk7 close.

## 0.6.43 — 2026-10-30 (number proposed; the PM allocates at gate time; based on main)

- Docs only (no spec text, no bytes): ROADMAP R5.19, the `lint:kiss_sidecar` ledger-category row split out of R5.6 (PM). It records why `kiss_sidecar.py` credits no clause today (no `--emit-coverage`) and why crediting 6.2-0004 / 6.1-0007 would overstate (each is half enforced).

## 0.6.42 — 2026-10-30 (number proposed; the PM allocates at gate time; based on main)

- Docs only (no spec text, no bytes): ROADMAP R3.18 writes up the gap the G5 options note found (Grammar has no definition of a scalar-bearing node; blocked by R1.25) as the prerequisite row for any G5 vector code (PM ruling 2026-10-30).

## 0.6.41 — 2026-10-30 (number proposed; the PM allocates at gate time; based on main)

- Docs only (no spec text, no bytes): `docs/options-r3-10-g5-extract-vector.md`, the options note for Appendix A.1 vector G5 (ROADMAP R3.10; PM ruling: a design note first, not code). Four options (wire-level G5 without a scalar vocabulary / wait for R1.25 / least-path derivation in the codec plus an independent check / demote G5 to prose); recommends the first. States what was not checked (the op catalog, the consumers' extract emission, the decoder's path handling).

## 0.6.40 — 2026-10-30 (number proposed; the PM allocates at gate time; based on main)

- **Spec, informative text only; no normative clause changes; not Breaking for a conformance consumer** (ROADMAP R3.10; PM ruling A): Appendix A.1 vector G3 (tag equality) said one authoring omits `axis` and relies on "its KISS-Ops default of `0`". KISS-OPS-6.19-0027 gives `gather` **no `axis` default** (`axis` and `index_dtype` are mandatory); the field that has a default is `oob_policy` (`skip`). **Corrected prose:** three authorings with `axis = 1`, `index_operand = 1`, `index_dtype = u32` differing in `oob_policy` (stated `skip` / omitted, resolving to `skip` / stated `clamp`); the `skip` tag's 37 bytes are now in the appendix. **Corpus (additive):** `grammar_vectors.json` gains `tag_vectors` with G3 (`rendered_vectors` is now G1, G3, G4; `unrendered_vectors` G2, G5); the `vectors` array and its bytes are unchanged, consumers re-vendor once at the sk7 close. Reference: `grammar::g3_tag_authorings`; test `test_grammar_g3_tag_vectors_match_appendix_a1` (fails when the `clamp` authoring is made to emit `skip`). The codec takes resolved values, so the omitted authoring equals the stated one by construction and default resolution (KISS-Ops-owned) is not exercised; the artifact says so. No errata rule was found in the repo (`git grep -i errata` is empty), so this entry is the record.

## 0.6.39 — 2026-10-30 (number proposed; the PM allocates at gate time; based on main)

- Docs only (no spec text, no bytes): `HANDOFF.md` rewritten as current state (2026-10-30): #731-#736 merged, #724/#725 held, the R3.10 G3/G5 question open.

## 0.6.38 — 2026-10-30 (number proposed; the PM allocates at gate time; based on main)

- Docs only (no spec text, no bytes): ROADMAP R3.10 states what was checked about Grammar G2/G3/G5 (declared, unrendered; G2 gated on the OpAttrs freeze).

## 0.6.37 — 2026-10-30 (number proposed; the PM allocates at gate time; based on main)

- **Spec** (additive; Part of KISS#20, ROADMAP R1.29): new `KISS-CONFORM-6.8-0002b` pins the ULP-distance function: the absolute difference of sign-magnitude total-order keys (`b | 2^(w-1)` when the sign is clear, `!b mod 2^w` when set), so `-0.0`/`+0.0` are 1 apart and a comparator that subtracts raw patterns (2^(w-1) across zero) is rejected. Reference: `ulp_key(width, bits)`; test `test_conform_ulp_distance_function` (goldens at f16/bf16/f32/f64; fails with 2^31 when the key is replaced by raw bits). The edge-case probe corpus half of #20 stays owed. harness 483 -> 484; no byte moves. **Not Breaking for a conformance consumer:** additive clause, no wire, byte, vocabulary or existing-clause change, so no `contract_version`/`list_version`/`sk` bump; a consumer whose ULP comparator already differences total-order keys is unaffected, and one that subtracts raw patterns was already wrong across zero and is now rejected by name (a new obligation on that consumer, not a change to anything it implements correctly).no byte moves.
## 0.6.36 — 2026-10-30 (number proposed; the PM allocates at gate time; based on main)

- Docs only (no spec text, no bytes): ROADMAP R1.14 marked done (#618) and R3.10 marked half done, with what was and was not checked (Grammar G2/G3/G5 rendering unchecked).

## 0.6.35 — 2026-10-30 (number proposed; the PM allocates at gate time; based on main)

- Docs only (no spec text, no bytes): `docs/kiss-ref-v4-delta.md` sizes the kiss-ref move from `sk5`/contract v3 to `sk6`/v4 (one vendored file differs, three dtypes, 3-5 lane-hours, best done at the sk7 batch close); ROADMAP R3.17.

## 0.6.34 — 2026-10-30 (number proposed; the PM allocates at gate time; based on main)

- Ledger notes only (no spec text, no bytes, no status change, floor unmoved; ROADMAP R5.6): the eight `UNBACKED.tsv` rows that said `#144 no sidecar` now say what exists (the nine sidecars, `kiss_sidecar.py --check` in CI) and what is still missing.

## 0.6.33 — 2026-10-30 (number proposed; the PM allocates at gate time; based on main)

- Docs only (no spec text, no bytes): ROADMAP R1.28 row no longer lists the derivability witness as open; KISS-CLASSIFY-6.8-0014 already requires it.

## 0.6.32 — 2026-10-30 (number proposed; the PM allocates at gate time; based on main)

- Docs only (no spec text, no bytes): new `SECURITY.md` with the portfolio "Supported versions" text (CireSnave 2026-10-29: the latest line is fixed, an older line only when the backport is small, no support period promised) and which spec versions `kiss-ref` validates (the vendored corpus: KISS 0.2.14 plus bundles to 0.2.26; the current line is not yet covered; the spec itself is a pre-freeze draft with no support promise).

## 0.6.31 — 2026-10-29 (number proposed; the PM allocates at gate time; based on main)

- Tooling only (no spec text, no corpus bytes; CodeRipper OPS-011 `cli-basics`, ROADMAP R3.16): the seven `emit_*_vectors` binaries and `kiss_mint` share `kiss_conformance::cli::basics`. `--version`/`-V` and `--help`/`-h` print and exit 0 with no side effects; an undeclared argument is a usage error, exit 2 (the emitters used to ignore it and exit 0). **`kiss_mint` no longer writes the corpus on a bare run** (it used to rewrite all eleven bundles on every start, even `--version`): it writes only under `--write`. Regenerate with `cargo run -p kiss-conformance --bin kiss_mint -- --write`; `PROVENANCE.md` and the `mint_*` tests' hint messages say so.

## 0.6.30 — 2026-10-28 (number proposed; the PM allocates at gate time; based on main)

- Docs only (no spec text, no bytes): `HANDOFF.md` rewritten as current state (2026-10-29): #724/#725 held for the sk7 batch, board-309 Q1 wire work unbuilt, R1.31 held, R3.15 done (#727).

## 0.6.29 — 2026-10-28 (number proposed; the PM allocates at gate time; based on main)

- Tooling comments only (no spec text, no bytes, no tier moves; Part of KISS#498, ROADMAP R3.15, decision 308 B): 44 more unmarked `// Backs:`/`// Enforces:` citations in 24 files are relabelled `Backs[enforced]:`/`Enforces[enforced]:` because the citing test builds bytes or runs the shipped reader, encoder, decoder, comparator or reference op rather than reading spec text. Judged per test; the other 38 of the 82 unmarked sites stay `stated`: the 29 Emit document lints and the Synth/Classify tests that read spec tables, plus a weak-assertion test, a source-text scan, and two helper-fn citations. LEVELS re-derived: stated 75 to 38, enforced 205 to 226, both 22 to 6.

## 0.6.28 — 2026-10-28 (number proposed; the PM allocates at gate time; stacked on Q1)

- Docs only (no spec text, no bytes; union-table finding F1, ROADMAP R5.7; the PM's relay of the Unpopped U1 worker's Cast-to-MX proposal, 2026-10-28): `docs/options-cast-op-f1.md`, an options note on whether KISS adds a `cast` op. Lists what conversion rules are already pinned per destination dtype (bf16, the two fp8 formats, the three MX types) and six that are not (no op; NaN into a no-NaN format; overflow into IEEE-style floats; float to integer; non-RNE rounding; bitcast); sets the U1 proposal beside them (the MX part marked unread and unverified; the f16/bf16/integer part read from Unpopped#144's `cast_ref.rs`: four rounding modes, overflow follows the direction unless ClampFinite, NaN stays NaN float-to-float and goes to 0 float-to-integer, float-to-integer always saturates); gives three options and recommends a `cast` op with `{target_dtype, rounding, saturation}` after four open values are decided.

## 0.6.27 — 2026-10-28 (number proposed; the PM allocates at gate time; stacked on Q2)

- Docs only (no spec text, no bytes; ROADMAP R2.8 Q1, KISS#11; CireSnave 2026-10-28, board 309 Q1 = B, with his question "why does the spec forbid a consumer stating a kernel by its recipe"): `docs/options-r2-8-consumer-filed-seam-proposals.md` now records all six board-309 rulings and answers that question. The answer: identity-only requests were a design choice to keep `structure_key` the single source of cell identity (Classify 6.6-0001/-0002) and the op identity a bare root name (Consume 6.2-0006), not a view that a consumer must not ask; the cost is that (cell, bare root op name) does not establish what a fused kernel computes (Classify 6.6-0002, 6.6-0020), which is why carrying the recipe repairs a hole rather than widening one. Lists the five design items the wire work must settle (encoding, checking the answer against the recipe, size and trust bounds, the experimental capability bit, the request shape). The wire work itself is not started.

## 0.6.26 — 2026-10-28 (number proposed; the PM allocates at gate time; stacked on Q4)

- Docs only (no spec text, no bytes; ROADMAP R2.8 Q2, KISS#12; CireSnave 2026-10-28, board 309 Q2 = A: add nothing, and check whether the standard requires a provider claiming a backend to cover the basic ops): `docs/options-board309-q2-baseline-coverage.md`. The check found no such clause: KISS-OPS-7.1-0001 and 7.2-0002 bind evaluators and op-subset claims, KISS-SYNTH-7.1-0001 lets a provider answer every request with a decline, and the umbrella's claimable subsets are per sub-standard, not per cell. The note proposes an optional, claimable floor-complete-provider profile (experimental capability bit plus Conform vectors) as the recommended rule, with status quo and a mandatory baseline as the alternatives. Informative; the decision is CireSnave's.

## 0.6.25 — 2026-10-28 (number proposed; the PM allocates at gate time; stacked on Q5)

- Spec text and one test arm, no wire bytes (ROADMAP R2.8 Q4, KISS#19; CireSnave 2026-10-28, board 309 Q4 = C, "NOW (not when a second tag is seeded)"): the KISS-SYNTH-6.4-0001g tag table gains an `ABI model` column (the `PTX ` row is `pointer-abi`, the Interface list bound as typed pointers and scalars in order) and the rule that a row stating no ABI model is not a registered value; the named set is `pointer-abi`, `descriptor-set`, `buffer-index`, `host-closure`, of which only `pointer-abi` is defined because only it is used. An informative table lists every artifact format KISS recognises or needs with its target-family registry status (read from `conformance/registry/namespaces.json`: `cuda` and `vulkan` registered, `rocm` and `metal` reserved, no Intel or CPU entry) and a likely ABI model; PTX is NVIDIA-only, and the AMD, Intel, Metal and host rows are marked UNVERIFIED because none was read. The table stays one registered row (`test_synth_artifact_format_tag_registry` still pins that); `test_synth_artifact_format_tag_abi_model` reads the new column.

## 0.6.24 — 2026-10-28 (number proposed; the PM allocates at gate time; stacked on Q6)

- Spec text, no bytes (ROADMAP R2.8 Q5, KISS#21; CireSnave 2026-10-28, board 309 Q5 = A): the rule that is already true per field is stated once. KISS-CONTRACT-6.1-0006 gains arm (d), a value outside a closed value set of a field that affects correctness or admissibility is a typed decline, and a reader MAY ignore an unknown value only of a field its own clause marks advisory; KISS-CONSUME-6.5-0001 lists the same case among the refusals that MUST be typed declines. Records existing behaviour (unknown determinism class already declines as `unknown-determinism-class`; unknown field, version and dtype token already decline). No vector, no byte. The `UNBACKED.tsv` note for 6.1-0006 records which arm the test does not reach.

## 0.6.23 — 2026-10-28 (number proposed; the PM allocates at gate time; stacked on Q3)

- Spec text, no bytes (ROADMAP R2.8 Q6, KISS#27; CireSnave 2026-10-28, board 309 Q6 = A): KISS-CONTRACT-6.8-0002 now carries an explicit exception, a kernel with no finite bound on a backend declares no tier for it (its `precision_class` is `unbounded` per KISS-OPS-6.8-0008 and its `audited_status` is `unaudited` per 6.8-0010), which closes the inconsistency where "MUST declare at least one of max_ulp, max_relative, max_absolute" read as forcing a provider to invent a bound; and it adds the SHOULD: a provider unsure which bound a kernel meets SHOULD understate (declare the looser bound it can establish, or no tier) and SHOULD NOT declare a tighter bound than it has established. The reference reader already accepts a tier carrying none of the three quantities (`DeclaredAccuracyTier::is_bounded`), so no code or vector changes. 6.8-0002 stays `untestable` in `UNBACKED.tsv` (#44).

## 0.6.22 — 2026-10-28 (number proposed; the PM allocates at gate time; stacked on #715)

- Informative text only (no clause, no bytes; ROADMAP R2.8 Q3, KISS#18; CireSnave 2026-10-28, board 309 Q3 = A): umbrella §8.1 gains one informative sentence. The suite defines no in-process profile; an implementation that exchanges no bytes conforms by producing, on the KISS vectors, the same observable results as a byte reader would, and the in-process code shape belongs to the interface project (decision 297). Fuel's route to claim conformance with its linked codegen is therefore the vectors, not an adapter.

## 0.6.21 — 2026-10-28 (number proposed; the PM allocates at gate time; stacked on #714)

- Informative text only (no clause, no bytes; ROADMAP R5.8 SLA item; board 279 pair 3): umbrella §8.3 gains one informative sentence recording CireSnave's ruling of 2026-10-28, relayed by the PM, verbatim "#2: Promise nothing but we will get to it as quickly as possible." Timing option A (as resources permit; no date, no published queue rule) and interim status (i) (the registry lists verified implementations only; no "self-certified, pending" row), per the PM's reading "unless he objects". The other R5.8 rows are unchanged. **Also (docs, R5.7):** `docs/union-coverage-unpopped.md` folds in the Unpopped lane's row check of the table (its messages of 2026-10-28, `c9ab05b`): rows 1-19, 24 and 26-32 confirmed, Unpopped's corrections added, and six constructs it found missing added as Part 3 (cast with rounding and saturation, `fma`, per-op numerics qualifiers, exact integer arithmetic, packed lane values, the MX dtypes); 37 rows in all. This lands here because #714 merged before the fold-in commit.

## 0.6.20 — 2026-10-28 (number proposed; the PM allocates at gate time)

- Docs only (no spec text, no bytes; ROADMAP R5.7, board 304; CireSnave 2026-10-28 via the PM: "I don't want KISS to be unable to describe something Unpopped can build."): `docs/union-coverage-unpopped.md`, a union-coverage table at `bafbe07` of 37 Unpopped IR (31 asked for, 6 added from the Unpopped lane's row check)/Schedule families and kernel-language features against Ops/Contract/Synth/Classify, each marked EXPRESSED / BY COMPOSITION / NEEDS / NO WAY with the clause ids. Answers the PM's three flags: `MAX_OPERANDS = 8` is a hard key limit (Classify 6.4-0002), so a 9-operand causal conv1d needs a limit change or a composition; `matmul` with no OpAttrs says transposed and batched through strides and role hints but not mixed dtype or accumulator dtype (it lacks the `reduce` precision fields, and an integer accumulator is forbidden by 6.17-0008); padding needs separate low/high. Finding F1: the shape oracle and Conform name `cast`, `transpose`, `unsqueeze`, `concat`, but no op catalog entry or OpAttrs schema exists for them. Unpopped's IR facts are only those its lane sent (marked [U]); its lane is asked to check every row.

## 0.6.19 — 2026-10-28 (number proposed; the PM allocates at gate time; 0.6.18 is #712)

- Corpus bytes, provenance members only (CireSnave 2026-10-28, board 315 item 5, option A, verbatim "5: A"; KISS#218; ROADMAP R1.28): `structure_key_vectors.json` and `structure_key_derivation_vectors.json` now say `generated_from` = the emitting program (`conformance/src/reference_vectors.rs (cargo run --bin emit_structure_key_vectors)` and `conformance/src/derivation_vectors.rs (cargo run --bin emit_structure_key_derivation_vectors)`), not `spec/classify.md`; and `source_commit` (the never-updated literal `19c3ad7`) and the `SOURCE_COMMIT` constant are dropped from `structure_key_vectors.json` and its emitter. Both members are part (c) PROVENANCE under KISS-CONFORM-6.3-0010, so no vector, scoping member or `structure_key_schema_version` moves and a consumer may not rely on either. Regenerated with the two `emit_*` binaries; the delta is exactly those three lines. Vendors (Fuel, Unpopped) regenerate their copy and update the one pin (`source_commit`) in their byte-match test.

## 0.6.18 — 2026-10-28 (number proposed; the PM allocates at gate time)

- Tooling comments and ledger text only (no spec text, no bytes, no tier moves; Part of KISS#498, ROADMAP R3.15, decision 308 B): 197 unmarked `// Backs:`/`// Enforces:` citations in 40 files are relabelled `[enforced]` where the test builds real bytes or runs the shipped reader/oracle and asserts on its behaviour (a classification pass, spot-checked on `announce_frames.rs`, `semantics_golden.rs`, `emit_membership.rs`). LEVELS at this branch: 75 clauses carry a stated test, 205 an enforced test, 22 both (was 211 / 79 / 32 at 0.6.17). Not relabelled: the doc-lint tests (`emit_*`, `mint_*` corpus-content checks, registry/class-table checks) stay `stated`, and 39 judgement calls the classifier flagged unsure stay unmarked (the default) for a human read. R1.31 recorded as held (PM ruling 2026-10-28, option b): `KISS-SYNTH-6.4-0001f` stays `untested`, floor 392, no loader to be written in kiss-ref; ROADMAP R1.31 and the COVERAGE_FLOOR note say so.

## 0.6.17 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Docs only: `HANDOFF.md` rewritten (not appended) at the throttle boundary: THROTTLED until ~2026-10-28T01:00Z (gates, fixes and security only), the remaining linear stack #702-#710 and how to handle a HOLD on it, the rulings of decisions 308/310/311, and what is owed (ROADMAP R3.15 relabel sweep, R1.31, R3.14, the stale R1.28 row text, the Fuel `negotiate()` check, the weekly sweep due 2026-11-01).

## 0.6.16 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Tooling (no spec text, no bytes; CireSnave decision 308 B, "add the level to the citation"; Part of KISS#498; stacked on #709): a citation now names its level. `// Backs[enforced]: KISS-X` tests at the **enforced** level (real bytes or the shipped reader); an **unmarked** `// Backs: KISS-X` is **stated** (reads the spec text); the assertion-argument form (`assert_golden`, `assert_token`) is enforced by construction; `Enforces` takes the same bracket; an unknown level word is malformed (the run fails, nothing is credited). `tools/kiss_trace.py` parses and counts both levels (new LEVELS lines in the report); `kiss_cite_form.py` accepts the bracket; `kiss_backs_matrix`, `kiss_uncited`, `kiss_cites` and `kiss_bundle` read the same parser and are exercised with a levelled citation by the new `tools/test_kiss_levels.py` (added to the kiss-trace job). **Migration:** the 26 clauses left in the "a DIFFERENT test carries it" group (35 when #684 measured it, 9 fixed by #709) now carry labelled citations on the named test and on every second test: 86 tests in 28 files, comments only. Result at this branch: the group is **0**, "the §9-named test carries it" is 258, and the report shows 211 clauses with a stated test, 79 with an enforced test, 32 with both. CONTRIBUTING convention 15 documents the form and withdraws the reserved `Supplements:`. **Not relabelled:** every other unmarked citation stays `stated` by the ruling's default, so the stated count still includes implementation-level tests until a wider sweep.

## 0.6.15 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Tests (no spec text, no bytes; CireSnave decision 308, "...and yes, review the 9"; Part of KISS#498; stacked on #708): the review of the nine clauses whose named test existed but did not cite them. All nine named tests were found to **discriminate**; none was a stale pointer. All nine now cite their clause in the test body (`// Backs: ...`, which the tracer reads as a backing; `// Clause:` is only a mention): KISS-CLASSIFY-6.8-0008/-0009/-0012/-0013, KISS-CONFORM-6.5-0017/6.8-0010, KISS-CONTRACT-6.6-0006/6.9-0009/6.11-0011. Two tests were **strengthened** because they exercised fewer conditions than their clause states: 6.8-0008 (every listed envelope field, an integer `vocabulary_version`, a registered `namespace`) and 6.11-0011 (an unsupported `contract_version` member is isolated like a bad CRC). 6.6-0006, 6.9-0009 and 6.11-0011 each have further citing tests (`Backs:`), so their coverage was wider than the named test showed. No clause moved tier.

## 0.6.14 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Spec (Emit, **informative only, no new MUST or SHOULD**; the PM approved this exact scope on #701; Part of KISS#234; stacked on #707): one note under KISS-EMIT-6.6-0005 saying a relation between two schedule variants of one cell is implementation-private and not a KISS field (ROADMAP R1.5, ruled 2026-10-15), with its only possible referent being the default lowering of the same cell, same backend, same version. Lets an implementer tell off-schema from unmentioned.

## 0.6.13 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Docs only: ROADMAP housekeeping. R1.26 rewritten to what is left after #675/#681/sk6 (the block length and group axis; points to `docs/options-r1-26-block-scaling.md`); R1.30 marked **done** with the OCP result (no value differs; packing is a convention; `e3m4` is not an OCP MX v1.0 type); new row **R2.9** for KISS#396 (the NaN kind of the rounding atoms, `[rule]`; I closed #396 by mistake once, reopened it and retracted my comment).

## 0.6.12 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Docs only: `docs/options-r3-6-tooling-and-census.md`, the options note for R3.6 (KISS#458, #400, #484) for the board (the PM can decide #484 alone): where a test that binds the document is recorded (recommend leaving it to the mutation audit, and Rust-side discovery if the count grows), whether a clause may name several tests (recommend keeping one, together with R3.8), and how the affected-set census is built (recommend a paragraph in `CONTRIBUTING.md`: key on what a party's code emits or parses, anchor on a token the clause owns, negative control on the homonym). No normative text.

## 0.6.11 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Docs only: `docs/options-r1-26-block-scaling.md`, the options note for R1.26 (KISS#32) for the board. States what has landed since the issue was filed (MX element formats #675, OCP verification #681, scale dtype keyed from `sk6`), so the row is stale, and asks the four questions that remain: key the block length (recommend at the next key-schema event), a closed `{16, 32}` set, an implied group axis, and who pins packing and conversion rounding (recommend waiting for a Baracuda hardware measurement). No normative text.

## 0.6.10 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Docs only: `docs/options-r1-22-realize-time-and-reader-obligations.md`, the options note for R1.22 (KISS#424) for the board: whether KISS regulates the tensor seam at realize time and binds its readers (A: a new sub-standard, B: record it as out of scope by ruling, recommended; C: a narrow reader-honour clause on external token bits, marked untestable until a second reader exists). Re-searched at `origin/main` with controls: none of the other format's obligations are in `spec/`; its figures are the Fuel architect's and were not re-measured. No normative text.

## 0.6.9 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Docs only: `docs/options-r1-19-rank-reducing-reduce.md`, the options note for R1.19 (KISS#426) for the board: how a rank-reducing reduction gets a conformant contract when `reduce` always keeps the axis (recommend a `squeeze` op so `reduce` + `squeeze` composes; alternatives: say it is out of scope with an exception in KISS-CONTRACT-6.4-0011, or add distinct rank-reducing reduce ops). Re-measured at `origin/main` with controls. No normative text.

## 0.6.8 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Docs only: `docs/options-r1-13-write-side-layout.md`, the options note for R1.13 (KISS#316, with #236) for the board: whether a write-side layout guarantee goes in Guarantees (per output), in Interface, or waits (recommend Guarantees if #694's `contract_version` bump is still open, otherwise wait); and a statement that #236's first question was already ruled on 2026-09-05 and the issue is the tracker of the four-phase sequence. No normative text.

## 0.6.7 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Docs only: `docs/options-r1-28-provenance-derivability-variants.md`, the options note for R1.28 (KISS#218, #228, #234) for the board: whether to rewrite `generated_from` in the two program-written vector files now (clause 6.8-0011 is already fixed; recommend with the next regeneration), #228 (derivable capability), which KISS-CLASSIFY-6.8-0014 already requires (#340; my first version of the note missed it and is corrected), and #234 (variant-to-variant bit relation), which is **already ruled** by R1.5 (2026-10-15, implementation-private) and needs at most one informative sentence in Emit. No normative text.

## 0.6.6 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Docs only: `HANDOFF.md` rewritten (not appended) for the next session: the clean stack #693-#699, the rulings of decisions 310 and 311 (310 Q1 re-opened, Q4 open), the owed options notes (R1.28, R1.13, #426, #424, #32, R3.6, #396), ROADMAP housekeeping, owed witnesses, the issue-clock state, and the one-linear-stack procedure the PM now requires.

## 0.6.5 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Spec (Synth, additive; CireSnave decision 310, R1.24 Q7 B; Part of KISS#317; stacked on #698): new KISS-SYNTH-6.4-0001h: in a provision response the contract's `entry_point` resolves **inside the artifact** the same frame carries, by the rule in a new **"How `entry_point` resolves"** column of the `artifact_format_tag` table (6.4-0001g); a row that states no rule is not a registered value. The PTX row: `entry_point` names an `.entry` directive in the PTX text. The per-kernel link field in the Contract (option A, Breaking) is deferred until a provider with a non-self-contained artifact exists. The same column is where a format's calling convention (R2.8) goes. Backed by `test_synth_entry_point_resolves_in_artifact`; emptying the PTX cell fails it.

## 0.6.4 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Spec (Consume, additive; CireSnave decision 310, R1.24 Q6 A; Part of KISS#289; stacked on #697): new KISS-CONSUME-6.5-0004: a kernel that declines an invocation whose derived `structure_key` byte-matches its own MUST report a typed decline, and MUST NOT decline silently, abort, or return the result of a different computation. It restores the liveness property that dropping "if and only if" from KISS-CLASSIFY-6.6-0001 removed, without restoring the unsound "must admit". Stated in Consume, not Classify (one obligation, one sub-standard). Reference: new `key_match` module (a model of the three answers). Backed by `test_consume_key_matched_decline_is_typed`; making a match always admit fails it.

## 0.6.3 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Spec (Conform, additive; CireSnave decision 310, R1.24 Q5 A; Part of KISS#124; stacked on #696): new KISS-CONFORM-7.2-0005 extends the opt-in trust-but-verify profile: verification ends as **adopted**, **adopted-demoted** or **rejected**; only a value difference can be demoted (one demoted state, no lattice) and demotion is a local reclassification, not a claim that the provider's contract is wrong; the consumer keeps a durable record per (kernel, cell, target) with the `revision_hash` verified, and the record is invalid for any other revision. No wire bytes; consumes the oracle Conform owns. Reference: new `verify_record` module (`outcome_of`, `VerifyLedger`). Backed by `test_conform_verify_outcomes_and_record`; dropping the revision check fails it. A second implementation's witness is still owed (ROADMAP R1.31 is the same kind of row).

## 0.6.2 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Spec (Announce, additive; CireSnave decision 310, R1.24 Q3 A, "I lean toward A...role awareness", taken as ruled; Part of KISS#25; stacked on #695): new KISS-ANNOUNCE-7.3-0003 pins how the two capability words combine: `live = (local & remote & !FEAT) | (provider_word & FEAT)`. An EXT or SUB bit is live iff both sides set it; a FEAT bit is live iff the provider set it. The issue's plain `local & remote` would read a provider-only feature as off, because the consumer must write it as zero (7.3-0002). Masks by axis, not by recognition. One worked vector in the clause and as bytes in `announce_vectors.json` (`negotiation`, two role orderings, additive: `frames` is unchanged). Reference: `live_capabilities`, `negotiate_live`. Backed by `test_announce_live_capabilities_role_aware`; replacing the rule by a plain AND fails it. **Fuel to check:** a `negotiate()` that returns the plain AND reads provider-only features as off.

## 0.6.1 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Spec (Synth, additive; CireSnave decision 310, R1.24 Q2 A; Part of KISS#24; stacked on #694): new KISS-SYNTH-6.6-0001d, the consumer's mirror of the provider's never-panic obligation: every failure observed at the seam (malformed or truncated frame or contract, unsupported `artifact_format_tag`, length over its cap, refused load, failed verification) becomes a typed error and never an abort. The honest limit is in the clause: a fault inside the kernel's native code after launch cannot be caught by any seam clause, and isolation is the deployment's job (umbrella §10.6). Backed by `test_synth_consumer_seam_failure_is_typed_error` (every truncation of a valid PRSP, a corrupted tag, an over-cap length, and short junk; mutation of the cap check fails it).

## 0.6.0 — 2026-10-26 (number proposed; **Breaking**; the PM allocates at gate time)

- **Breaking** (Contract wire; CireSnave decision 311, Q1 option C; Part of KISS#1; stacked on #693): the 10-bit mantissa floor of KISS-OPS-6.17-0003 is retired and replaced by a **declared width** checked by the per-atom width probe. **Implemented by value, not by a new field**: the Guarantees `math_fidelity` is now `bit-stable` or `reduced-mantissa-permitted:<n>` (n = 1..52, mandatory; the bare spelling is declined), new KISS-CONTRACT-6.8-0004a. bfloat16-input rounding is `n = 7`, TF32 `n = 10`. A `bit-stable` declaration is byte-identical to before; the Classify `st`/`rm` key tokens and the OpAttrs ordinals (1/2) are unchanged. **`contract_version` 3 -> 4** (KISS-CONTRACT-6.1-0008, §8-0002): the header line of every contract changes, so `contract_vectors.json` is regenerated (version byte and CRC only). Ops 6.17-0003, -0005, -0006 and Appendix D.1 now speak of the declared width. Reference crate: new `fidelity` module (`parse_math_fidelity`, `round_mantissa_rne`, `probe_retained_bits`, `declaration_honoured`). Backs `test_contract_math_fidelity_declared_width` and `test_ops_math_precision_reduced` (KISS-OPS-6.17-0003, previously untested). Impact at `origin/main` of each consumer: no `reduced-mantissa-permitted` contract is shipped by Fuel, Baracuda or Unpopped (only the `rm` key token and comments); each must accept `contract_version` 4 in any contract it reads.

## 0.5.11 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Spec (Conform, additive; CireSnave decision 311, Q2 A; Part of KISS#4; stacked on #689): new KISS-CONFORM-6.8-0004a pins the step between a contract's declared tolerance and a comparator's threshold: a declared tier selects the ULP/tolerance comparator and admits within every bound; a declared accumulator band selects the order-invariant comparator with the absolute tolerance `k·N·eps_A·|max partial sum|`, evaluated per invocation; a contract that declares neither yields no threshold and no default. One worked vector (band 0.25). Reference wiring: new `tolerance` module (`comparator_threshold`, `threshold_admits_f32`). Backed by `test_conform_tolerance_threshold_from_declared`.

## 0.5.10 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Spec (Ops/Conform, additive; CireSnave decision 311, Q5 option A with C as its test; Part of KISS#293): a ULP result is measured against an **audited wide-precision reference**, never against another implementation. KISS-OPS-6.0-0003 now says so for an op (as 6.8-0001 already did for an atom), and new KISS-CONFORM-6.8-0002a forbids recording or claiming a ULP result from a two-implementation comparison. Backed by `test_conform_ulp_referent_is_wide_reference` over a shared-defect vector: two implementations of `exp(1)` that agree at 0 ULP and are 6 ULP from the reference. Reference crate gains `UlpReferent`, `UlpResult` and `ulp_result_is_recordable`.

## 0.5.9 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Docs only: `docs/options-r1-25-region-and-recipe-identity.md`, the options note for R1.25 (KISS#28, #67, #125) for the board: whether a folded constant is part of a region (recommend a `Const(bits)` leaf), where the recipe grammar lives (recommend KISS-Ops 6.12 as the home, plus an index), and whether cost is one number or several (recommend an optional sibling with `{compute, bandwidth}`; `cost_provenance` already exists at Contract 6.8-0006). No normative text.

## 0.5.8 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Docs only: `docs/options-r1-23-precision-floors-and-guarantees.md`, the options note for R1.23 (KISS#1, #4, #13, #56, #293): five questions with an example, what the specs say (`file:line`), options, a recommendation and what waits. Notes that half of #13 is already answered by `bit_stability` (Contract 6.8-0013) and records Baracuda's measured 13.9% / exactly 1 ULP divergence for #56. For the board. No normative text.

## 0.5.7 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Docs only: `docs/options-r1-24-seam-obligations.md`, the options note for R1.24 (KISS#10, #24, #25, #26, #124, #289, #317): seven questions, each with an example, what the specs already say (`file:line`), options, a recommendation and what waits. Notes that #124 is partly answered (the opt-in trust-but-verify profile exists) and that the plain-AND capability rule proposed in #25 would zero provider-only bits. For the board. No normative text.

## 0.5.6 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Docs only: `docs/options-r2-8-consumer-filed-seam-proposals.md`, the options note for R2.8 (KISS#11, #12, #18, #19, #21, #27): six questions with a concrete example, what the specs already say (`file:line`), options, a recommendation and what waits. For the board. No normative text.

## 0.5.5 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Docs only: `docs/options-r3-8-two-level-backing.md`, the options note for R3.8 / #498 (how the traceability report should show a clause tested at two levels), for the board. Measures the "different test carries it" group at `b9e08e7f`: 35 clauses, all with an existing named test, 26 of which mention the clause. No normative text.

## 0.5.4 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Spec (Synth, additive; CireSnave decision 297, R5.2 option A — overruling the note's recommendation of B): **KISS-Synth owns the `artifact_format_tag` values**, in the table of new **KISS-SYNTH-6.4-0001g**. A provider writes only listed values; a consumer does not load an artifact whose tag it does not support, and no unlisted tag is supported; a value is added by changing the table. The tag names the binary format and carries no architecture (the target is the request's `target_capability` and the artifact's own header). **Seeded with exactly one value**, Baracuda's reference provider's: `PTX ` (wire `50 54 58 20`, namespace `cuda`, emitted today); cubin is NOT seeded (one seam maps it but no provider emits it). Defaults stand: no "building, retry" answer, paging deferred; Appendix B updated. Reference: `REGISTERED_ARTIFACT_FORMAT_TAGS`, `is_registered_format_tag`; the test parses the spec table and compares it with the constant (mutation-checked).

## 0.5.3 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Spec (Emit/Consume, additive; CireSnave decision 297, R5.9 option C): the round-trip is declared **maintained, not structural**. Emit §6.7 and Consume §6.6 each state that their correspondence is kept true by the editor updating both documents together (and by the cross-standard lint), and point to the interface project (`docs/interface-project-plan.md`) as the eventual structural enforcement. **Two correspondence rows added:** Emit 6.7-0006 (the language-identity token and `target_capability` determinants of tier 2) now has a Consume twin, new **KISS-CONSUME-6.6-0007**, and Emit 6.7-0007 (the tier-1 comparator) has a twin, new **KISS-CONSUME-6.6-0008**; the 6.7-0008 table is 8 rows and the lint test pins the explicit sets (mutation-checked: removing the keyword from 6.6-0008 reddens it). The shared term **language-identity token** is cited from KISS-Emit §3 in a Consume §3 entry (a cross-reference, no dependency edge). **Ledger:** both new Consume clauses are `untested` (a restriction on what an implementation may claim; same standing and reason as their Emit twins), so the untested floor rises 391 to 393 deliberately. No wire byte, token or vector changes.

## 0.5.2 — 2026-10-26 (number proposed; the PM allocates at gate time)

- Spec (Classify/Ops, provenance only; CireSnave decision 301 follow-up, ROADMAP R1.30): the MX constants were read against the primary **OCP Microscaling Formats (MX) Specification v1.0 (Sep 2023)**. **No value differs**: `f4e2m1` (Table 5), `f6e2m3` and `f6e3m2` (Table 4) and the E8M0 scale (Table 7) match 6.1-0013/-0014/-0015 exactly. The clauses now say **verified-against-OCP** for the constants and **convention** for the packing (OCP fixes no byte or bit packing; the layout stays Unpopped's, unchecked against CUTLASS/Mojo/Triton). 6.1-0013's "zero is inferred" wording is replaced by the spec's `Zeros: N/A`. Ops dtype rows for the three MX types note the OCP-required conversion (round half to even, saturate). `e3m4` is not an OCP MX v1.0 type. No token, byte or vector changes.

## 0.5.1 — 2026-10-25 (number proposed; the PM allocates at gate time)

- Spec (additive; CireSnave board 294, R5.3 option A; stacked on #678): the trust-boundary clauses of umbrella §10.5 items 1-5. **Caps:** KISS-SYNTH-6.4-0001e (`artifact` <= 2^28, `contract` <= 2^24, rejected before any read or allocation keyed on the length, supplied bytes or not) and KISS-CONTRACT-6.11-0003a (document body <= 2^24), joining the Announce caps already present; all placeholders, revisable before any freeze. **Statements:** KISS-SYNTH-6.4-0001f (a provided artifact is untrusted code unless the provider is in the consumer's trust domain), KISS-ANNOUNCE-6.3-0008a (`revision_hash` is not an integrity mechanism), KISS-CONTRACT-6.11-0003b (the CRC-32 detects corruption, not modification). **Reserved slot:** KISS-ANNOUNCE-7.2-0011 (FEAT bit 34 reserved by name as `ARTIFACT_ATTESTATION`; no payload defined; no wire byte moves). Umbrella 10.5 records the status. **Ledger:** 6.4-0001f is `untested` (a consumer-loader policy with no in-repo behaviour to witness), so the untested floor rises 391 to 392 deliberately; harness floor 465 to 470. Reference: `MAX_ARTIFACT_LEN`, `MAX_DOCUMENT_BODY_LEN`, `SynthDecline::LengthOutOfRange`. The contract-document cap reuses `BadLength` (no new decline category).

## 0.5.0 — 2026-10-25 (number proposed; **Breaking**; the PM allocates at gate time)

- **Breaking** (Announce wire; CireSnave decision 302, option B; stacked on #677): the correlation block of KISS-ANNOUNCE-6.4-0013 is now a **fixed-position, always-present length field**, the last component of every echoed identity block: `correlation_len` (`0` or `8`) then that many bytes. Where a synchronous seam could omit the old optional block entirely, every frame now carries at least the byte `00`, so `CYRQ`, `CRSP`, `CDEC` (and Synth's `PRSP`) are self-delimiting and the stated limitation in 6.2-0014 is removed. **Bytes change for those frames:** each is one byte longer when it carries no id; `announce_vectors.json` regenerated (exactly the three frames `cyrq_request`, `crsp_response`, `cdec_response` +1 byte; envelope and list unchanged). Reference: `Identity::correlation`, `AnnounceDecline::BadCorrelationLen`, `correlation_id::{encode_field, parse_field}` (the old `encode_tail`/`parse_tail` are gone). **Implementations checked (origin/main of each, `git grep` for CYRQ/CRSP/CDEC/PRSP/SAVL in .rs/.toml/.json): Fuel, Baracuda and Unpopped have no code for these frames (Fuel documents them in `docs/outreach/kiss-conformance-and-divergences.md` only); each speaks the 56-byte envelope, which is unchanged, so no implementation impact found.** Also adds ROADMAP R1.30 (verify the MX constants against the OCP PDF, decision 301). Numbered 0.5.0 (a breaking change pre-1.0 moves the second number).

## 0.4.90 — 2026-10-25 (number proposed; the PM allocates at gate time)

- Spec (Announce, **normative, additive**; CireSnave board 294, R5.1 option A without any transport binding): defines **message extent** (§3) as the number of bytes a message occupies, computed from its own leading tag and length fields only. New 6.2-0014 (extent from the message alone, for all five messages), 6.2-0015 (a message cut short is truncated and rejected whatever carried it), 6.2-0016 (an unknown leading tag is a typed decline, no resynchronisation), 6.2-0017 (bytes after the extent are not read), and 6.4-0014 (contract-response payload length capped at 2^24; **a proposed value, no producer measurement exists**). The vague wording in 6.2-0001, 6.2-0007, 6.3-0009, 6.3-0010 and 6.4-0006 now uses the defined term. **No byte of any message changes** and no transport is named (umbrella §10.3). Reference: `announce::message_extent`, `MAX_CONTRACT_PAYLOAD_LEN`, decline `PayloadLenOutOfRange`. **Stated limitation recorded in 6.2-0014:** the optional correlation block of 6.4-0013 is not determinable from a frame's own bytes, so a frame carrying it is not self-delimiting; a decision is owed before any freeze. Numbered 0.4.90 because #675 proposes 0.4.89.

## 0.4.89 — 2026-10-25 (number proposed; the PM allocates at gate time)

- Spec (Classify, **normative**, CireSnave board 290: "Making Unpoppped's IR a true union of the languages takes precendence over design decisions to keep things out I may have made in the past."): (Numbered 0.4.87: 0.4.85 was proposed by this change and skipped on purpose because 0.4.86 (#673) merged first.) three MX **element** dtype rows join the closed set, additive and usable: `f4e2m1` (FP4, 4 bits), `f6e2m3` and `f6e3m2` (FP6, 6 bits), appended after `c128` so no §6.19-0025 ordinal moves (27 recognized, 24 usable, 3 reserved). New clauses 6.1-0014 (f4e2m1 format, nibble packing as `i4`), 6.1-0015 (f6 formats, four-per-three-bytes LSB-first packing), 6.1-0016 (storage/operand dtypes only: never an accumulator, new typed decline `ElementDtypeAsAccumulator`). **Unverified:** the format constants were supplied from memory by the Unpopped lane, not read from the OCP MX v1.0 PDF, and the FP6 packing is Unpopped's convention, unchecked against CUTLASS/Mojo/Triton; both stated in the clauses. No existing token moves, no schema-version bump (6.7-0007). Corpus: `dtype_manifest.json` +3 rows, `structure_key_vectors.json` +3 positive and +2 decline vectors, `structure_key_derivation_vectors.json` +5 vectors.

## 0.4.88 — 2026-10-25 (number proposed; the PM allocates at gate time)

- Docs only: `docs/interface-project-plan.md`, the one-page plan for the interface project (board 295; name left as `<name>`; A/B/C open). Numbered 0.4.88 because #675 proposes 0.4.87.

## 0.4.86 — 2026-10-25 (number proposed; the PM allocates at gate time)

- Docs only: a second pass over the internal legal-review record (PM follow-up on #672). The record is kept outside the repository.

## 0.4.84 — 2026-10-25 (number proposed; the PM allocates at gate time)

- Spec (Classify, **normative**, CireSnave board 291 option B: "For the width, make it per-target."): the vector-access byte cap of KISS-CLASSIFY-6.5-0009(c) is no longer a fixed 16 but the cap the key's target namespace declares (new KISS-CLASSIFY-6.8-0018; bytes; a namespace declaring none, or with no vocabulary document, is 16). `cuda.md` and `vulkan.md` declare 16, so **no existing key moves**; the `vec` token set stays `{v1,v2,v4,v8}`. Derivation vectors 3 added (`vec_cap_undeclared_is_16_bytes`, `_32_bytes_widens_f32_to_v8`, `_8_bytes_narrows_f32_to_v2`; the last two carry an optional `target_vec_access_cap_bytes` key, absent from every other vector). `derive_vec_width_capped` and `DerivationCell::vec_cap_bytes` are new; `derive_vec_width` is unchanged. **No namespace vocabulary version bump:** the declaration alters no token byte, and both namespace documents' own rule bumps only for byte-altering changes (flagged to the PM).

## 0.4.82 — 2026-10-25 (number proposed; the PM allocates at gate time)

- Docs only: the first legal-review record for the 0.4.x drafts (CireSnave board 286). The record is kept outside the repository.

## 0.4.81 — 2026-10-25 (number proposed; the PM allocates at gate time)

- Spec (Classify, **normative**, PM ruling C on the D7 sidecar extra-fields ask): KISS-CLASSIFY-6.3-0012 gains one MUST, that layouts differing in a fact the clause does not cover MUST get distinct `encoding` codes, plus an informative paragraph listing the four groups Fuel reported (scale of the scale, zero-point, nibble order/pack axis/permutation, block shape). No field, no table row, no `structure_key` byte changes. The MUST falls on the producer/registry and the Classify harness cannot test it; the informative list is unchecked against the external registry, which is not in this repository.

## 0.4.80 — 2026-10-25 (number proposed; the PM allocates at gate time)

- Docs only: `docs/call-for-outside-readers.md` (a community-post draft asking for foreign readers, what they need, what to do, how to respond publicly) and the `Outside reader report` issue template; ROADMAP R3.11 records the `build_and_run.bat` MSVC 14.29 pin. Nothing is sent to anyone. Numbered 0.4.80 because #669 proposes 0.4.79.

## 0.4.79 — 2026-10-25 (number proposed; the PM allocates at gate time)

- R3.11 KISS#6, single-source the splitmix corpus generator. The CUDA-side copy lives once in `cuda/splitmix64.cuh`; `fmax_ieee.cu` and `generated_relu_add_diff.cu` include it, and `differential.rs` exposes the three constants. `tests/splitmix_single_source.rs` pins the header to the Rust constants and fails if a `.cu` re-declares the generator (mutation-checked). The `edge_f32` list is still hand-copied. No spec or wire change.

## 0.4.78 — 2026-10-25 (number proposed; the PM allocates at gate time)

- Docs only: board 279 pair 5 options note, `docs/options-r5-18-contract-6-8-0012-wording.md` (R5.18, the stale "deferred non-contraction coordinate" wording in KISS-CONTRACT-6.8-0012). No normative text.

## 0.4.77 — 2026-10-25 (number proposed; the PM allocates at gate time)

- Docs only: board 279 pair 4 options notes, `docs/options-r5-10-sk4-deferred-scope.md` (R5.10) and `docs/options-r5-16-positioning-governance.md` (R5.16); also corrects the R5.7 note on the D.5 ULP ceilings (it cites `PRIOR-ART.md` 5.2 and makes the model question first). No normative text.

## 0.4.76 — 2026-10-25 (number proposed; the PM allocates at gate time)

- Docs only: board 279 pair 3 options notes, `docs/options-r5-7-ops-open-pins.md` (R5.7, which KISS-Ops Appendix D pins to close now) and `docs/options-r5-8-certification-sla.md` (R5.8 SLA item, what free steward certification promises); no normative text.

## 0.4.75 — 2026-10-25 (number proposed; the PM allocates at gate time)

- Docs only: board 279 pair 2 options notes, `docs/options-r5-9-roundtrip-guarantee.md` (R5.9, can the emit/consume round-trip guarantee be structural) and `docs/options-r5-2-artifact-format-registry.md` (R5.2, who owns the `artifact_format_tag` registry), each with 2-3 options, what it touches and a recommendation; no normative text. Numbered 0.4.75 because #664 proposes 0.4.74.

## 0.4.74 — 2026-10-25 (number proposed; the PM allocates at gate time)

- R3.11 KISS#158, test gating only; no spec, corpus or wire change. `harness/msvc.rs`'s `mod tests` (`compiles_a_trivial_c_kernel_to_a_dll`, `the_override_compiler_is_the_one_that_runs`) is now `#[cfg(all(test, windows))]`. `find_msvc()` cannot find MSVC off Windows, so on every other leg the first test ran, declined through `runtime_gate_some!`, and reported `ok` having asserted nothing; the second returned early. They now do not exist there (visible to `--list` and the gate-only reporting, KISS-CONFORM-6.1-0009a). Verified: both pass on Windows; `cargo check --lib --tests --target aarch64-apple-darwin` builds with no unused-import warning. Not run: a Linux `cargo test`. Other tests of the same shape may exist: the issue names no detector, and none is built here. Numbered 0.4.74 because #663 (0.4.73) merged.

## 0.4.73 — 2026-10-25 (number proposed; the PM allocates at gate time)

- Docs only: two options notes for CireSnave's board 279 (pair 1 of 5): `docs/options-r5-1-message-boundary.md` (R5.1, no message boundary on a stream) and `docs/options-r5-3-trust-boundary.md` (R5.3, trust-boundary and integrity statements), each with 2-3 options, the clauses they touch and a recommendation; no normative text. ROADMAP R3.7 records CireSnave's acceptance of the 6.14 wording (board 278, 2026-10-25). HANDOFF refreshed (R3.10 done, issue sweep, board 279). Numbered 0.4.73 because #662 (0.4.72) merged.

## 0.4.72 — 2026-10-25 (number proposed; the PM allocates at gate time)

- KISS#240 / #239 item 3, vectors only, no normative text: three positive vectors that each differ from `binary_two_operands` in ONE token field, retiring three of the four `unauthored` rows of `UNDISCRIMINATED.tsv`: `binary_two_operands_i32` (dtype; i32 is the same width as f32, so `v4` holds), `binary_two_operands_ix64` (index_width) and `binary_two_operands_warp` (schedule). `structure_key_vectors.json` regenerated (28 to 31 positive vectors); pinned dtype coverage 4 to 5 in the dtype position and 7 to 8 anywhere. **Reduce stays `unauthored`, with a sharper reason**: the output operand's keepdim mask records the reduced axes (6.6-0009), so reduce may not vary independently of operands; either a legal pair is found or the row becomes `undiscriminated` with that proof. The three vectors are classify-legal by construction but have no second deriver yet. Numbered 0.4.72 because #661 (0.4.71) merged.

## 0.4.71 — 2026-10-24 (number proposed; the PM allocates at gate time)

- Tool and ledger only, no normative text: `tools/kiss_pairs.py`, the mechanical pair checker behind KISS-CONFORM-6.14 (KISS#240, #239 item 3). Over `structure_key_vectors.json` (28 positive vectors) it finds, per token field, the vector pairs that differ in that field alone: cell_class 2, target 3, rank 1, operands 6, contraction 10. **Five fields have none**: schema (single-valued by construction, `undiscriminated`), and dtype, index_width (all 28 are `ix32`), schedule and reduce, recorded as `unauthored` debt in `conformance/UNDISCRIMINATED.tsv`. The check fails a field with no pair and no ledger row, and a row that outlives its gap, so the debt can be named once and cannot grow; authoring the four pairs retires it. Controls `tools/test_kiss_pairs.py`, wired into `traceability.yml`. The four 6.14 clauses stay `untested` in `UNBACKED.tsv` (the floor is unmoved): this tool covers one vector file and token fields only. Numbered 0.4.71 because #660 (0.4.70) merged.

## 0.4.70 — 2026-10-24 (number proposed; the PM allocates at gate time)

- Comments only, KISS#147: 15 doc-comment lines in `conformance/src/{dtype,fp,integer}.rs` respelled from the retired `s4`/`e5m2` to `i4`/`f8e5m2`. No code, no behaviour. Numbered 0.4.70 because #659 (0.4.69) merged first.

## 0.4.69 — 2026-10-24 (number proposed; the PM allocates at gate time)

- Spec text, KISS#379 (PM ruling A, 2026-10-24): KISS-Consume §8.1 now states the schema version's value, **1 by construction**. It records existing behaviour; no behaviour changes. Closes the uncomplyable half of KISS-CONSUME-8.1-0001(b). Numbered 0.4.69 because #658 proposes 0.4.68.

## 0.4.68 — 2026-10-24 (number proposed; the PM allocates at gate time)

- Docs only: the portfolio PM's spec-to-roadmap audit (CireSnave's idea, 2026-10-24). `ROADMAP.md` gains R5.1-R5.18, the work that design docs, rfcs, July plans and the nine specs record but no row tracked, each with its source and state (not started). R3.7 and R3.8 are corrected for #646, #647, #653-#655 and #656. `docs/glossary.md` now states the availability record as the identity triple and the `sk6` prefix, as Announce §3 and Classify 6.4-0003 do. R5.11 records the Unpopped N2 NaN ruling (option (a), later, no text now).

## 0.4.67 — 2026-10-24 (number proposed; the PM allocates at gate time)

- KISS#387 option (a), board 271 ("Still (a)"), tool and ledger only, no normative text: a per-conjunct trace behind umbrella §5.3 condition 3. `conformance/CONJUNCTS.tsv` lists a multi-conjunct clause's conjuncts; a test discharges one with `// Backs: KISS-X-n-nnnn [label]`; `kiss_trace.py --freeze-ready` fails a listed clause while any label is cited by no test, and the default run fails a ledger row or citation naming no live clause or label. Seeded with KISS-CONFORM-6.8-0005 (4 conjuncts, all cited) and KISS-OPS-6.18-0017 (4; `zero-sign-re` is cited by no test, because `test_ops_complex_branch_sign_exact` exercises the imaginary zero only: the complementary pair #387 describes, now a named gap). The ledger proves each LISTED conjunct is cited, not that the list is complete nor that the citing test discriminates. New controls `tools/test_kiss_conjuncts.py`, wired into `traceability.yml`.

## 0.4.66 — 2026-10-24 (number proposed; the PM allocates at gate time)

- Spec text, KISS#240 / board 271 item 1 (CireSnave: "1: A"): a fifth Conform modality, **discriminating vector pairs**, as new §6.14 with KISS-CONFORM-6.14-0001..0004. For each clause that pins a coordinate the vector set must hold a pair of otherwise identical legal inputs differing in that coordinate alone whose required outputs differ (-0001); where none can be built the row records why and the coordinate is reported undiscriminated (-0002); existence is decided mechanically over the vectors, never by count of positives or a real-world corpus (-0003); a missing pair fails the build at authoring time (-0004). Enumerations of "four modalities" now say five (front matter, §1, §2.4, §7.1-0001, §9, A.5, README, umbrella). Four clauses arrive with no test: `UNBACKED.tsv` +4 `untested`, floor untested 387 to 391 (an arrival, not a loss; harness 459 and lint 44 unmoved), README bound figures 961/502/384 to 965/506/388. Sidecar +4 ids. The pair checker (KISS#240, #239 item 3) is built on this text in a later PR. Numbered 0.4.66 because #655 proposes 0.4.65.

## 0.4.65 — 2026-10-24 (number proposed; the PM allocates at gate time)

- KISS#136 step 3 of 3, tool: `kiss_trace` now fails the build on an orphan test (KISS-CONFORM-6.1-0003): a test that cites no live clause, is not named by a §9 row and carries no `// harness-internal: <reason>` tag, or a tag with no reason, or a tag on a test that cites or is named by a clause. It prints each by name. The README-bound `uncited_tests` line is kept (225 tests, all 225 tagged, 0 orphans at `f52185b`). New controls `tools/test_kiss_trace_orphans.py` (9 cases, wired into `traceability.yml`); a planted untagged test turned the run red (exit 1, named) and removing it restored exit 0. No spec or wire change; floor unmoved (459/44/387). Closes KISS#136.

## 0.4.64 — 2026-10-24 (number proposed; the PM allocates at gate time)

- KISS#136 step 2 of 3, comments and README figures only: the other 185 tests that cited no clause (measured at `f286c6a`) are triaged one by one. 74 carry new `// Backs:` lines (89 lines in all) (classify `structure_key` token declines, OPS 6.11 structural ops, 6.15 min/max, OpAttrs golden/value vectors, Announce, Contract section schemas, CONFORM 6.8 comparator and NaN provenance) and 111 carry `// harness-internal: <reason>`. The harness-internal tag has been given a real reason in every case; claims the audit found weak were downgraded to a tag (a one-ordinal-per-enum spot check does not back OPS-6.19-0014..0021; CONFORM-6.5-0003 is ruled out of tests, board 203). With the gate armed in a trial run, 0 untagged orphans and 0 misused tags remain. README `named` 232 to 216 and `uncited_tests` 301 to 225 (bound figures). `kiss_trace` floor unmoved: harness 459, lint 44, untested 387. The gate itself (orphan fails the build) is step 3.

## 0.4.63 — 2026-10-24 (number proposed; the PM allocates at gate time)

- KISS#136 step 1 of 3, comments only: 116 of the 301 tests that cite no clause (measured at `f286c6a`) are tests of the suite's own machinery (`hp_*`/`round_ziv` oracle-library units, the JSON parser, `harness/*`) and now carry `// harness-internal: <reason>` per KISS-CONFORM-6.1-0003. 185 remain: most look like real conformance tests that cite nothing and need a clause (a `Backs:` claim) rather than a tag, so they are triaged by file in the next PRs before the gate is armed. No tool change; `kiss_trace` floor unmoved (459/44/387).

## 0.4.62 — 2026-10-24 (number proposed; the PM allocates at gate time)

- Spec text only, KISS#136 option A (CireSnave, board 271): KISS-CONFORM-6.1-0003 gains a carve-out for a harness-internal test, tagged `// harness-internal: <reason>`; an untagged test citing no live clause stays an orphan, and a tagged test that also cites a clause is a violation. No tool change in this PR; the gate that enforces it follows separately. Numbered 0.4.62 because #651 proposes 0.4.61.

## 0.4.61 — 2026-10-24 (number proposed; the PM allocates at gate time)

- ROADMAP R3.13 marked done, docs only: `tools/run_with_git_bash.py` already makes the three bash-launching suites run on Windows with WSL; re-run green at `fb39fdf`.

## 0.4.60 — 2026-10-24 (number proposed; the PM allocates at gate time)

- HANDOFF rewritten to current state (R3.8 progress, #136 waiting on CireSnave). Docs only.

## 0.4.59 — 2026-10-24 (number proposed; the PM allocates at gate time)

- R3.8 KISS#498, docs only: `docs/design-498-two-level-backing.md`. Reading `kiss_trace.py` at `3e994b0` shows citations are already many-to-one (`cited` is clause to a set of tests); only the §9 pointer is one-to-one, so the defect is the `tier_cited_other` report label (20 clauses) conflating a stale pointer with a second test adding a level. Recommends a report-only split after measuring those 20, and a level qualifier on `Backs:` only if a second instance appears. No tool, spec, test or wire change; floor unmoved. Numbered 0.4.59 because #647 proposes 0.4.58.

## 0.4.58 — 2026-10-24 (number proposed; the PM allocates at gate time)

- R3.8 KISS#159, tooling only; no spec, corpus, wire or floor change. Re-read at `origin/main` 3e994b0: the 6 `if sm and hm` sites in `kiss_wire.py` and the 2 in `kiss_vocab.py` the issue names already have an `else` that appends a violation ("not found on both sides"), so those no longer skip silently. The two that did are the count-word comparisons in `kiss_tables.py` (`§6.17-0001 two-member`, `§6.4-0001 exactly the four categories`): a missing phrase or a word outside the lint's table (`words.get(..) not in (None, n)`) switched the check off with no output. Each is now a violation. `tools/test_kiss_tables.py` gains 6 controls; with the fix reverted 4 fail (the wrong-word and clean-spec controls pass either way, by design). Not done: a per-group minimum on the printed `kiss_wire` counts (the miss is already reported, so the count backstop would only repeat it).

## 0.4.57 — 2026-10-24 (number proposed; the PM allocates at gate time)

- R3.8 KISS#137, tooling plus two test renames; no spec, corpus or wire change, floor unmoved. `kiss_trace.discover_tests` keys by bare fn name, so a same-named `#[test]` in two files silently replaced the first and its citations. It now reports each repeat and `kiss_trace.py` fails with `DUPLICATE TEST NAME`. Measured at `origin/main` 9b746f6 by an independent walk that records every occurrence: 811 `#[test]` fns, 809 names, 2 collisions (`oracle_is_self_consistent_under_fuzz`, `corpus_is_reproducible`, in `differential.rs` and `integer_differential.rs`); the integer copies are renamed `int_*`, no clause cites either name. Control: with the renames reverted the tool prints both and exits `VIOLATIONS FOUND`. `tools/test_kiss_trace_duplicates.py` (2 controls) is wired into the `kiss-trace` job. #136, #498 and #159 of R3.8 remain open.

## 0.4.56 — 2026-10-24 (number proposed; the PM allocates at gate time)

- ROADMAP R3.6 records #148 and #400 (loud half) done and #484 as process, not code; HANDOFF rewritten to current state (it was over its 8KB ceiling). Docs only; no spec, test, src or wire change.

## 0.4.55 — 2026-10-24 (number proposed; the PM allocates at gate time)

- R3.6 KISS#148, tooling only, no spec, test, corpus or wire change; floor unmoved. New `tools/kiss_io_discard.py`: a lint for a filesystem read (`read_dir`, `read_to_string`, `fs::read(`, `File::open`) whose `Result` is discarded in the same statement by `.ok()`, `.flatten()`, `unwrap_or_default()` or `let Ok(..) =`, the short form KISS-CONFORM-6.5-0016 forbids. The line is drawn at the I/O call, not at a "discovery context" (that boundary is not textual); a deliberate probe carries `// io-discard-ok: <reason>`. Measured at `origin/main` 3ecc83b, enumerated from `git ls-files` (172 Rust files): 3 statements, all in `conformance/src/harness/msvc.rs` (a toolchain probe where `find_msvc()` returns `None` and the callers skip through a declared runtime gate); each now carries a reason comment, no behaviour change. 0 other instances in `conformance/` or `tools/`; the instances #148 was filed for were already fixed. It cannot see an error swallowed across a function boundary, `let _ =`, an ignored `Err` arm, or non-filesystem I/O; a clean run does not say the code propagates its I/O errors. `tools/test_kiss_io_discard.py` has 15 controls (each discard form flagged, each propagating form clean, the exemption honoured and refused without a reason); both wired into the `kiss-trace` job. Does not back a ledger row, so the floor is unmoved.

## 0.4.54 — 2026-10-24 (number proposed; the PM allocates at gate time)

- R3.6 KISS#400 option 3, tooling only, no spec, src, corpus or wire change; floor unmoved. A `*Test:*` tag followed by a name list (`` `a`, `b` ``, also `;` `+` `&` `/` `and` `or`) bound only its first name and nothing reported it, so a clause read as naming two tests while the tracer recorded one. `kiss_trace` now reports it as a violation. Measured at `origin/main` 4c4d890: 961 `*Test:*` tags over the 12 spec files, 0 list continuations, so the check is clean on the corpus and fires on a fixture (`tools/test_kiss_trace_partial_bind.py`, born-red: 9 failures without the check, the two single-name controls pass either way). It does not give a clause two tests; options 1 and 2 of #400 (a per-conjunct model) are not taken. The new test is wired into the `kiss-trace` job.

## 0.4.53 — 2026-10-24 (number proposed; the PM allocates at gate time)

- R3.7 KISS#239 items 1 and 2, tools tests only, no spec, src, corpus or wire change; floor unmoved. `tools/test_kiss_dtypes_manifest.py` pinned `storage_bits` for 4 of 24 dtype arms and `kind` for 2; it now pins `(kind, storage_bits, reserved)` for all 24 against a table transcribed from the spec, and the token count per width (the 8-bit cluster is nine). A control applies five same-width mutations and an `i16`/`u16` kind exchange to a copy of the real manifest and requires each be reported; a mutation of the normative §6.1 table row for `i16` was caught by both new tests. Item 3 (a discriminating swap vector in the corpus) is not done: it needs a vector home in KISS-Conform.

## 0.4.52 — 2026-10-24 (number proposed; the PM allocates at gate time)

- ROADMAP R3.14 recorded as ruled: CireSnave 2026-10-24 (board 269) chose (b) now, (a) later, when the first foreign reader exists. Also logs ROADMAP R3.5a (KISS#352 residue: no ULP-class moved-NaN vector; 0 of 78 moved rows). Docs only; no spec, test, src or wire change.

## 0.4.51 — 2026-10-24 (number proposed; the PM allocates at gate time)

- HANDOFF only: R3.2, R3.3 and R3.9 are done, so the next-actions list now names the unblocked rows (R3.5, R3.7, R3.6, OPS-6.18-0015) and what waits (R3.14 on CireSnave). No spec, test or wire change; floor unmoved at harness 459 / untested 387.

## 0.4.50 — 2026-10-24 (number proposed; the PM allocates at gate time)

- R3.9 KISS#313, tests only, no spec, src or wire change; floor unmoved at harness 459 / untested 387. `test_conform_emit_consume_correspondence_lint` compares Emit against Consume, so a mandate re-added to BOTH twins (Emit §6.7-0004 and Consume §6.6-0004) stays green while each contradicts its own document's §-0002. New `test_conform_roundtrip_no_comparator_mandate_remains` is the issue's cheap first cut, stated as a TRIPWIRE for one known phrase and not a coherence check: across Emit §6.7-0001..0005 + -0009 and Consume §6.6-0001..0006, "comparator" may appear only as a quoted citation in a sentence that says it was excised. Re-adding the mandate to both twins keeps the correspondence lint green and reddens this one. The general within-document coherence check the issue also proposes is not built.

## 0.4.49 — 2026-10-24 (number proposed; the PM allocates at gate time)

- **De-crediting** (PM ruling 2026-10-24: every claim earned; harness 460 -> 459, untested 386 -> 387, lint unmoved): `KISS-CONSUME-6.4-0007` (category assignment is structure-based) no longer holds a credit. Its named test was a document lint with no consumer to observe, so the credit did not measure the clause's obligation. The `*Test:*` pointer in `spec/consume.md` (clause and §9 row; pointer text only, no normative sentence changes) now names the owed differential `test_consume_taxonomy_structure_based_differential`; the ledger row is `decredited` (a real test is still OWED, ROADMAP R3.14, needs CireSnave's ruling); the old test is renamed `test_consume_taxonomy_doc_lint_four_categories` and its scope comment says the credit was withdrawn. Reported by the ratchet as an honest de-crediting, not a regression; README bound figures follow.

## 0.4.48 — 2026-10-24 (number proposed; the PM allocates at gate time)

- R3.9 KISS#378 option (b) (PM ruling 2026-10-24), comment and ROADMAP only; no spec, src, test-logic or wire change, floor unmoved at harness 460 / untested 386. `test_consume_taxonomy_structure_based` is a document lint credited with an implementational obligation (KISS-CONSUME-6.4-0007, no lifter in the repo). Its doc comment now says so and names the gap as an instance of KISS#458. New ROADMAP row R3.14 records option (a), a `consume_categorization_vectors.json` differential with a reference structural categorizer, as needing CireSnave's ruling because it mints a freeze surface and a source-neutral input format. Not done, and why: de-crediting the clause (precedent KISS#187) would mean changing the `*Test:*` pointer in the Consume spec so the name stops resolving, which moves the floor and edits spec text, not a ledger note; offered to the PM as the alternative.

## 0.4.47 — 2026-10-24 (number proposed; the PM allocates at gate time)

- R3.9 KISS#385, tests only, no spec, src or wire change; floor unmoved at harness 460 / untested 386. `test_synth_decline_taxonomy_complete` (KISS-SYNTH-6.6-0003f) enumerated the crate side from a hard-coded six-entry array, so a seventh `pub const` in `announce::decline_code` passed the whole suite (the comment claimed otherwise). It now also reads the constants the SOURCE declares inside `pub mod decline_code` and requires them to be exactly the six; the issue's own mutation (`PROVISION_TIMEOUT = 0x7`) reddens it, and a control shows the reader counts a seventh on a synthetic module. Of the issue's options this takes (ii), a source-level check; (i), an enum with an exhaustive match, would change the public `decline_code` API and is not taken. It cites the clause (NAMED -> CITED, README `named` 234 -> 233).

## 0.4.46 — 2026-10-24 (number proposed; the PM allocates at gate time)

- R3.9 KISS#376, tests only, no spec, src or wire change; floor unmoved at harness 460 / untested 386. `test_classify_target_fixed_width_juxtaposition` (KISS-CLASSIFY-6.8-0006) validated constants it declared itself, so no change to the spec or the code could redden it. It now reads the `vulkan:sg64.ops-….arith-…` fields from `classify.md` Appendix A and `spec/namespaces/vulkan.md` (which must agree) and runs the fixed-width and delimiter checks on those; controls show the checks reject a non-single-byte juxtaposed member, an unsorted field, an undelimited variable-width field and a same-width delimited one. The issue's own mutation (`ops-abclqrstvw` -> `ops-abclqrstvwXY9` in the spec) now reddens it. It cites the clause (NAMED -> CITED, README `named` 235 -> 234). Design call taken: parse the spec in the harness, rather than move the check to `kiss_vocab.py` or pin the transcription.

## 0.4.45 — 2026-10-24 (number proposed; the PM allocates at gate time)

- R3.9 KISS#381, tests only (comments), no spec, src or wire change; floor unmoved at harness 460 / untested 386. KISS-EMIT-9.2-0001 puts bidirectional traceability in the conformance definition, and none of the 28 Emit named tests cited a clause. Of the issue's three readings this takes (ii): every one of the 28 gains `Enforces: KISS-EMIT-<id>` in its doc comment (`test_emit_spellable_is_not_computable` had no doc comment and gets one), so NAMED 264 -> 235 and CITED rises by the same. Readings (i) and (iii), which would soften the clause, are not taken. `test_emit_traceability_complete` now states its scope: it checks the document against itself, no instrument checks that each test cites its clause, and `kiss_cite_form` polices only the spelling.

## 0.4.44 — 2026-10-24 (number proposed; the PM allocates at gate time)

- R3.9 batch 2, no spec or wire change; floor unmoved at harness 460 / untested 386. Five tests that could not fail now can: KISS#380 (CONTRACT-6.6-0007: `validate` and the test iterate one `GEOMETRY_FIELDS` list, every field is blanked and a destructure fails to compile if the struct grows; `DispatchFields::{field, set_field}` added), KISS#382 (`gelu` added to the anti-fork VOCAB so `gelu_fast` is a prefix near-miss), KISS#383 (f8e5m2 negative finite overflow saturates to 0xFB, never -inf), KISS#384 (new `test_ops_opattrs_framer_does_not_parse_inside`: blobs no schema accepts are framed verbatim), KISS#386 (ANNOUNCE-6.3-0012: all three MBZ offsets decline).

## 0.4.43 — 2026-10-24 (number proposed; the PM allocates at gate time)

- R3.9 KISS#419 (KISS-OPS-6.19-0037), no spec or wire change; floor unmoved at harness 460 / untested 386. Arm (4): new `opattrs::decode_window_param_vector`, the reader the clause requires (a count above `MAX_RANK` is a typed `FieldOutOfRange`, a short blob is `TruncatedBlob`); before, the only guard was an encoder `assert!(len <= 8)` that nothing exercised, so the bound could be raised to 99 with no test red. Arm (3): the existing `validate_reduce_axes` already declines a mask bit at position >= `MAX_RANK` (0x0100 and up); it is now asserted in the named test. The three hard-coded `8`s in `opattrs.rs` (rank, scan, window) now reference `MAX_RANK`, so the co-versioning obligation moves them together.

## 0.4.42 — 2026-10-24 (number proposed; the PM allocates at gate time)

- Tests only, no spec, src or wire change; floor unmoved at harness 460 / untested 386 (R3.9, tests that cannot fail). KISS#490: `test_contract_reserved_tile_mapping` had a control `GeometryAgnostic.validate().is_ok()` that was `Ok(()) == Ok(())`; it is replaced by a document-level claim (the sentinel Dispatch block parses to `GeometryAgnostic`, and the same block with a reserved `thread_mapping = tile_mapping` beside it declines). KISS#377: new `test_conform_split_comparator_not_fourth_class` reads the `DeterminismClass` enum and requires exactly its three canonical members, so a deliberate fourth registration (with its match arms) reddens a test instead of passing on compiler exhaustiveness alone; it cites KISS-CONFORM-6.8-0005 (NAMED -> CITED).

## 0.4.41 — 2026-10-24 (number proposed; the PM allocates at gate time)

- Complex-op oracle (R3.3 per the PM's order (c)), no spec or wire change. `semantics.rs` gains `cmake`/`cre`/`cim`, `cmul` (Annex G recovery on the spec's verbatim trigger), `carg`, `cexp`, `clog`, `csqrt`, `cpow`, with the Annex G rows that govern over the naive decomposition; `tests/semantics_complex.rs` backs nine KISS-OPS clauses (6.18-0003, -0005, -0007 to -0013): harness 451 -> 460, untested 395 -> 386, lint unmoved. Every expected value is transcribed from the clause rows, and each op is paired with its naive decomposition to show where Annex G governs. 6.18-0015 stays unbacked (c64/f32 only). Corrects the 0.4.35 ledger reasons: they said `conformance/` has no op evaluator, but `semantics.rs` already held `cadd`..`cdiv`; the 6.18-0015 row now says what the oracle does and does not cover.

## 0.4.40 — 2026-10-24 (number proposed; the PM allocates at gate time)

- **Correction** (PM ruling 2026-10-24: fix the example, not the clauses): the Appendix C worked contract violated KISS-CONTRACT-6.7-0002 and 6.9-0003, which `check_record_consistency` (0.4.39) made detectable. Appendix C and its golden document now conform, with no normative clause change: the Identity and Capabilities `accept_predicate` are both the real strided `ew2` cell token `sk6|ew2|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f;st/00/v1/d16/f;co/00/v4/d16/f|-` (the old Identity value `ew2/f32,f32,f32/strided/cuda:sm89` and Capabilities value `sk6|ew2|f32` were neither the same nor a valid `structure_key`; the target component now equals `target_capability`), and the Provenance `revision_hash` is `4:deadbeef`, the Identity value. Regenerated `corpus/contract_vectors.json` (golden bytes, `len`/`crc32`, and the single-fault declines derived from it); `contract_section_schemas.rs` fixtures follow. A foreign reader that pinned the old golden bytes must re-pin; `contract_version` and the wire are unmoved. New regression test `appendix_c_golden_document_is_record_consistent`.

## 0.4.39 — 2026-10-24 (number proposed; the PM allocates at gate time)

- Reference record-consistency validator `contract::check_record_consistency` (R3.2/R3.3 per the PM's order (b)), no spec or wire change. Backs four Contract clauses (6.3-0009, 6.7-0002, 6.9-0003, 6.9-0006): harness 447 -> 451, untested 399 -> 395, lint unmoved. New: `IDENTITY_FIELDS`, `GUARANTEES_FIELDS`, `parse_identity_block`, `parse_guarantees_block`, `RecordDecline`. Finding, not fixed here: the Appendix C golden document does NOT satisfy 6.7-0002 (Identity accept_predicate `ew2/f32,f32,f32/strided/cuda:sm89`, Capabilities `sk6|ew2|f32`) nor 6.9-0003 (Identity `4:deadbeef`, Provenance `abc`); changing the golden is a frozen-surface decision for the PM.

## 0.4.38 — 2026-10-24 (number proposed; the PM allocates at gate time)

- Reference codec for the KISS-Synth provision-success frame `PRSP` (`conformance/src/synth.rs`, R3.2 per the PM's go), no spec or wire change. Backs eight Synth clauses (6.4-0001, -0001b, -0001c, -0001d, 6.2-0003, -0003a, -0003b, -0004): harness 439 -> 447, untested 407 -> 399, lint unmoved. `announce::Identity::{encode_into, decode_at}` become `pub(crate)` so the PRSP echo reuses Announce's identity block. Not bound (provider or contract-Identity halves have no subject): 6.4-0001a, 6.3-0006/-0006a, 6.2-0006.

## 0.4.37 — 2026-10-24 (number proposed; the PM allocates at gate time)

- Ledger and HANDOFF only, no spec, test or wire change (R3.2, floor unmoved at harness 439 / untested 407): records a reason for all 96 bare-`untested` Synth rows. `conformance/` has the reused Announce CYRQ/CDEC codec but no PRSP codec, provider or consumer. Every sub-standard now has no empty-reason `untested` row.

## 0.4.36 — 2026-10-24 (number proposed; the PM allocates at gate time)

- Ledger and HANDOFF only, no spec, test or wire change (R3.2, floor unmoved at harness 439 / untested 407): records a reason for all 69 bare-`untested` Contract rows. `conformance/` reads the document framing and the key set of three section blocks, but has no value reader, cross-field validator, resolver or contract producer. Contract now has no empty-reason row.

## 0.4.35 — 2026-10-24 (number proposed; the PM allocates at gate time)

- Ledger and HANDOFF only, no spec, test or wire change (R3.2, floor unmoved at harness 439 / untested 407): records a reason for all 34 bare-`untested` Ops rows (complex-op semantics, op registry and version governance, bitwise decline, IEEE conformance and others). Most lack a subject: `conformance/` has no op evaluator. Ops now has no empty-reason row.

## 0.4.34 — 2026-10-24 (number proposed; the PM allocates at gate time)

- Ledger and HANDOFF only, no spec, test or wire change (R3.2, floor unmoved at harness 439 / untested 407): records a reason for all 35 bare-`untested` Emit rows. Most lack a subject: `conformance/` has no emitter or lifter. Emit now has no empty-reason row.

## 0.4.33 — 2026-10-24 (number proposed; the PM allocates at gate time)

- Ledger and HANDOFF only, no spec, test or wire change (R3.2, floor unmoved at harness 439 / untested 407): records a reason for all 28 bare-`untested` Consume rows. Most lack a subject: `conformance/` has no lifter or emitter. Consume now has no empty-reason row.

## 0.4.32 — 2026-10-24 (number proposed; the PM allocates at gate time)

- Ledger only, no spec, test or wire change (R3.2, floor unmoved at harness 439 / untested 407): records a reason for the 20 remaining bare-`untested` Announce rows (6.0-0001, 6.2-0010, 6.3-0002/-0006/-0007, 6.4-0002/-0003/-0005/-0008/-0010/-0012, 7.1-0003/-0004, 7.2-0001/-0002/-0004/-0005/-0006/-0010, 7.3-0001/-0002; 6.1-0005 got its reason in 0.4.30). Announce now has no empty-reason row; most lack a subject because `announce.rs` is a byte codec with no provider, consumer, role or capability-bit table. Also keeps the `# 0.9.14` comment on the CodeRipper portfolio pin.

## 0.4.31 — 2026-10-24 (number proposed; the PM allocates at gate time)

- Docs only, no spec, tooling or wire change: `conformance/corpus/PROVENANCE.md` records the generator, version and regeneration command for `ops-int-wrap.json` (and the other ten `kiss_mint` bundles); ROADMAP R3.13 records the Windows-only failure of `tools/test_kiss_msrv_step.py`.

- Note for consumers: 0.4.29 (#618) changed **normative text** — KISS-CONTRACT-6.5-0004a, 6.6-0006, 6.7-0006, 6.11-0008 (the launch-scalar symbol vocabulary of a contract); a re-vendor of `spec/` and `conformance/corpus/` is available. `kiss-conformance` is `publish = false`.

## 0.4.30 — 2026-10-24 (number proposed; the PM allocates at gate time)

- Tests and ledger only, no spec or wire change (R3.2): `announce_frames.rs` gains producer-side tests for KISS-ANNOUNCE-6.1-0009, -0014 and -0015, read from the raw encoded bytes (harness 436 -> 439, untested 410 -> 407). 6.1-0005 stays untested with a recorded reason (the version a producer writes is a caller-supplied field, so a test would be circular). The advisory CodeRipper portfolio caller is repinned to coderipper d14a22b (CodeRipper 0.9.14, was 0.9.6; coderipper#142).


## 0.4.29 — 2026-10-24 (number proposed; the PM allocates at gate time)

- Spec text and reference-evaluator change, no wire change (KISS#410, R1.14): `spec/contract.md` §6.5-0004a defines **the launch-scalar symbol vocabulary of a contract** as the symbols its own Interface `positional_signature` declares (not the whole class table), and §6.6-0006, §6.7-0006 and §6.11-0008 now say "of this contract" and use one spelling. The reference `LaunchScalars.ws_bytes` becomes `Option<i64>` so an undeclared workspace declines `UnknownSymbol` instead of reading as `0` (**breaking for a caller constructing `LaunchScalars`**; the crate is pre-1.0). A new test pins that the same expression is accepted where its class is declared and declines where it is not.

## 0.4.28 — 2026-10-24 (number proposed; the PM allocates at gate time)

- Docs only, no spec, tooling or wire change: retracts the premise of the merged `docs/design-298-operand-structure.md` and ROADMAP R1.12 (arity feeds `op_family`; #263 blocked on it) — `op_family` was dropped in a33282c and KISS-CLASSIFY-6.5-0015 derives the cell class without reading an op name.

## 0.4.27 — 2026-10-24 (number proposed; the PM allocates at gate time)

- Docs and CI only, no spec, tooling or wire change: `docs/design-298-operand-structure.md` proposes the per-op operand-structure field (count form, closed role vocabulary, 122 rows; ROADMAP R1.12, KISS#298); the advisory CodeRipper `portfolio` job is re-pinned to `30e012b7`.

## 0.4.26 — 2026-10-23 (number proposed; the PM allocates at gate time)

- CI only, no spec, tooling or wire change: `.github/workflows/conformance.yml` gains an advisory, non-blocking `portfolio` job that calls CodeRipper's reusable portfolio workflow (pinned by SHA). It is not a required check.

## 0.4.25 — 2026-10-23 (number proposed; the PM allocates at gate time)

- Spec text, no wire change (closes KISS#3): `spec/emit.md` §7.2-0001, the Declared-subset definition and Appendix A.5 item 1 no longer say the declared subset is "not yet pinned"; they point at KISS-CONSUME-7.2-0001, which pins the advertisement (canonically-ordered, byte-exact op-name list in the capability channel) and the overlap-not-equality rule. The clause's obligations and its test are unchanged.

## 0.4.24 — 2026-10-23 (number proposed; the PM allocates at gate time)

- Docs only, no spec, tooling or wire change: `ROADMAP.md` puts every open issue on a row (R1.12–R1.29, R2.8, R3.5–R3.12). 23 issues verified resolved or obsolete at `a76aef0` were closed with evidence.

## 0.4.23 — 2026-10-22 (number proposed; the PM allocates at gate time)

- Ledger only, no spec, tooling or wire change: `conformance/UNBACKED.tsv` records a reason for KISS-ANNOUNCE-6.5-0001, -0002, 7.2-0008, 8-0001, -0002 and -0003 (no in-repo subject observes the property; they stay `untested`, floor unmoved at harness 436, lint 44, untested 410).

## 0.4.22 — 2026-10-22 (number proposed; the PM allocates at gate time)

- Ledger only, no spec, tooling or wire change: `conformance/UNBACKED.tsv` records a reason for KISS-OPS-6.11-0001, -0015, 6.14-0004, 6.16-0002, -0007 and -0011 (no executable subject in `conformance/`; they stay `untested`, floor unmoved at harness 436, lint 44, untested 410).

## 0.4.21 — 2026-10-22 (number proposed; the PM allocates at gate time)

- Tooling and ledger only, no spec or wire change: `tools/kiss_ops.py` also lints KISS-OPS-6.13-0001 (every §6.13 row and every §6.18 complex table row carries a non-empty reference decomposition; the clause keeps saying it defines the op's pinned semantics) as a drift guard. Stays `untested`, PARTIAL, floor unmoved at harness 436, lint 44, untested 410.

## 0.4.20 — 2026-10-22 (number proposed; the PM allocates at gate time)

- Tooling and ledger only, no spec or wire change: `tools/kiss_ops.py` also lints KISS-OPS-6.13-0008 (each of `softmax`, `log_softmax`, `rms_norm`, `layer_norm` has a mandatory `u8` `norm_axis` row in §6.19.3; the clause keeps its range and typed decline) and 6.15-0004 (`gelu` decomposes through `erf`, `gelu_tanh` through `tanh`, as distinct rows that never reach each other's op) as drift guards. Both stay `untested`, PARTIAL, floor unmoved at harness 436, lint 44, untested 410.

## 0.4.19 — 2026-10-22 (number proposed; the PM allocates at gate time)

- Tooling and ledger only, no spec or wire change: `tools/kiss_ops.py` also lints the restated text of KISS-OPS-6.12-0001 (the seven scalar-source leaves), 6.12-0002 (`const` carried as exact bits), 6.11-0017 (scatter `updates` broadcast, rank-0 only the degenerate case) and 6.11-0018 (the four empty-axis results) as drift guards. All four stay `untested`, PARTIAL, floor unmoved at harness 436, lint 44, untested 410; no evaluator subject exists in `conformance/`.

## 0.4.18 — 2026-10-21 (number proposed; the PM allocates at gate time)

- Clarification, no wire or token change: KISS-OPS-6.17-0002 states that subnormal preservation is part of bit-stable, so a flush-to-zero kernel is non-conformant and declines `Exact`; no `denorm` field in the `vulkan:` token, no new MathFidelity value, `structure_key` stays `sk6` (PM ruling 2026-10-21, on Baracuda's recommendation and the Vulkane POC). Evidence recorded in `conformance/UNBACKED.tsv`.

## 0.4.17 — 2026-10-21 (number proposed; the PM allocates at gate time)

- Ledger and docs only, no spec, tooling or wire change: `conformance/UNBACKED.tsv` records a reason for KISS-OPS-6.19-0001, -0002, -0013 and KISS-OPS-6.12-0003 (no executable subject in `conformance/`; they stay `untested`, floor unmoved at harness 436, lint 44, untested 410). `HANDOFF.md` rewritten to the post-#604 state.

## 0.4.16 — 2026-10-21 (number proposed; the PM allocates at gate time)

- Tooling and ledger only, no spec or wire change: `tools/kiss_ops.py` also lints the Ops index-ref wire clauses as drift guards: KISS-OPS-6.19-0039 (`index_ref := ref_tag:u8, ref_value:varint`, tag 0x00 slot / 0x01 node, tags >= 0x02 reserved and rejected with a typed decline, node-target bounds, canonical slot) and 6.19-0040 (the `index_outputs` root list, unconditional, after `outputs`, typed decline). Both stay `untested` (PARTIAL, floor unmoved: no decoder subject in `conformance/`).

## 0.4.15 — 2026-10-18 (number proposed; the PM allocates at gate time)

- Tooling and ledger only, no spec or wire change: `tools/kiss_ops.py` also lints the Ops accumulator clauses as drift guards: KISS-OPS-6.17-0007 and -0009 carry one per-cell reference definition (ascending-index, each input rounded to S, each accumulate atom rounded to A, result rounded to S, widest-A cell is the wide reference), and 6.17-0008 still requires a float accumulator at least as wide as the compute dtype, names the diagonal cell and cites -0009. All three stay `untested` (PARTIAL, floor unmoved: no reduction evaluator in `conformance/`).

## 0.4.14 — 2026-10-17 (number proposed; the PM allocates at gate time)

- Tooling and ledger only, no spec or wire change: `tools/kiss_ops.py` also lints two structural-atom clauses as drift guards: KISS-OPS-6.11-0008 (the `reduce` §6.19.3 row fixes `keepdim` at `1` citing the clause, the `prefix_scan` row has no `keepdim` field, the clause still says `prefix_scan` retains all axes) and 6.11-0016 (the clause and the §6.20-0008 enumeration both pin the `scatter` output to `SameAs(dest)` and cite each other). Both rows stay `untested` (PARTIAL, floor unmoved: no evaluator or `scatter` subject in `conformance/`).

## 0.4.13 — 2026-10-17 (number proposed; the PM allocates at gate time)

- Tooling and ledger only, no spec or wire change: `tools/kiss_ops.py` also lints the Ops index-operand and axis clauses as drift guards: the legal index dtype set `{u32, i32, i64}` is one set across KISS-OPS-6.11-0009, 6.11-0019, the 6.19-0017 enum and its byte table; each of `gather`/`scatter`/`index_select`/`embedding`/`scatter_add` carries mandatory `axis`, `index_operand` and `index_dtype` fields in its 6.19.3 row; `sort_network` carries a `u8` trailing `axis` and no index or dtype field; 6.19-0037 pins a `MAX_RANK` a `u8` axis can hold. KISS-OPS-6.11-0009/-0012/-0013/-0014/-0019 stay `untested` with PARTIAL notes (floor unmoved: the typed declines and the producer-side `i64` have no subject in `conformance/`).

## 0.4.12 — 2026-10-17 (number proposed; the PM allocates at gate time)

- Docs only, no spec, tooling or wire change: `HANDOFF.md` rewritten to the post-#599 state.

## 0.4.11 — 2026-10-17 (number proposed; the PM allocates at gate time)

- Tooling and ledger only, no spec or wire change: `tools/kiss_ops.py` also lints §6.17. KISS-OPS-6.17-0004 (no compute-precision spelling `f32s`/`st`/`rm`/`tf32` in the §6.16 storage dtype table, `f32` stays pure storage) moves from `untested` to `lint:kiss_ops`. KISS-OPS-6.17-0006 stays `untested` (PARTIAL, floor unmoved): the lint checks the TF32 pin is self-consistent (retained bits equal the §6.17-0003 floor, `u` = 2^-(bits+1), round-to-nearest-even named); a bit-for-bit rounding reference has no subject in `conformance/`. Floor: lint 44, untested 410.

## 0.4.10 — 2026-10-17 (number allocated by the PM in advance)

- Tooling and ledger only, no spec or wire change: `tools/kiss_ops.py` also lints the §6.19 carrier clauses as drift guards: the §6.19-0003 clause's carrier set equals the §6.19.3 schema table, and each §6.19-0036 non-carrier has no schema row and calls a `reduce`/`prefix_scan`/`sort_network` node in its §6.13 decomposition. Both rows stay `untested` (PARTIAL, floor unmoved: no per-op encoder and no consumer subject in `conformance/`). The README's unbound ledger prose (lint, blocked, definitional counts) is brought to the ledger's real counts.

## 0.4.9 — 2026-10-17 (number proposed; the PM allocates at gate time)

- Tooling and ledger only, no spec or wire change: `tools/kiss_ops.py` also lints the §6.18 complex family. KISS-OPS-6.18-0002 (every decomposition stays inside the closure the clause names, acyclic) and 6.18-0014 (each op's determinism class is derived from its decomposition and compared with the clause lists and the table column) move from `untested` to `lint:kiss_ops`. Floor: lint 43, untested 411.

## 0.4.8 — 2026-10-16 (number proposed; the PM allocates at gate time)

- Tooling and ledger only, no spec or wire change: the §6.13 decomposition-graph lint also covers KISS-OPS-6.14-0006 (ops embedded in a structural atom's scalar body count as references); KISS-OPS-6.13-0002 and 6.14-0001 are recorded `definitional` (true by construction of the checked graph). Floor: lint 41, untested 413.

## 0.4.7 — 2026-10-16 (number allocated by the PM)

- Tooling only, no spec or wire change: `tools/kiss_ops.py` lints the §6.13 decomposition graph (no floor row, every call resolves, acyclic). KISS-OPS-6.3-0003, 6.3-0004, 6.14-0002, 6.14-0003 and 6.14-0005 move from `untested` to `lint:kiss_ops`. Floor: lint 40, untested 416.

## 0.4.6 — 2026-10-16 (number proposed; the PM allocates at gate time)

- HANDOFF rewritten for the post-#593 state (docs only, no behaviour change).

## 0.4.5 — 2026-10-16 (number proposed; the PM allocates at gate time)

- **Clarification, no wire change, no regeneration (ruled A by the PM 2026-10-16, from Baracuda's FINDING on a full-precision f32 FMA cell keyed `.../f32/f32/f32/rm`):** KISS-OPS-6.17-0003 states that `reduced-mantissa-permitted` (`rm`) is a permission, never an obligation: a kernel that does not round operands is admitted under `rm`, and a contracting (FMA) kernel cannot claim `bit-stable` (§6.17-0002). §6.17-0005's verification wording says a probe finding no narrowed input passes. Ledger: 6.17-0003 stays `untested`, with the reason recorded (no kernel subject in `conformance/`, so a vector would be vacuous). A third value for full-precision-with-FMA is a ROADMAP row, not this change.

## 0.4.4 — 2026-10-16 (number proposed; the PM allocates at gate time)

- HANDOFF rewritten for the post-#591 state.
- **Correction to 0.4.3 (§6.7-0006 warning):** the undeclared-accumulator default is **operand 0's dtype**, not "the weight's" (they coincide only when the weight is operand 0). The vector `ctr_weight_first_undeclared_accumulator_defaults_to_weight_dtype` is renamed `..._defaults_to_operand0_dtype`; its bytes are unchanged. New vector `ctr_weight_second_undeclared_accumulator_defaults_to_operand0_dtype` (weight at slot 1, accumulator undeclared) pins the case where the weight is NOT operand 0.

## 0.4.3 — 2026-10-16 (number proposed; the PM allocates at gate time)

- **Reference `ctr` derivation stage (ROADMAP R3.3).** `derive_structure_key` now derives dense-contraction cells: `DerivationCell.contraction: Option<ContractionRoles>` replaces the boolean `contraction_declared` and the `ContractionOutOfScope` decline. The roles are caller hints (§6.6-0012): M, N and K as **operand axes** `{operand, axis}`, batch axes as iteration-frame axes (§6.6-0023), the weight and scale as call-order operand slots.
  - **Spec clarification, no wire change (§6.6-0016):** M, N and K name an axis of an operand, not a frame axis. Under right-alignment `lhs [M,K]` and `rhs [K,N]` share frame axes, so a frame axis cannot name them (the §2.8(d) example `[8,4096] . [4096,4096]` has frame axis 0 = 4096, not M = 8). Batch axes stay frame axes. §6.6-0019's coverage note is rewritten: `<wdt>` is now derived from a cell, and `ctr_weight_role_not_operand_one` is a live detector.
  - **Artifact:** `structure_key_derivation_vectors.json` gains 15 `ctr` vectors (rank-2 to rank-4, batched and not, quantized weight/scale, accumulator + `rm`, and the weight-first undeclared-accumulator trap, warned about in §6.7-0006: `<acc>` defaults to operand 0's dtype, which is the weight's only when the weight is operand 0) and 12 role-hint declines (`ContractionAxisInvalid`, `RoleSlotOutOfRange`, `ContractionNoOutput`, the five batch declines, a reserved weight dtype). `decline_contraction_out_of_scope` is removed. Each cell gains a `contraction` object; `contraction_declared` is kept (true iff it is non-null). Expected bytes are reference output, not hand-derived goldens: a second deriver is what makes them count.
  - **Consumers:** a deriver reading the artifact now has `ctr` cells to reproduce; nothing about an existing token changes (`sk6`, no regeneration).
  - Floor: KISS-CLASSIFY-6.6-0012 and -0016 move from blocked to backed.

## 0.4.2 — 2026-10-16 (number proposed; the PM allocates at gate time)

- **Batch role defined (ROADMAP R1.8, KISS#543; ruled by the PM 2026-10-16 as option A, the editor's recommendation).** New KISS-CLASSIFY-6.6-0023: the batch axes of a `ctr` cell are a caller-declared role hint (never inferred from rank, position or extent, as for the weight, §6.6-0019); the cell is batched iff the declared set is non-empty (a declared axis of extent 1 is batched); the `b<class>` class is that of the product of the batch extents (saturating, §6.5-0008); a batch axis that is out of range, duplicated, also an M/N/K axis, absent from the output or of extent below 1 is a typed decline. §6.6-0012, §6.6-0016, §6.7-0006 and the cell-class table amended to point at it. Code: `derive_batch_class`, `size_class_of`, `BatchRoleDecline`; test ``test_classify_batch_role_derivation`.
  - **No wire change, no regeneration:** a single leading batch axis of a rank-3 cell derives the token the codec always carried; the clause pins what was unpinned (rank above 3, extent 1, several batch axes). `structure_key` stays `sk6`; every vector artifact is byte-identical except the text of the derivation corpus's `scope_note` and one vector `note` (the `ctr` stage is still not built).
  - **What each speaker does:** Unpopped declares the batch axes beside M/N/K (its blocked roles); Fuel passes the declared axes instead of a scalar extent (same number at rank 3); a third deriver reads the clause.
  - Floor harness 433 → 434 (one new clause, backed by a discriminating test); untested and lint unmoved.

## 0.4.1 — 2026-10-16 (number allocated by the PM)

- HANDOFF.md rewritten for the post-#588 state (docs only, no behaviour change).

## 0.4.0 — 2026-10-16 (number proposed; the PM allocates at gate time)

- **BREAKING (wire, pre-1.0 so the second number moves): the `structure_key` bump `sk5` → `sk6`, with the Announce `list_version` `1` → `2`** (board 193 R1.2 A + R1.1 B, one regeneration event; PM [TASK] "GO on the structure_key bump now"). Nothing is frozen. Per-vector old/new: `docs/sk6-vector-changes.md` (105 changed rows: 101 are the `sk5|` → `sk6|` prefix alone, the other 4 are the announce frames; 6 added; 0 removed).
  - **R1.2 A — scale dtype keyed for quantized `ctr` cells only** (§6.6-0022 new; §6.6-0015, §6.7-0006, §6.4-0003, §6.7-0014 amended). The contraction field gains an optional trailing `q<dtype>`: `ctll/d16/i4/f32/bf16/st/qf8e8m0` vs `…/qf16` are now two cells (at `sk5` both derived the unspelled form, so a lookup could return a kernel numerically wrong for the other scale). The scale operand is identified by a caller role hint (as the weight is, §6.6-0019), never by position or dtype; no hint → no component, so such a `ctr` token is its `sk5` spelling with the prefix changed. Non-`ctr` cells are untouched (§6.6-0015 stands). Code: `Contraction.sdt`, `derive_scale_dtype`.
  - **R1.1 B — `op_identity` in every Announce lookup** (§6.3-0013 new; §6.3-0001/-0005/-0006/-0012, §6.4-0001/-0003/-0011/-0012 amended; Synth §6.1-0002/-0004/-0005, §6.6-0004/-0004a/-0004b, §6.7-0003/-0004/-0004b new, mirrored). The availability record becomes `(structure_key, op_identity, revision_hash)` (`op_identity` = u32-LE length in `[1, 4096]` + bytes, right after the key); `list_version` is `2` and `1` is retired (declined, never read as `2`); `CYRQ`, `CRSP`, `CDEC` carry the same block in their identity; the empty identity echoed on a `MALFORMED_REQUEST` decline is now key length 0, op length 0, `revision_present` 0. A hit needs all three to match. Code: `Identity.op_identity`, `AvailabilityRecord.op_identity`, `LIST_VERSION`, `MAX_OP_IDENTITY_LEN`, `AnnounceDecline::OpIdentityLenOutOfRange`.
  - **Stated limitation (PM ruling 2026-10-16):** `CYRQ`/`CRSP`/`CDEC` have no version field, so no frame-version bump or invented field is made now (unfrozen; all speakers regenerate together); recorded in §6.3-0013 and ROADMAP R1.10 (owner: KISS lane as editor; detector: the freeze checklist).
  - **Not changed:** `envelope_version` stays `1` (the 56-byte envelope is untouched); `contract_version` stays `3` (no Contract document field or clause moved; only the embedded `accept_predicate` token prefix is `sk6`); cell-class derivation, the dtype closed set, and every non-`ctr` key except its prefix. The `sk4`/`sk5` decoder-arm policy (§6.7-0014): `sk4` is retired, a bounded `sk5` arm is a MAY through the `sk6` series.
  - **What each speaker must regenerate:** every `structure_key` deriver/keyer (Unpopped's `unpopped_vocab::structure_key`, Fuel's `structure_key_derive.rs`, Baracuda via re-export): emit `sk6`, add the `q<dtype>` component for a quantized `ctr` cell with a designated scale operand, and byte-match `structure_key_vectors.json`. Every Announce/Synth speaker (Baracuda provider, Fuel consumer, Synth targets): write/read `list_version` 2 records and the `op_identity` block in `CYRQ`/`CRSP`/`CDEC`/`PRSP` identities, and byte-match `announce_vectors.json`. Anything persisting an `sk5` token or a `list_version` 1 list must re-derive it (the scale-less `sk5` form does not say which `sk6` cell it was). `kiss-ref` 0.4.0 is bound to `sk4`/`904a4b4`, not to this.
  - Floor harness 430 → 433 (three new clauses, each backed by a discriminating test: `test_classify_quantized_scale_dtype_keyed`, `test_announce_op_identity_length_bounds`, `test_synth_hit_requires_op_identity`); untested and lint unmoved. Regenerated: `structure_key_vectors.json`, `structure_key_derivation_vectors.json`, `announce_vectors.json`, `contract_vectors.json` (prefix only), `dtype_manifest.json` (`token_prefix`); sidecars add the three clauses and classify's `wire_abi_schema_version` is `6`.

## 0.3.6 — 2026-10-16 (number proposed; the PM allocates at gate time)

- HANDOFF.md rewritten for the post-board-193 state (docs only, no behaviour change).

## 0.3.5 — 2026-10-15 (number proposed; the PM allocates at gate time)

- **Sidecars follow the #462 ruling (board 193):** `determinism_class` is dropped from every clause (OPTIONAL, absent = n/a; 768 `null`s removed) and `kiss_sidecar.py` no longer writes it and rejects a present non-enumerant. `wire_abi_schema_version` is set where the sub-standard states its own string: announce `1`, classify `5`, contract `3`. Recorded "none stated (editor: KISS lane, pending ratification)" (the KISS lane is editor of record for all nine until ratified; §8 read in each): conform, consume, emit, grammar (the `1` in its vectors is illustrative), ops, synth. No clause text, clause ID or freeze state changes.

## 0.3.4 — 2026-10-15 (number proposed; the PM allocates at gate time; stacked after #584's 0.3.3)

- **Board 193 #462 ruled (CireSnave verbatim: "Editor and auditor and me. Yes, make desterminism_class optional. wire_abi_schema_version = each sub-standard's own schema string.")**: a freeze needs three signatures (editor-of-record, AUDIT role, steward's signatory); umbrella §5.3/§7.1/§7.3 and the four restatements (Conform §3, §8-0006, §7 role list, Consume §10, Emit 8.2-0004) reconciled. Appendix E: `determinism_class` OPTIONAL (absent = n/a); `wire_abi_schema_version` = the sub-standard's own §8 schema string, UNSET plus one ask where none is stated. Text only; sidecars and `kiss_sidecar.py` follow in a later PR. No clause ID added or retired.

## 0.3.3 — 2026-10-15 (number proposed; the PM allocates at gate time)

- ROADMAP.md and HANDOFF.md record the board 193 rulings R1.1 B, R1.2 A, R1.5 B (docs only, no behaviour change; wire text waits for the next `structure_key` bump).

## 0.3.2 — 2026-10-14 (number proposed; the PM allocates at gate time)

- HANDOFF.md rewritten for the post-board-203/201 state (docs only, no behaviour change).

## 0.3.1 — 2026-10-14 (allocated by the PM)

- **IR-DAG generator and validity self-check (the IN half of board 203 item 3)** (floor harness 429 -> 430, untested 422 -> 421): new `fuzz` module and `tests/fuzz_gen.rs`. A seeded generator of valid scalar-expression DAGs over the ops whose arity the KISS-Ops §6.13 table fixes (ops that resolve through an unreadable decomposition are excluded, and the self-check caught that during development), a typed validity check, and a malformed/near-boundary generator (forward edge, self loop, unknown op, arity +/-1, input index at the bound, root past the end) plus the Grammar codec's `BindSetMismatch`/`BindIndexOutOfRange` declines back KISS-CONFORM-6.6-0005. 6.6-0001 stays `untested`, recorded PARTIAL: roles, ranks, dtypes and OpAttrs sub-vocabularies are not generated. The cross-backend rows stay `blocked`. No spec change.

## 0.3.0 — 2026-10-14 (allocated by the PM)

- **BREAKING (wire, pre-1.0 so the second number moves): the `reduce`/`prefix_scan` `math_fidelity` ordinals are pinned** (board 201, CireSnave verbatim: "Accept Fuel's table."). §6.19.2 gains `math_fidelity`: `0` reserved, `1`=bit-stable, `2`=reduced-mantissa-permitted (the §6.17-0001 member order); `accumulator` stays `0x00` (compute dtype) or the 1-based §6.1-table dtype ordinal. §6.19-0025/-0026 and the §6.19.3 rows spell the field `math_fidelity` (it was `math_precision`; the name is not on the wire, and the PM read the rename as following #478). Appendix E.2's `reduce`/`prefix_scan` blobs are now the 6-byte form (`01 FF FF 01 00 01`, `01 FE FF 01 00 01`, `03 FF FF 01 00 01`) plus a non-default worked blob (`01 FF FF 01 03 02`).
- Code: `opattrs::encode_reduce`/`encode_prefix_scan` take `accumulator` and `MathFidelityOrd` (a breaking Rust API change for any in-tree caller); the generic value encoder mints `reduce` and `prefix_scan` (`not_emitted` is empty; population 133 -> 167, 39 new vectors incl. non-default accumulator and fidelity); `opattrs_vectors.json` field `math_precision` -> `math_fidelity`; a prefix_scan folds exactly one axis (rank-1 scan is `01 00`, never `FF FF`). Floor unmoved: no clause changed status.

## 0.2.44 — 2026-10-14 (number proposed; the PM allocates at gate time)

- **Structural op-DAG equality comparator shipped** (board 203 item 2; floor harness 427 -> 429, untested 424 -> 422): new `structural_dag` module and `tests/structural_dag.rs` back KISS-CONFORM-6.9-0001 and -0002. It resolves non-primitive nodes through the KISS-Ops §6.13 decomposition rows read from `spec/ops.md`, normalizes node/edge order and commutative operand order, and compares node sets, edge sets and OpAttrs bytes; an unreadable (let-bound) decomposition is a typed decline, never a silent primitive. 6.9-0003 stays `untested`, recorded PARTIAL: no emitter or lifter exists, so no round-trip runs. Nothing is re-bracketed (KISS-Ops declares no associativity property). No spec change.

## 0.2.43 — 2026-10-14 (allocated by the PM)

- **Determinism import-site lint** (board 203 item 6; floor lint 34 -> 35, untested 425 -> 424): `tools/kiss_tables.py` gains `check_determinism_import_sites`, so KISS-CONFORM-6.11-0003 is lint-enforced. Synth, Consume, Emit, Contract and Conform must each spell all three KISS-Ops determinism members verbatim and may not re-spell one in a backticked or bold span (`ULP-tolerance`, `Exact-byte`, a bare `order-invariant`). Mutation-checked: a re-spelled member in a copy of `synth.md` fails the tool. Prose and test-name identifiers are out of scope by construction. No spec change.

## 0.2.42 — 2026-10-14 (allocated by the PM)

- **Board 203 out-halves recorded** (ledger only; floor harness 427 unmoved, untested 439 -> 425): CireSnave ruled "I agree with the recommendations", so 14 rows move `untested` -> `blocked`, each note quoting the ruling: canonical-suite-artifact governance (6.3-0003/-0004, 8-0003/-0004/-0005/-0010; waits on #462), oracle-authoring provenance (6.5-0002/-0003/-0005; a record, not a test), and the cross-backend/emitter/lift/promotion fuzzer rows (6.6-0002/-0003/-0004/-0006/-0007; need a suite-registered emitter and a lifter outside this crate). Recategorising is a ledger statement, not coverage. No spec change.

## 0.2.41 — 2026-10-14 (allocated by the PM)

- **Consumer-verify check and opt-in trust-but-verify profile shipped** (board 203 item 1; floor harness 420 -> 427, untested 446 -> 439): new `consumer_verify` module and `tests/consumer_verify.rs` back KISS-CONFORM-6.12-0001/-0002/-0003, 6.13-0011, 7.2-0001/-0003/-0004. The check reuses `comparator_for`/`compare_f32` and the `structure_key` accept-predicate; the `trust-but-verify` cargo feature (off by default) is the profile switch and never alters the default clause verdict. Scalar-unary f32 only; the declared ULP is caller-supplied (no Guarantees-tier ULP reader yet). No spec change.

## 0.2.40 — 2026-10-14 (allocated by the PM)

- Portfolio hygiene (CodeRipper triage 2026-10-14), no behaviour change: `.github/CODEOWNERS` (`* @ciresnave`, WSP-001); top-level `permissions: contents: read` in `conformance.yml` and `traceability.yml` (SUP-008, 10 excessive-permissions findings; every `uses:` was already pinned to a full commit SHA); `docs/glossary.md`, an index of the vocabulary that points at each owning §3 (DOC-009; also serves kiss-ref). `HANDOFF.md` rewritten to the state at 0.2.39. No spec change; floor unmoved.

## 0.2.39 — 2026-10-14 (allocated by the PM)

- **Conform 6.13-0012 backed** (floor harness 419 -> 420, untested 447 -> 446): `test_conform_contract_schema_byte_compare` compares the codec's Appendix C golden document with the committed `corpus/contract_vectors.json` bytes under the exact-byte comparator and checks the seven `[section:N:...]` headings are ids 1..7 in order (flipping a committed byte reds it).
- The other 63 bare `untested` KISS-CONFORM rows each record what was searched for and a control. Findings: no consumer-verify check, structure-directed fuzzer, structural op-DAG equality, canonical suite artifact or profile switch exists in the crate, so none of those has a subject; 6.13-0008 and 6.13-0009 are recorded PARTIAL (floor unmoved). No category change, no spec change.

## 0.2.38 — 2026-10-14 (allocated by the PM)

- Ledger notes only: the 30 bare `untested` KISS-GRAMMAR rows in `conformance/UNBACKED.tsv` each record what was searched for and a control (no synthesis channel, recognizer, KISS-Ops lookup or `op_identity` mapping in the reference crate). No category change, no test added; floor unmoved (harness 419, untested 447). No spec change.

## 0.2.37 — 2026-10-14 (allocated by the PM)

- **Conform 6.13-0003 backed** (floor harness 418 -> 419, untested 448 -> 447): `test_conform_classify_exact_byte_and_registry_bundle` re-emits every bundled golden token under the exact-byte comparator and checks the bundled registry snapshot is versioned and has a row for every namespace the vectors name (renaming the `vulkan` row reds it).
- Grammar 6.6-0003/-0004/-0005 stay `untested`, now recording what was searched for: the reference region model has no cell-class field and `encode` validates neither op names nor role tokens. No reference behaviour invented.
- ROADMAP: R1.4 CLOSED (Unpopped 0.16.0 derives `[8,0]` as `da`/`v1`); R3.2 Classify re-measured 88 backed / 32 ledgered / 0 untraced. No spec change.

## 0.2.36 — 2026-10-14 (number proposed; the PM allocates at gate time)

- `HANDOFF.md` rewritten to the state at 0.2.35 (R3.2 Ops vectors, R2.4 slice 1, R1.4, the Classify tail and its dispositions, the bash-suite wrapper, what waits on rulings). Docs only; floor unmoved (418/34/448).

## 0.2.35 — 2026-10-14 (number proposed; the PM allocates at gate time)

- **Classify untested tail: 5 clauses backed, 11 dispositioned** (ROADMAP R3.2; PM: each disposition names what was
  looked for and a positive control, and `untestable`/`definitional`/`blocked` are NOT counted backed).
  **Backed (floor harness 413 -> 418):** 6.9-0001 (no upstream dependency) and 6.9-0003 (standard library only), as a
  source-level lint over the Classify-tier modules with a control that proves the scan sees imports and driver loaders
  (`tests/classify_dependency_and_carriage.rs`); 6.9-0002 (opaque length-delimited carry: every derivation-vector token
  and arbitrary bytes round-trip an Announce availability list unchanged and the token still parses);
  6.1-0007 (`bool` is one byte, width equals `u8`; every logical cell of `ops-compare-bool.json` has the expected byte
  "non-zero is true" dictates, recomputed from the vector content; `tests/classify_bool_storage.rs`); 6.0-0002 (the §6.0
  statement of the special-value patterns, running the 6.1-0011/6.2-0002 tests). **Dispositioned (each with its basis in
  `UNBACKED.tsv`):** `blocked` on KISS#543 (6.6-0012, 6.6-0016); `definitional` (6.3-0002 and 6.3-0007, unrepresentable in
  the reference crate with a control; 6.7-0011, a statement of absence; 7.1-0001, 7.2-0001, 7.2-0002, 8-0001, 8-0002,
  8-0003, change-control and profile-scoping rules). **Left `untested`, notes now say why:** 6.0-0001, 6.1-0012, 6.3-0004,
  6.3-0009, 6.3-0010, 6.8-0017 (each names the symbol searched for and not found, and a control). The `untested`
  figure moves 464 -> 448: 5 by backing, 11 by recategorisation, which is a ledger statement and not coverage; the
  ENFORCED figure rises by 5 only. No spec or corpus change.

## 0.2.34 — 2026-10-14 (number proposed; the PM allocates at gate time)

- **Classify storage-dtype clauses backed** (ROADMAP R3.2, KISS-CLASSIFY-6.1-0005 dtypes are pure storage, 6.1-0006
  `u32` is an ordinary storage dtype): `tests/classify_storage_dtypes.rs` holds the reference deriver and
  `dtype_manifest.json` to the clauses. 6.1-0005: a dtype row is exactly `{token, kind, storage_bits, reserved}` (no
  precision field), no strict-precision token exists (`f32s`, `f32_strict`, `tf32`, ... each declines as
  `UnknownDtype`, not reserved), and a reduced-mantissa request changes the reduction key through `<mp>` while the dtype
  component stays `f32`. 6.1-0006: `u32` is a 4-byte `uint` like `u8`/`u16`/`u64`, derives as the compute dtype of
  elementwise (differing from `f32` only in the dtype component) and reduction cells, as data beside an `i32` index
  operand and as the index operand, and the index role is the caller's declared slot (no slot, no `ndx`). A control
  would catch a precision field or a u32-specific path. **They agree today**: coverage, not a defect. Scope: the
  REFERENCE keyer only; another implementation's dispatch is what a second deriver (R3.3) adds. Floor harness 411 -> 413,
  untested 466 -> 464 (Classify 83/120); 2 `UNBACKED.tsv` rows removed.

## 0.2.33 — 2026-10-14 (number proposed; the PM allocates at gate time)

- **Classify float formats backed** (ROADMAP R3.2, KISS-CLASSIFY-6.1-0011 the FP8 E5M2 format constants, 6.2-0002 the
  special values of every float dtype by pinned bit pattern): `tests/classify_float_formats.rs` decodes EVERY byte of
  `f8e5m2`, `f8e5m2fnuz`, `f8e4m3fn` and `f8e4m3fnuz` from the format definition (sign / exponent width / mantissa
  width / bias / NaN-and-infinity convention), never from `fp.rs`, and holds the crate's own decoders
  (`e5m2_to_f32`, `e4m3_to_f32`, `bf16_to_f32`, `e8m0_decode`) and the platform's `f32`/`f64` against it. Pinned: E5M2
  max finite 57344, IEEE-style infinities and exactly six NaN bytes, `-0` present; the fnuz variants have bias 16/8, no
  `-0`, no infinity, the single NaN `0x80`, and are byte-incompatible (the same byte `0x3C` is 1.0 vs 0.5); f16/bf16/f32/
  f64 infinities, `-0`, quiet vs signaling NaN (distinct encodings, quiet bit), subnormals; `f8e8m0` per 6.1-0013. A control
  proves the decode distinguishes bias and convention. **They agree today**: coverage, not a defect. Not tested, and said so
  in the file: the `f8e6m2` "defines no special values" statement of absence; no implementation's storage (R4.1). Floor
  harness 409 -> 411, untested 468 -> 466 (Classify 81/120); 2 `UNBACKED.tsv` rows removed.

## 0.2.32 — 2026-10-14

- **`tools/run_with_git_bash.py` — run the three bash-launching suites on a Windows box with WSL** (docs/tooling only):
  `CreateProcess` resolves a bare `bash` to the System32 WSL launcher before `PATH`, so `test_kiss_ratchet_step.py`,
  `test_kiss_msrv_step.py` and `test_kiss_orphan_step.py` failed with `execvpe(/bin/bash) failed` and were carried as
  "unrun (WSL)" through 0.2.22-0.2.31. The wrapper rewrites only a bare leading `bash` in `subprocess.run`/`Popen` to
  Git Bash (no-op off Windows) and runs the suite unmodified; `tools/test_run_with_git_bash.py` (7 controls) is a CI
  step. Measured green at `60c375c`: 8/8, 13/13, 7 controls. No spec, corpus or floor change.

## 0.2.31 — 2026-10-14 (number proposed; the PM allocates at gate time)

- **Classify dtype-table clauses backed** (ROADMAP R3.2, KISS-CLASSIFY-6.1-0002 bit widths, 6.1-0003 numeric kinds,
  6.2-0001 the closed kind set): `tests/classify_dtype_table_clauses.rs` parses the clauses' own enumerations
  (`` `f16`/`bf16` = 16; ...``, `` `float`: `f16`, ...``) from `spec/classify.md` at compile time and holds them against
  `corpus/dtype_manifest.json` (the artifact Fuel, Baracuda and kiss-ref vendor) and `structure_key::DTYPES`, in both
  directions, over all 24 dtypes; independent anchors guard against a parser that returns a plausible wrong map; a control
  proves a changed width, a missing dtype, a changed kind and an extra dtype are each reported. **They agree today**, so this
  is coverage, not a defect. Scope: it pins the clauses' enumerated facts; it exercises no implementation's storage (a
  foreign reader, R4.1). Floor harness 406 -> 409, untested 471 -> 468 (Classify 79/120); 3 `UNBACKED.tsv` rows removed.
  Not touched: 6.1-0007 (bool: its normalization half is Ops'), 6.1-0011/-0012 (formats and layout need a byte-level subject).

## 0.2.30 — 2026-10-14 (number proposed; the PM allocates at gate time)

- **`structure_key_derivation_vectors.json` 33 -> 36 vectors: the innermost axis is axis `rank-1` whatever its extent**
  (KISS-CLASSIFY-6.3-0011 with 6.3-0002 and 6.5-0012; ROADMAP R1.4). Three non-`ctr` cells: `[4,1]` (bucket `da`, `v1`)
  and `[1,8]` (`d8`) are the clause's own worked examples; `[8,0]` is the case Unpopped's CHANGELOG held open as
  "deliberately not changed" and **no earlier vector had an innermost extent of `0`**: bucket `da` from axis 1 (`E = 0`,
  6.5-0012 "covering ... `E = 0`"), not `d8` from the outer axis. The `[8,0]` expected token is reference-deriver output,
  not an independent golden. `derivation_vectors_innermost_axis_is_rank_minus_1_including_extents_one_and_zero` pins the
  three buckets as different. **Artifact change, no spec change; no existing vector's token moved.** New blob
  `697aa54370b51df0e26fe5fbd23ceca8419290c5`; consumers that vendored this file re-vendor (Fuel, Unpopped). Floor unmoved (406/34/471).

## 0.2.29 — 2026-10-14 (number proposed; the PM allocates at gate time)

- **Correction to the R2.4 design note and ROADMAP** (docs only): the note called Fuel "the live pair"; Fuel's own
  GAP-305 divergence test says its `to_canonical_bytes` is an envelope that diverges from §6.19.3 on every carrier op,
  so the live OpAttrs pair count is still 0. The note's §4/slice 2 and ROADMAP R2.4 now say so, record the PM's ruling
  that kiss-ref stays a non-party, and R1.9 is added as a **[rule]** row (the `math_precision`/`accumulator` wire
  encodings for `reduce`/`prefix_scan`, and the Appendix E.2 refresh; boarded in PM item 193, not started).

## 0.2.28 — 2026-10-14 (number proposed; the PM allocates at gate time)

- **`opattrs_value_vectors.json` — the first value-bearing OpAttrs vectors** (R2.4 slice 1, #504;
  `docs/design-r24-opattrs-value-vectors.md`): 133 `encode` vectors (attribute tuple -> exact bytes), 7 default-resolution
  equivalences (§6.19-0005) and 112 distinct pairs, for the 15 carrier ops whose schema is fully pinned. Minted by a
  **generic** schema-driven encoder over the parsed §6.19.2 ordinals and §6.19.3 table (`src/opattrs_value.rs`, bin
  `emit_opattrs_value_vectors`); `tests/opattrs_value_vectors.rs` requires it to agree with the hand encoders in
  `opattrs.rs` on every vector they cover (110 of 133; `max_pool`, `rms_norm`, `layer_norm` are generic-only), reproduces
  Appendix E.2's gather/scatter/reduce_var/avg_pool blobs, and carries controls (swapped field order, unknown token,
  missing field, out-of-range axis). **Same author and same reading of the spec as the hand encoders: a target for a
  second party (Fuel), not independent evidence; umbrella 5.3 condition 1 is not discharged.**
- **FINDING recorded in the artifact (`not_emitted`): `reduce` and `prefix_scan` are NOT minted.** §6.19-0025/-0026 add
  `accumulator` and `math_precision` (sk4, 6 bytes), but §6.19.2 pins no ordinal table for `math_precision` (the clause
  says "the `<mp>` enum ordinal of §6.7-0006", which spells the values `st`/`rm` as text), and Appendix E.2 and the hand
  encoders (`encode_reduce`, `encode_prefix_scan`) still show the pre-sk4 4-byte form. A byte for an unpinned field would
  be fabricated, so the generator refuses; a test turns red if either side is fixed so the list is revisited. The spec
  needs a ruling on the `math_precision` wire ordinals (and a refresh of E.2); that is not made here.
- No spec change; no existing file changed; clause ledger and floor unmoved (406/34/471). Opt-in; not yet run by Fuel.

## 0.2.27 — 2026-10-14 (number proposed; the PM allocates at gate time)

- `docs/design-r24-opattrs-value-vectors.md` — R2.4 design note: a value-bearing `opattrs_value_vectors.json` (encode / equivalence / distinct kinds, ~150-250 vectors by estimate), two KISS-side derivations that must agree, Fuel as the live second party, kiss-ref's role left as a ruling. A proposal; no code, corpus or spec change. Docs only.

## 0.2.26 — 2026-10-14

- **`ops-nextafter.json` — the first `nextafter` vectors, value half** (KISS-OPS-6.9-0003, ROADMAP R3.2): 40 exact-byte
  cells, f32 and f64 over 14 shapes plus 6 raw-bit edge pairs: up/down, equal operands (return `b`, so
  `nextafter(+0,-0)` is `-0`), zero crossing to the smallest subnormal, `+-inf` both ways, max finite <-> inf, the
  subnormal/normal boundary, a power-of-two boundary, and a step onto zero that keeps `a`'s sign. A promote-through-f64
  `nextafter` returns the f64 neighbour of an f32 value (for `1.0` toward `2.0` that is `1.0` again). `mint_nextafter.rs`
  recomputes every cell from an independent monotone-key model. **6.9-0003 is counted as PARTIAL, not backed:** its
  typed-decline half (f16/bf16/f8e4m3fn/f8e5m2) has no vector form, so the floor does not move (harness 406, untested
  471) and the `UNBACKED.tsv` row stays `untested` with a note. Regenerating the other bundles is byte-identical.
  Opt-in file; not yet run through kiss-ref or Fuel. No spec change.

## 0.2.25 — 2026-10-14

- **`tools/kiss_version_sync.py` — the manifest version must equal the newest CHANGELOG heading** (blocking, in the
  `kiss-trace` job, with controls in `tools/test_kiss_version_sync.py`). The manifest had stayed at 0.2.21 while
  0.2.22 and 0.2.23 landed (#558, #559 each wrote an entry and neither bumped it) and nothing failed. The controls
  fail on drift (the real 0.2.21 vs 0.2.23 shape), fail on an absent reading rather than pass, and refuse to read a
  dependency's `version =` as the crate's. CI/tooling only; no spec or corpus change.

## 0.2.24 — 2026-10-14

- `HANDOFF.md` rewritten to the state at 0.2.23 (R3.2 atan2/sqrt vectors, kiss-ref 0.4.2-0.4.4 re-vendors, the PARTIAL
  treatment of 6.8-0003, next actions). Docs only. `conformance/Cargo.toml` is set to 0.2.24: it had stayed at 0.2.21
  while 0.2.22 and 0.2.23 landed (their entries are in this file; the crate manifest was not bumped).

## 0.2.23 — 2026-10-14

- **`ops-sqrt-rounding.json` — the first `sqrt` vectors** (KISS-OPS-6.8-0003, ROADMAP R3.2): 24 f32 cells, class
  **ULP with `ulp_bound` 0** (the correctly-rounded arm): exact squares, one ulp either side of 1 and 2, irrational
  results at odd and even exponents, the largest finite, the smallest normal, three subnormals, `+-0`, `+inf`. A
  `sqrt` built as `x * rsqrt(x)` or `exp(0.5 * log x)` passes a 2-ULP gate and is wrong by one ulp on these.
  **Scope:** only the FIRST arm of 6.8-0003 is pinned; a target that does not guarantee correct rounding is held to
  its declared tier (6.8-0001) by the contract, and is expected to fail these cells (a runner applies them where the
  guarantee is claimed). The sign of a zero result is not discriminated by the ULP comparator. `mint_sqrt.rs`
  recomputes every cell from an independent exact integer square root with explicit RNE (not `f32::sqrt`).
  **6.8-0003 is counted as PARTIAL, not backed:** the floor does not move (harness 406, untested 471) and its
  `UNBACKED.tsv` row stays `untested` with a note saying what is covered (the 6.2-0007 precedent). Regenerating the other bundles is byte-identical.
  Opt-in file; not yet run through kiss-ref or Fuel. No spec change.

## 0.2.22 — 2026-10-14

- **`ops-atan2-quadrants.json` — the first `atan2` vectors** (KISS-OPS-6.9-0001, ROADMAP R3.2): 28 f32 cells,
  class **ULP** (`ulp_bound` 4, never exact-byte, §6.8-0005): one ordinary cell per quadrant (two magnitudes
  each), the signed-zero matrix (`y,x` in `{+0,-0}`), `y = +-0` and `x = +-0` against finite operands of each sign,
  and the `+-inf` matrix (`+-pi/4`, `+-3pi/4`, `+-0`, `+-pi`, `+-pi/2`). `atan(y/x)` passes every `x > 0` cell and
  fails every `x < 0` and `x = +-0` cell. **Oracle caveat:** expected values are f64 libm `atan2` rounded once to
  f32, not correctly rounded (no `atan2` hp atom exists); the special cells are fixed by IEEE 754 Annex F.
  `mint_atan2.rs` recomputes every special cell from a hard-coded rule table (not `f64::atan2`) and asserts
  quadrant membership for the ordinary ones. Backs 6.9-0001: floor harness 405 -> 406, untested 472 -> 471.
  Regenerating the other bundles is byte-identical. Opt-in file; not yet run through kiss-ref or Fuel. No spec change.

## 0.2.21 — 2026-10-14

- `HANDOFF.md` rewritten to the state at 0.2.20 (R3.1 sidecars, integer/bool vectors, next actions). Docs only.

## 0.2.20 — 2026-10-14

- **`ops-compare-bool.json` — the first comparison and `bool` vectors** (KISS-OPS-6.2-0005 / -0006, ROADMAP R3.2): 181
  exact-byte cells with expected dtype `bool`, one byte. (a) `cmp_eq/ne/lt/le/gt/ge` over f32 (ordinary, equal,
  signed zeros, NaN on either side, inf), i32 and u32 (the u32 rows include the `0xFFFFFFFF` vs `1` pair on which a
  signed reading flips the answer); (b) `logical_and/or/not` on `bool` operands holding `0x02/0x7F/0x80/0xFF/0x40`,
  results strictly 0/1. An implementation returning a 4-byte `1.0f32` mask, or forwarding `0x02`, passed every
  earlier vector. Independent models in `mint_compare_bool.rs` (f64 widening, signed/unsigned readings, non-zero
  byte). Backs 6.2-0005 and 6.2-0006: floor harness 403 -> 405, untested 474 -> 472. **6.2-0007 stays unbacked** (its
  bitwise/reduction/scan arms have no cells; the ledger note says what is covered). Opt-in file; no existing file
  changed; not yet run through kiss-ref. No spec change.

## 0.2.19 — 2026-10-14

- **`ops-int-wrap.json` — the first integer vectors** (KISS-OPS-6.2-0002, ROADMAP R3.2): 440 exact-byte cells,
  `add`/`sub`/`mul` over i8/u8/i16/u16/i32/u32/i64/u64 at the five wrap-boundary patterns (0, 1, signed max, signed
  min, all-ones; every ordered pair for `sub`, unordered for `add`/`mul`). A saturating implementation passes every
  earlier vector and differs on at least one cell per (dtype, op) here. Minted by `kiss_mint`
  (regenerating the other five bundles is byte-identical); `mint_int_wrap.rs` recomputes every cell from an
  independent i128 model and asserts the saturating discrimination. Backs 6.2-0002: floor harness 402 -> 403, untested
  475 -> 474; OPS untraced 88 -> 87. **Consumers opt in by vendoring the file; no existing file changed.** Not run
  through kiss-ref yet (a re-vendor task). No spec change.

## 0.2.18 — 2026-10-14

- **Clause sidecars for the remaining six sub-standards** (#144 option A, completes the seed): `spec/sidecar/{announce,classify,conform,contract,ops,synth}.json`
  (768 clauses; all nine sub-standards now have one — per-sub counts in `kiss_sidecar.py --check`). Same
  rules as 0.2.17: seeded once, `--write` refused over an existing sidecar, drift is a `kiss_trace` violation and a CI
  step. `determinism_class` and `wire_abi_schema_version` remain `null`/UNSET pending the ruling (PM item 193). No clause
  text, freeze state or coverage figure changes.

## 0.2.17 — 2026-10-14

- **Clause sidecar, first three sub-standards** (#144 option A, PM-ruled; ROADMAP R3.1): `spec/sidecar/{consume,emit,grammar}.json`
  seeded ONCE from the prose (Appendix E form, `generator: hand-maintained`), `tools/kiss_sidecar.py --check` is the
  KISS-CONFORM-6.2-0004 prose<->sidecar token reconciliation (clause IDs and keyword; byte-deterministic serialization),
  wired into CI with seeded-drift controls (`test_kiss_sidecar.py`, 8) and into `kiss_trace` (drift is a document violation).
  `--write` over an existing sidecar is refused: regenerating from prose is option B and inverts 6.1-0007. **Two Appendix E
  fields are NOT set — `determinism_class` (per clause) and `wire_abi_schema_version` — they are `null` and reported as UNSET
  in every check: a ruling is asked; nothing is guessed, so these sidecars are not yet Appendix-E-valid.** No clause text, no
  freeze state, no coverage figure changes. Remaining sub-standards follow in later PRs.

## 0.2.16 — 2026-10-14

- **`--freeze-ready` stops saying `may freeze`** (#387, ROADMAP R3.1): an `[ OK ]` row now reads "every clause has a backing; whether each backing demonstrates its clause is NOT measured", and the summary carries a NOTE that `satisfy` is an existence reading (a sampled audit found about half of even well-evidenced pointers under-describe their clause). It also prints, per sub-standard, `proven / backed / clauses` — the existing `// Proven:` tier (#278) broken out by sub-standard (sums to the 20 the main report gives): **REPORTS, never gates** (#387 option B, PM-directed). Output only: the predicate, the exit codes and the parsed row/summary shapes are unchanged. Which condition-3 wording, or a per-conjunct obligation, to adopt is a ruling, asked separately.

## 0.2.15 — 2026-10-14

- `ROADMAP.md` (R2.7 count 13 of 13; header says which figures are 0.2.14-fresh) and `HANDOFF.md` refreshed to `9ea8c05d`; names kiss-ref#54. Docs only.

## 0.2.14 — 2026-10-14

- **`ops-transcendental-nan.json` gains one vector (12 → 13): f64 `log` of a signaling NaN** (tcId 13,
  `7FF0000000000001` → `7FF8000000000000`). Fuel's macOS CI leg measured Apple's f32 `logf` returning the
  sNaN UNCHANGED (expf/sinf, and every x86 libm, quiet it): a reference that computes the NaN through a platform
  libm rather than the §6.13 decomposition is not portable on this cell, and the f64 `log` had no cell to say
  whether Apple's `log` does the same. Appended, so tcIds 1–12 are unchanged. **Consumers that pin this file's
  vector count re-pin it** (kiss-ref's `kiss_corpus_vectors.rs` pins 12; vendoring this file without that edit
  fails its blob/count guard, by design). No spec change.

## 0.2.13 — 2026-10-14

- **GitHub Actions pinned to commit SHAs** (PM task, portfolio pin patch 2026-10-14): 15 mutable refs in
  `.github/workflows/conformance.yml` and `traceability.yml` (`actions/checkout`, `upload-artifact`,
  `download-artifact`, `setup-python`) now name the latest release's SHA with the tag in a trailing comment;
  node24 runtimes. CI/tooling only; no spec, harness or corpus change.

## 0.2.12 — 2026-10-14

- `ROADMAP.md` statuses (R0.1, R0.3, R0.4, R3.1, R3.4) and `HANDOFF.md` refreshed to current state. Docs only.

## 0.2.11 — 2026-10-14

- **Three clarifications from the first second-party derivation runs** (Fuel#358/GAP-354, Baracuda's harness):
  KISS-CLASSIFY-6.1-0001 now names the key's **dtype positions** (a non-primary operand's dtype is not one, so
  a reserved dtype there derives a key; an unknown dtype in any operand still declines); 6.6-0009 states the
  **producer side** (a deriver given a reduced axis at or beyond the rank MUST decline — the token it would emit
  is one a reader rejects); 6.6-0014 states that the canonical order is the **caller's** presentation (6.6-0012).
  No valid token changes. **Artifact change** (`structure_key_derivation_vectors.json`, 32 → 33 vectors):
  `decline_reserved_dtype` now puts the reserved dtype at operand 0 (a key position) — the first draft put it at
  operand 1 and **both Fuel and Baracuda correctly did not decline it**; new vector
  `reserved_dtype_at_non_primary_operand_derives` pins the derives-a-token reading; the `cell_note` and the
  `call_order_is_not_canonical_order` note no longer say canonicalization is the deriver's job. Reference
  deriver follows. Still owed by implementations (clause text unchanged, MUST already stated): collapsed
  reduction output must decline (6.6-0009), reduced axis out of range must decline.

## 0.2.10 — 2026-10-14

- **A second C toolchain for the differential slice** (#139, ROADMAP R3.4): `KISS_C_COMPILER` swaps the
  harness's `cl.exe` for a `cl`-compatible driver (`clang-cl`), keeping MSVC's include/lib paths; set-but-
  unusable panics instead of silently falling back to `cl.exe`. New CI job `windows-clang-cl` runs the whole
  suite that way and **fails, never skips, if LLVM is absent**; a test asserts the compiler that runs
  identifies as clang. Not a required status context. **Not demonstrated by this PR's author on this box**
  (no clang here): the job is the evidence, and a red there is a finding about the harness, not about this
  change. The loader stays Win32-only; portability is a separate question. No spec, corpus or artifact change.

## 0.2.9 — 2026-10-14

- **The freeze hard-fail the `strict` job promised now exists** (#524): `tools/kiss_freeze_gate.py` reads each
  spec's front-matter `Maturity stage`; any sub-standard that is **Frozen** in the tree MUST pass
  `kiss_trace.py --freeze-ready <SUB>` or the blocking `kiss-trace` job fails (a promotion in the PR and a
  regression of an already-Frozen sub-standard are both caught). Three outcomes kept apart — CLEAN 0, BLOCKED 1,
  DECLINED 2 (an unreadable stage row or base ref is inconclusive, not a pass). Because the whole tree is
  Draft, the controls (`tools/test_kiss_freeze_gate.py`, 10 tests, run in CI) seed the red and run the real
  `--freeze-ready` once to show the BLOCKED arm is not an artifact of an injected callable. **Not covered:**
  who signed (#462), traceability accuracy (#387), conditions 1 and 2. CI/tooling only; no spec, harness or
  corpus change. Also corrects the 0.2.8 entry's vector counts (32, ten A.1-anchored; first stated 30 and nine).

## 0.2.8 — 2026-10-14

- **New corpus artifact `conformance/corpus/structure_key_derivation_vectors.json`** (32 vectors; R3.3 — corrected in 0.2.9: first written as 30) and the
  reference **emit-derivation stage** it is generated from (`conformance/src/derive.rs`,
  `derive_structure_key`): a RAW cell — operands `(use, dtype, extents, strides, alignment, dequant_form)`,
  target, declared hints (index slot, reduced axes, accumulator, `<mp>`) — to the `structure_key`, or a typed
  decline. Until now the codec round-tripped tokens and derived single facts; nothing derived a whole token
  from a cell (§6.6-0019 names this stage as missing). Ten vectors (9 first stated) reproduce Appendix A.1 goldens **derived
  from raw operands** (their expected bytes are the spec's hand-derived tokens, asserted equal); the rest
  are reference output for a second deriver to cross-check. **Scope: every cell class except `ctr`** —
  the batch role is undefined (KISS#543), so a cell that declares contraction roles is a decline, not a
  guess. Fuel/Unpopped/Baracuda can byte-match their DERIVATION, not only their tokens.
  `KISS-CLASSIFY-6.6-0011` and `-6.6-0014` gain real tests; floor harness 400 → 402, untested 477 → 475.
  No spec text and no existing artifact changes.

## 0.2.7 — 2026-10-14

- **Two Classify clauses gain real tests** (`conformance/tests/classify_tail.rs`, R3.2): KISS-CLASSIFY-6.6-0005
  (`test_classify_structure_key_primary_dtype`: operand-0 by position, scale-at-0 is undefined, field 2 is the
  derived primary) and KISS-CLASSIFY-6.7-0012 (`test_classify_reduction_accumulator_coordinate`: absent = the
  compute-dtype diagonal, a deviating accumulator is carried from the closed dtype set and round-trips,
  unknown/reserved spellings decline, the redundant diagonal is not a second spelling of "absent"). Their
  `UNBACKED.tsv` rows are removed; the coverage floor moves harness 398 → 400, untested 479 → 477. No spec,
  corpus or published-artifact change.

## 0.2.6 — 2026-10-14

- **`ops-transcendental-nan.json` gains a `harness_rule` header key** (the key the two minmax files already carry)
  stating that its cells — class `ULP` with a NaN expected (`nan_provenance` computed) — are compared by NaN-ness
  and quietness per KISS-CONFORM-6.8-0010, never by totalOrder distance, sign or payload. The shared `ulp_metric`
  line read "totalOrder distance" and a first-time reader (Fuel) failed `log(-1)` against a negative qNaN. **One
  file changes (12 vectors untouched); no vector, no schema key a loader needs.** Consumers that vendor it
  re-vendor; nothing else moves.

## 0.2.5 — 2026-10-14

- **New corpus artifact `conformance/corpus/ops-minmax-nan.json`** (44 exact-byte vectors, minted by `kiss_mint`,
  `KISS-OPS-6.16-0009`; #329): f32 and f64 NaN cells for `max_prop`, `min_prop`, `fmax_ieee`, `fmin_ieee` — NaN in
  `a`, in `b`, signaling and quiet, a negative-signed NaN, and both-NaN with distinct payloads. Before it no f32/f64
  corpus cell carried a NaN, so the 72 existing minmax vectors passed for an implementation with the propagating and
  IEEE arms swapped. **Acceptance demonstrated:** `mint_minmax_nan.rs` computes each cell from the §6.13
  decomposition on native floats and asserts that a prop↔ieee swap differs from the published bytes on **every**
  cell. **Independent check:** kiss-ref 0.4.0's evaluator (`eval_op`) reproduces all 44 exact-byte (run in a scratch
  kiss-ref worktree with the file vendored; not committed there). Not covered: inf/subnormal operands (no NaN; the
  value arm is covered by ops-minmax-ordinary/-signed-zero) and narrow dtypes (ops-narrow-select-nan.json).
  `test_fns` figure 711 → 712. Consumers vendor the file; nothing existing changes.

## 0.2.4 — 2026-10-13

- **New corpus artifact `conformance/corpus/ops-rounding.json`** (72 f32 exact-byte vectors, minted by `kiss_mint`,
  `KISS-OPS-6.7-0001`): `floor`, `ceil`, `trunc`, `round_even` over ±0, ±0.5, the ties ±0.5/1.5/2.5,
  one-ulp-either-side-of-an-integer, 2^23, largest finite, ±inf and the smallest subnormals. The four are
  primitive-floor atoms with no decomposition, so a vector is their only cross-implementation pin; the corpus
  had none. **No NaN cell** (§6.7-0002 does not pin which NaN, #396). `test_fns` figure in the conformance
  README moves 710 → 711. Consumers (Fuel GAP-300 was this) vendor the file; nothing existing changes.

## 0.2.3 — 2026-10-13 — docs

- `HANDOFF.md` rewritten as current state. No spec, harness or corpus change.

## 0.2.2 — 2026-10-13 — docs

- `ROADMAP.md`: the ordered list of what each sub-standard must reach and what each consumer needs. No spec,
  harness or corpus change.

## 0.2.1 — 2026-10-11 — corrective

The spec rule is **unchanged** from 0.2.0 (Classify §6.6-0008 as amended by #520); the published goldens
now match it. 0.2.0 was never published (`publish = false`).

- **Seven `sk5` positive vectors changed** in `conformance/corpus/structure_key_vectors.json`: the
  keepdim reduction OUTPUT sub-key's broadcast mask is derived, not `00` — `02` (`[4,8]→[4,1]`), `03`
  (`[4,8]→[1,1]`), `01` (`[8]→[1]`), `0a` (`[2,4,3,5]→[2,1,3,1]`): `reduction_trailing_axis`,
  `reduction_all_axes`, `reduction_rank1_all_axes`, `reduction_subset_mask`,
  `noncontraction_acc_mp_field`, `noncontraction_acc_deviating_f64`,
  `noncontraction_reduction_mp_only`. The Classify Appendix A.1 goldens change the same way.
- **Downstream: re-vendor the corpus from the merged #536 commit, not from `a33282c`.** A deriver that
  follows §6.6-0008 already produces these masks.

## 0.2.0 — 2026-10-11 — **Breaking**

One coordinated schema event: KISS-Classify `structure_key` `sk4` → `sk5`, KISS-Contract
`contract_version` 2 → 3 (#263 ruling D, #520, #477, `dequant_form`). Design:
`docs/design-263-cell-class.md`. Every party that derives or parses a `structure_key`, or reads a
contract, regenerates.

### Breaking

- **`op_family` (24 codes) is replaced by the derived `cell_class`** (`ctr ndx rdc ew1 ew2 ew3 oth`,
  Classify §6.5-0006 / §6.5-0015). No op→class mapping exists; a lookup carries the op identity.
- **Every `structure_key` token re-prefixes `sk5`**; a persisted `sk4` token must be re-derived. The
  `sk3` decoder arm is retired (§6.7-0014).
- **`dequant_form` is keyed**: an operand carrying a `quant` record gains a sixth sub-key component
  `dl`/`dc` (§6.3-0009a).
- **The broadcast mask of an extent-1 own axis no longer depends on its recorded stride** (§6.6-0008,
  #520): such an axis sets its bit whenever the frame extent is > 1.
- **Contract `contract_version` is `3`** and the Guarantees field is **`math_fidelity`**
  (was `math_precision`, #477). The KISS-Ops OpAttrs field also named `math_precision` is a different
  channel and is unchanged.
- **The Contract op-category↔op-family table (§6.3-0006) is withdrawn**; the consistency requirement is
  decided from facts the op declares. Consume `wrong-op-class` uses the same requirement.
- **Published artifact spellings changed**: decline kinds `UnknownOpFamily` → `UnknownCellClass`,
  `ReduceNotGatedToRed` → `ReduceNotGatedToRdc` (new: `RdcWithoutReduce`, `BadDequantForm`); the
  decline vector `unknown_op_family` → `unknown_cell_class`.
- **Golden Contract document**: the Guarantees value was the dtype token `f32` (forbidden by §6.8-0004);
  it is now `bit-stable`.

### Not in this release

- Announce: op identity in every lookup (named follow-on, `docs/design-263-cell-class.md` §6).
- #222 candidate 1 (keying a quantized `gem` cell's scale dtype) — needs its own ruling.
