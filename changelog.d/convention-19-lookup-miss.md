kind: CONTRIBUTING convention 19, a lookup miss is a finding (KISS#165, board 674 B)
---
`CONTRIBUTING.md` gains evidence convention 19: a lookup miss on a value an instrument extracted as an instance of the thing it checks is a finding, never a skip. It records the three fixed instances (`tools/kiss_tables.py` twice, the `tools/kiss_trace.py` floor parser), points at `docs/options-165-unrecognized-value-is-not-a-pass.md` for the options, and carries its own revisit trigger (a fourth instance, or a low-noise detector). CONTRIBUTING only: no clause, no lint, no byte change.
