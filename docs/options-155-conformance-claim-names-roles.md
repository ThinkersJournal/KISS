# Options note: KISS#155 (RFC), a conformance claim MUST name the roles it covers

Status: **options for a normative decision, no clause text proposed.** Written 2026-12-16 against `origin/main` 6b406ae9 (conformance 0.37.4). Source: the RFC KISS#155 (closed 2026-10-26 by the issue clock as "scheduled", tracked by ROADMAP R3.7; not done). Read from the issue text: the body and the comments up to 2026-10-26 were read, each comment only to its first ~1,100 characters, so later paragraphs of long comments are not reflected here.

## What the RFC asks

(a) A conformance claim MUST name the role(s) it covers (provider, consumer, emitter, reader, from the umbrella's role vocabulary); a role the implementation does not occupy MUST appear as an **explicit exclusion**, not an omission. (b) An exclusion MUST be **measured**, carrying a positive control showing the query can find the thing it reports missing. (c) The exclusion MUST **fail loudly when it stops being true**. Its motivating case is Fuel: no token-recognition surface (zero dtype-token parse arms in the seam crates against 116 op-token arms in `fkc/lower.rs`), so Fuel is neither non-conformant with a duty it cannot occupy nor able to claim reader conformance.

Resolved or sharpened on the issue (from the text read): the control is expressible as a **query over published source at a named commit**, not a private CI job (reproducible, not executed); "operand descriptor" is the defined §6.3 structure, not any description of operands; (c) must also be able to observe a trigger living in a **dependency** (Fuel's `u32` decline lapsed when `baracuda-kernel-vocab` gained `ElementKind::U32`); (b) needs a reason to believe a "nothing found" (a control pointed at a stale tree is a false clean, so name the ref); a claim must name its **instrument**, since the token grammar, vocabulary and capability instruments see different sets (14, 24 and 11 for Fuel); and an exclusion should say whether it is a **decision or a limit**. A cross-project coverage taxonomy (Baracuda's) was ruled out of KISS's scope; only the decision-or-limit distinction was kept.

## What KISS says today (measured at 6b406ae9, read not run)

- Roles are defined **against a surface** in the umbrella (§3.6: consumer, provider, producer / emitter, implementation), so (a) has its vocabulary already.
- `spec/conform.md` has Conform 6.1 clauses up to `KISS-CONFORM-6.1-0008` (the matrix, the sidecar, the coverage set). The `6.1-0009`..`-0011` ids the RFC names as "in flight" are **not in the file** (search for `6.1-0009` to `6.1-0019` finds none; **control:** the same search finds `6.1-0008`), and the "state the method and what it did not examine" rule lives as **CONTRIBUTING convention 1**, not as a clause. The RFC's "(a) lifts 6.1-0011 to normative text" therefore lifts a convention, not an existing clause.
- A claim has no defined form today: no file, schema or tool says what "conformant with KISS-Classify" covers.

## Options

- **A. A normative clause (Conform §6.1 family) plus a claim form.** A conformance claim MUST name its roles, instrument and ref, and carry each exclusion as `{query, positive control, commit, watch}`, with a one-line decision-or-limit field. Closest to the RFC and to what a conformance standard exists to do. Weaknesses: the suite cannot execute a third party's CI, so the clause is checkable only by re-running a query over published source at a commit, which needs a claim file format; and the watch (c) for a dependency-borne trigger has no mechanism KISS can mandate.
- **B. A claim format and a checker, with no new MUST.** Define the claim record (roles, exclusions, evidence fields) as an informative template plus a tool that validates one, and let implementors adopt it. Gets the evidence shape without binding anyone; weaker than the RFC's MUST, and a template nobody is obliged to use leaves the role-blind claim as the default.
- **C. Convention only (CONTRIBUTING.md).** Fold (a) to (c) into convention 1 and its neighbours: when you assert a role is absent, give the query, its control and the ref. Cheapest, and matches where the 6.1-0011 idea already lives; but binds only our own claims.
- **D. Nothing further.** Fuel's own exclusion statement already follows the pattern; leave it as precedent.

## Recommendation

**A in a narrow form, written after one more claimant exists, with B's checker as its discharge; C now for our own claims.** The RFC's problem is real and has a worked cosigned instance, but a clause obliging third parties needs a claim format and a way to re-run the control, and only one claimant (Fuel) has written such a claim. Until a second claimant does, record the pattern as convention 1's extension (C) and design the claim record (B) from Fuel's actual statement. This is a recommendation, not a ruling; normative text is CireSnave's.

## Questions for CireSnave (via the PM)

1. A, B, C or D, and if A, now or after a second claimant?
2. Is a claim's evidence required to be a **query over published source at a named commit** (the resolved Q2), and may KISS accept that as the whole of "measured"?
3. Do the role vocabulary of umbrella §3.6 and the three instruments (token grammar, vocabulary, capability) belong in the claim form, or only the roles?

## What this note did not do

It wrote no clause, changed no tool and moved no byte. It did not re-read every long comment on #155 to the end. The Fuel numbers (116, zero, 14, 24, 11) are quoted from the issue, not re-measured here.
