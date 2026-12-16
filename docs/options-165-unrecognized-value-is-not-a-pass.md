# Options note: KISS#165, an instrument MUST NOT convert an unrecognized value into a pass

Status: **options for a normative decision, no clause text proposed.** Written 2026-12-16 against `origin/main` 6b406ae9 (conformance 0.37.4). Source: KISS#165 (closed 2026-10-26 by the issue clock as "scheduled", tracked by ROADMAP R3.7; not done as a clause). The issue itself says the clause is "Eric's call, not an editorial follow-on" because it would oblige every implementation's lints.

## What #165 asks

*An instrument MUST NOT convert an unrecognized value into a pass: where it reads a value and cannot evaluate it against the set it knows, that value is a violation, not a skip.* The direction of the tolerance is the point: an unknown value routes to "finding", never to "not applicable". The triggering condition is novelty, so the mechanism fires on exactly the change the instrument exists to catch (a taxonomy growing from four to five).

Three scope questions were left open by the issue: (1) which instruments does it bind, (2) is there a legitimate abstention, (3) does it need its own test or is a mechanized lint the discharge. Question 2 was answered on the issue: the line is whether the value was extracted **as an instance of the thing the instrument checks**; a parser tolerating an optional field never owed a verdict, so it is not abstaining. A clause must therefore be written **relative to a declared domain** (inside the claimed domain an unrecognized value is a finding; outside it, no verdict is owed).

## What is already fixed (measured at 6b406ae9, read not run)

| instance in the issue | now |
|---|---|
| `tools/kiss_tables.py`, the `MathPrecision` count word (`words = {"two": 2, "three": 3}`) | an unreadable or unknown word is appended to the violations (`"... is not one this lint can read"`, line ~357), cited #159 |
| `tools/kiss_tables.py`, the refusal-taxonomy count word (`words = {"four": 4}`) | same shape at line ~400, cited #159 |
| `tools/kiss_trace.py`, the ratchet floor parser accepting any key (#271) | an unknown key is a problem (`"unknown key ... not a ratchet dimension"`, line ~680) and a duplicate key is a problem |

**Control:** the same reading of `tools/kiss_tables.py` finds both `words = {` constructs, and the `kiss_trace.py` floor parser still contains the `isdigit()` value test the issue quoted, so the search can see the sites it reports as fixed. Not measured: whether a fourth instance exists in a tool nobody has grepped for a lookup-miss-routed-to-skip (that is the lint of #148/#159, see option C).

## Options

- **A. A normative clause (Conform), scoped to a declared domain.** Binds KISS's own instruments and any conformance-relevant checker that declares a domain; unrecognized value inside the domain MUST be reported as a violation. Strongest, and the only option that reaches a third party's validator. Weaknesses: the three scope questions are all live (what counts as a "declared domain", who verifies a third party's lint); a clause with no mechanized discharge is exactly the kind 6.1-0004 warns about; and every known instance is already fixed, so no failing case exists to write it against.
- **B. Convention only (CONTRIBUTING.md).** A new evidence convention: a lookup miss on a value the instrument extracted as its subject is a finding. It sits beside conventions 1, 5, 7 and 14, which cover "my check examined nothing" but none of which names a read-and-withheld value. Cheapest, and matches how the three instances were closed (one-line fixes, #159).
- **C. B plus a mechanized check.** Add a lint that flags a lookup miss routed to a skip/`continue`/silent branch in `tools/*.py` (the #148/#159 idea), with a positive control and a seeded miss. Turns the convention into something that fails a build. Weakness: a syntactic detector for "miss routed to skip" has false positives on optional syntax (the very abstention question 2 separates) and needs an allow-list with reasons.
- **D. Nothing further.** The instances are fixed; leave the issue as history.

## Recommendation

**B now, C when a fourth instance or a cheap, low-noise detector exists, and hold A.** A clause that binds third-party instruments should be written against a failing third-party case, and none is on record; the two scope questions that would bite an implementor (domain, verification) are better settled by one convention applied to our own tools first. This is a recommendation, not a ruling; a normative clause is CireSnave's.

## Questions for CireSnave (via the PM)

1. A, B, B plus C, or D?
2. If A is wanted eventually, is "relative to a declared domain" the right shape, and does it bind a candidate implementation's own validators or only KISS's tools?
3. May the convention carry the question-2 answer (value extracted as an instance of the thing checked) as its discriminator?

## What this note did not do

It wrote no clause, changed no tool and moved no byte. The three instances' line numbers are as read at 6b406ae9 and drift on the next edit; grep the quoted constructs instead.
