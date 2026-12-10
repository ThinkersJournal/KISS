# Audit: `harness` credits that observe the document (#458)

**Informative. No normative text.** The 35 mismatched clauses were de-credited afterwards (see the end). Read at `origin/main` `b0f0742`
(screen first run at `2fd3f2b`). PM ruling 2026-11-03: a mutation audit plus a sample, with the sample
size and rubric stated; a `document:` label only for what the audit confirms. ROADMAP R3.6.

## Answer

Of **578** clauses backed by a test, **58 are confirmed `document:`** (their tests observe spec or
registry text, not an implementation). That is far more than the one instance #458 measured.

| | Clauses | Meaning |
|---|---|---|
| `document:`, clause binds the document | 23 | Right subject. It is still not behavioural coverage. |
| `document:`, clause binds an implementation | 35 | **The #458 mismatch.** The implementation could be broken and the test would stay green. |

A separate, smaller class turned up: three clauses whose test checks only a function written inside the
test file (`KISS-CLASSIFY-6.1-0014`, `-6.1-0015`: the MX decode and packing; `-6.8-0007`: FNV-1a). These
observe neither the document nor the library.

## Rubric

A clause is `document:` when **every** test backing it takes all the values it asserts on from
`spec/*.md`, a registry file, or constants transcribed from them, so that no change to library code can
fail it. It is a **mismatch** when, in addition, any conjunct of the clause obliges something other than
the text itself: a reader, writer, lifter, emitter, comparator, conformance claim or build.
The first half is mechanical or mutation-checked. The second half is one reader's judgement of the clause
text, and is the part to dispute.

## Method

