# Options note: KISS#167, injectivity of wire identities

Status: **options for a normative decision, no clause text proposed.** Written 2026-12-16 against `origin/main` 6b406ae9 (conformance 0.37.4). Source: KISS#167 (closed 2026-10-26 by the issue clock as "scheduled", tracked by ROADMAP R3.7; not done).

## What #167 asks

Three rules. (1) Where an output is a wire **identity**, the map MUST be injective: two inputs sharing one output make the key stop identifying what it claims to. (2) Where an output is a **classification** (a consumer's `DType -> ElementKind`), injectivity is NOT required, and a clause demanding it would be false. (3) For **diagnostics**, a distinction stated in prose MUST be carried in the returned value, and the ladder is: comment, then a test, then a constructor that cannot build the wrong state.

## What KISS says today (measured at 6b406ae9, read not run)

| wire identity | states injectivity | a check over the published file |
|---|---|---|
| decline kinds of the reference artifact | **yes**, KISS-CONFORM-6.3-0006 | `test_published_declines_are_injective_by_token` (vector count and distinct-token count asserted against each other, with a vacuity guard); a second, code-side `decline_wire_kinds_are_injective` is marked harness-internal |
| dtype tokens | **by enumeration only**: KISS-CLASSIFY-6.1-0001 lists exactly 38 tokens, so two equal tokens would make 37; no clause uses the word | no assertion over the 38 as a set was found; `test_classify_dtype_token_spelling` and `test_classify_operand_dtype_in_set` check spelling and membership |
| op names / op tags (`encode_tag`) | not stated (KISS-GRAMMAR-6.3-0002 says a flavor is a distinct op name) | `conformance/tests/grammar_tag.rs` records that an injectivity assert over `encode_tag` was skipped as tautological |
| target tokens `<namespace>:<capability>` | charset and shape (KISS-CLASSIFY-6.8-0003), not distinctness across namespaces | none found |
| capability bits, decline codes (u32) | not stated | none found |

"None found" is a grep over `spec/`, `conformance/tests/` and `tools/` for `injectiv`, `pairwise distinct`, `unique`, `one spelling` and set-cardinality assertions, not an audit of every test: a check whose name does not say so could exist and not be listed. **Control:** the same search finds 6.3-0006 and its test, the first row.

## The tension to settle first

KISS-CONFORM-6.3-0006's own reasoning is that injectivity over the **generating enumeration** proves a property of the code while the obligation is a property of the **file** a consumer binds to. Any new clause here should be written against the published artifact, or it reproduces the failure 6.3-0006 was written to prevent.

## Options

- **A. One general clause (Conform).** "A map whose output is a wire identity MUST be injective over the published artifact; a classification map need not be." Short, and states rules 1 and 2 once. Weakness: it needs a list of which maps are identities, or it is untestable (what is the enumeration?); the list is the real content and will be edited whenever a field is added.
- **B. Per-identity clauses where each table is defined (Classify, Grammar, Ops, Announce).** E.g. "no two dtypes share a token" beside 6.1-0001, "no two op names encode to one tag" in Grammar, each with a test over the published vectors. Matches the 6.3-0006 shape and each clause has an obvious enumeration. Weakness: more clauses (about 4 to 6), several of them restating what an exact list already implies.
- **C. Convention only (CONTRIBUTING.md), no clause.** Rules 1 to 3 go in as a convention; the one existing clause (6.3-0006) stays the only normative instance. Cheapest; rule 3 (types) is a statement about implementers' language types, which a clause cannot mandate anyway ("a clause that mandates a location rather than a property will be unimplementable somewhere", #167 itself).
- **D. Nothing further.** Leave 6.3-0006 alone; accept that the dtype, op-tag and target tables are enumerated and that a collision would be caught by their exact-list clauses.

## Recommendation

**B for the two identities that are not already pinned by an exact list (op tags, target tokens across namespaces), plus C for rules 2 and 3**, and no new clause for the dtype table (the exact 38-token list already forces distinctness; add one set-cardinality assertion over the 38 as a test of 6.1-0001, which is a test change, not a clause). Rule 2 should be stated in the same convention so a later author does not turn "wire identities" into "every mapping". **Not recommended: A**, for the missing enumeration. This is a recommendation, not a ruling; a normative clause is CireSnave's.

## Questions for CireSnave (via the PM)

1. Which of A, B, C, D (or B plus C as above)?
2. If B: are op tags and cross-namespace target tokens the right two, and may the dtype row be handled as a test only?
3. Rule 3 (the diagnostic ladder): convention text only, as recommended, or is it wanted in a spec clause for readers of the Contract and Announce decline codes?

## What this note did not do

It wrote no clause, changed no test and moved no byte. The Fuel and Unpopped instances in #167 (`fuel-cuda-backend/src/storage.rs`, `TokenDecline`, `AccMp`) were read from the issue text, not re-measured here.
