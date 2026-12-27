kind: tools: a retired clause ID can be recorded and stays burned
---
`tools/kiss_sidecar.py` now accepts a sidecar entry with `status: retired` whose ID is still named in the prose but no longer defined, and fails if it is defined again or dropped. `kiss_trace.py` marks a test citing such an ID as a retired cite (KISS-CONFORM-6.2-0003). No clause is retired today and no corpus byte changed (ROADMAP R5.6, retired-ID part).