1. **Screen (all 578).** For each backing test, follow the helper functions it calls in its file and in
   `tests/common`, and ask whether any imported library name appears. 517 reach the library, 56 read only
   spec text, 5 reach neither (read by hand: one is `document:`, three are test-local, one,
   `KISS-CONFORM-6.5-0016`, tests the harness's own sweep, which is what its clause binds).
2. **Sample (24 of the 513 library-reaching clauses at `2fd3f2b`, `random.Random(458)` over the sorted
   clause ids).** Each read by hand, to find
   what the screen passes and should not. 22 observe library code, 1 a committed vector file
   (`KISS-OPS-6.9-0001`), and **1 only the document**: `KISS-CONTRACT-6.3-0001`.
3. **Mutation.** `appendix_c_identity_block()` made to return an empty vector:
   `test_contract_identity_field_schema` (6.3-0001) **passed**; the control
   `test_contract_document_field_order`, which does call the builder, **failed**.

## Limits

- 1 in 24 does not size the remainder well: the 95% interval is roughly 0 to 20% of the unread
  library-reaching clauses. **58 is a floor.**
- Where a file glob-imports the library, the screen counts any public name, so it errs toward "reaches
  the library".
- A test that calls the library can still observe the wrong subject. Only per-clause mutation shows that.

## `document:`, clause binds an implementation (35)

| Clause | Backing test(s) |
|---|---|
| `KISS-CONFORM-6.1-0005` | `test_conform_coverage_normative_only` |
| `KISS-CONSUME-6.0-0001` | `test_consume_determinism_class_exact_byte` |
| `KISS-CONSUME-6.1-0004` | `test_consume_input_structure_graph` |
| `KISS-CONSUME-6.3-0001` | `test_consume_completeness_tracks_lift_fraction` |
| `KISS-CONSUME-6.3-0004` | `test_consume_residue_entry_tagged` |
| `KISS-CONSUME-6.3-0008` | `test_consume_residue_entry_schema` |
| `KISS-CONSUME-6.4-0002` | `test_consume_taxonomy_mece_ordered` |
| `KISS-CONSUME-6.4-0003` | `test_consume_refusal_not_a_kernel` |
| `KISS-CONSUME-6.4-0004` | `test_consume_refusal_wrong_op_class` |
| `KISS-CONSUME-6.4-0005` | `test_consume_refusal_unrecognized_but_expressible` |
| `KISS-CONSUME-6.4-0006` | `test_consume_refusal_inexpressible_residue` |
| `KISS-CONSUME-6.4-0008` | `test_consume_decline_vs_residue_partition` |
| `KISS-CONSUME-6.6-0004` | `test_consume_roundtrip_tier_selected_by_determinism_enum` |
| `KISS-CONSUME-6.6-0005` | `test_consume_emit_are_siblings_no_edge` |
| `KISS-CONSUME-7.1-0001` | `test_consume_mandatory_core` |
| `KISS-CONSUME-8.1-0001` | `test_consume_version_bump_rule` |
| `KISS-CONSUME-8.1-0002` | `test_consume_residue_opset_relative` |
| `KISS-CONSUME-9.1-0001` | `test_consume_claim_prerequisite_closed` |
| `KISS-CONTRACT-6.3-0001` | `test_contract_identity_field_schema` |
| `KISS-CONTRACT-6.4-0001` | `test_contract_semantics_mandatory` |
| `KISS-CONTRACT-6.6-0001` | `test_contract_dispatch_field_schema` |
| `KISS-CONTRACT-6.7-0004` | `test_contract_capabilities_determinism_from_ops` |
| `KISS-CONTRACT-6.8-0004` | `test_contract_math_fidelity_imported` |
| `KISS-CONTRACT-6.8-0006` | `test_contract_guarantees_cost_provenance` |
| `KISS-CONTRACT-6.8-0007` | `test_contract_cost_single_home` |
| `KISS-EMIT-6.0-0001` | `test_emit_determinism_class_exact_byte` |
| `KISS-EMIT-6.2-0004` | `test_emit_partition_complete_by_closure` |
| `KISS-EMIT-6.3-0004` | `test_emit_infix_operators_gated_on_audit` |
| `KISS-EMIT-6.3-0006` | `test_emit_structural_driver_decisions_audit_exempt` |
| `KISS-EMIT-6.4-0004` | `test_emit_type_spelling_emitter_supplied` |
| `KISS-EMIT-6.4-0006` | `test_emit_spellable_is_not_computable` |
| `KISS-EMIT-9.1-0001` | `test_emit_claim_prerequisite_closed` |
| `KISS-EMIT-9.2-0001` | `test_emit_traceability_complete` |
| `KISS-OPS-6.13-0012` | `test_ops_matmul_addend_input` |
| `KISS-SYNTH-6.4-0001h` | `test_synth_entry_point_resolves_in_artifact` |

## `document:`, clause binds the document (23)

| Clause | Backing test(s) |
|---|---|
| `KISS-CLASSIFY-6.8-0004` | `test_classify_target_capability_set_owned_by_namespace` |
| `KISS-CLASSIFY-6.8-0006` | `test_classify_target_fixed_width_juxtaposition` |
| `KISS-CONFORM-6.11-0001` | `test_conform_emit_consume_correspondence_lint` |
| `KISS-EMIT-6.0-0002` | `test_emit_mathprecision_imported_verbatim` |
| `KISS-EMIT-6.0-0003` | `test_emit_determinism_enum_imported_verbatim` |
| `KISS-EMIT-6.0-0004` | `test_emit_mathprecision_orthogonal_not_dtype` |
| `KISS-EMIT-6.1-0005` | `test_emit_defines_no_source_language` |
| `KISS-EMIT-6.2-0001` | `test_emit_partition_disjoint` |
| `KISS-EMIT-6.2-0002` | `test_emit_constants_are_emitter_supplied` |
| `KISS-EMIT-6.2-0003` | `test_emit_unproven_decision_defaults_to_emitter` |
| `KISS-EMIT-6.2-0005` | `test_emit_structural_decisions_audit_exempt` |
| `KISS-EMIT-6.3-0001` | `test_emit_driver_spells_dag_topology` |
| `KISS-EMIT-6.3-0002` | `test_emit_driver_spells_operand_binding` |
| `KISS-EMIT-6.3-0003` | `test_emit_driver_spells_index_arithmetic` |
| `KISS-EMIT-6.3-0005` | `test_emit_driver_spells_control_flow` |
| `KISS-EMIT-6.4-0003` | `test_emit_transcendental_spelling_emitter_supplied` |
| `KISS-EMIT-6.5-0001` | `test_emit_neutrality_audit_manifest_is_freeze_precondition` |
| `KISS-EMIT-6.5-0002` | `test_emit_audit_moves_unproven_spelling` |
| `KISS-EMIT-6.5-0003` | `test_emit_audit_hunts_const_lit_siblings` |
| `KISS-EMIT-6.7-0008` | `test_conform_emit_consume_correspondence_lint` |
| `KISS-EMIT-7.1-0001` | `test_emit_mandatory_core` |
| `KISS-EMIT-8.1-0001` | `test_emit_abi_version_bump_rule` |
| `KISS-EMIT-8.1-0002` | `test_emit_no_abi_bump_on_compatible_change` |

## Remedy taken

pm-kernels, 2026-12-10: the 35 clauses that bind an implementation are `decredited` in `UNBACKED.tsv`, each note
prefixed `document:`; no new category and no change to `kiss_trace`. Before the move all 35 clause texts and tests
were read one by one, and each was confirmed. Their tests still run, renamed `doc_lint_*`. The `harness` floor
went from 578 to 543. The sample above (24 clauses) and the rubric are unchanged; screen-only hits did not move.
The 23 clauses that bind the document keep their credit.
