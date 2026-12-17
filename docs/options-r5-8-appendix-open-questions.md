# Options: the open-question appendices of Conform, Consume and Emit (ROADMAP R5.8)

Read at `origin/main` 51404ddf: `spec/conform.md` Appendix D items 1-7, `spec/consume.md` Appendix D items 1-5, `spec/emit.md` A.5 items 1-4. **A disposition proposal per item: nothing here edits a spec, and every "byte-altering" or normative answer is CireSnave's through the PM.** Scope rule (CireSnave 2026-11-21): KISS concerns itself only with outward inputs and outputs of kernels, which bounds items 4 and 7.

| Item | State at that ref | Recommended disposition | Decider |
|---|---|---|---|
| Conform D1 artifact-byte verification depth, and Emit A.5(4) | **the same question stated twice**: the consumer-verify SHOULD (Conform 6.12) is the only check; framing and identity are pinned, byte verification against `revision_hash` is not | keep one statement (Conform D1), have Emit A.5(4) point at it; answer: consumer verifies `revision_hash` identity only, a declared-Guarantee check stays the provider's claim | PM; normative if upgraded to MUST: CireSnave |
| Conform D2 consumer-verify profile scope | one operative SHOULD, opt-in profile in 7.2-0003 | close as "no further policy": the SHOULD does not sprawl while only one exists; reopen on a second SHOULD | PM |
| Conform D3 fuzzer corpus governance | corpus pinning exists for KISS's own corpus (`PINS.sha256`, R5.21) | adopt the same shape for a fuzzer corpus: a corpus is cited by SHA-256 of its bytes; version it with the suite | PM |
| Conform D4 cross-standard lint scope | the Emit/Consume correspondence lint binds 6.7-0001..-0005 only (6.7-0006 outside it, see Consume D2) | extend to 6.7-0006 now (one range), and to the OpAttrs embedding claims only when a drift is measured | PM |
| Conform D5 certification SLA | **RULED** (CireSnave 2026-10-28, "Promise nothing but we will get to it as quickly as possible.") | written in umbrella 8.3 as one informative sentence | done |
| Conform D6 retire-by-floor detail | 8-0008 states the rule, not the archive duration | needs a ruling: how long a superseded version's frozen suite stays runnable (a number or "indefinitely") | CireSnave |
| Conform D7 nondeterministic reproducibility floor | tolerance is the comparator for the class | a declared tolerance is sufficient; a statistical acceptance criterion is a kernel-internals matter and outside the scope rule | PM |
| Consume D2 / Emit A.5(2) shared round-trip statement | governance resolved (one editor); design open: Consume defers to Emit in three places | extract §6.7 into one shared section both cite (makes asymmetry impossible rather than unlikely); a doc-only restructure, no byte moves | PM (editor) |
| Consume D3 residue honesty across op-set bumps | entries are stamped with the determining op-set version (6.3-0005, 8.1-0002); the migration workflow is unstated | state that a stamped entry is never rewritten by a bump: a consumer re-lifts to get a new entry, and the old stamp stays valid for the version it names | PM; informative sentence |
| Consume D4 wrong-op-class cross-standard | single source is Contract 6.3-0006; one-directional relation | nothing to do beyond keeping the cross-reference; close as a note | PM |
| Consume D5 residue-bearing tag set | defined once (6.3-0004); the Contract `lift_residue` field does not exist yet | **tied to board 684** (the wire shape of the field): close when 684 lands | CireSnave (684) |
| Emit A.5(3) pre-freeze neutrality audit | **not performed**; known negative KISS#229 (`+ - * /` at `c64`/`c128` on a C-family target) | the audit's unit is the (operator, dtype) pair on each target; it is emitter-lane work, not KISS text: named lane Unpopped (reporter of #229) with Baracuda for CUDA; KISS records the result | Unpopped, asked through pm-kernels |

## What this changes

Nothing in the spec. It converts 12 open items into: 1 ruled and written (D5), 7 PM-closable with one informative sentence or one range each (D2, D3, D4, D7, Consume D2, D3, D4), 1 for CireSnave (D6), 1 whose decider depends on the answer (D1 and its Emit duplicate, CireSnave only if upgraded to MUST), 1 tied to 684 (Consume D5), 1 emitter-lane audit (Emit A.5(3)). If the PM agrees, the follow-up is one doc-only PR that edits the appendices to say so.
