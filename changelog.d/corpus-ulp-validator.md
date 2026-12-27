kind: tools: a second engine re-derives the ULP cells of the oracle corpus
---
`tools/validate_corpus.py` now re-derives the oracle corpus's ULP cells with mpmath (`tools/corpus_ulp.py`), and CI runs it over every bundle that has one. All 222 cells agree. No corpus byte changed (ROADMAP R5.12, ULP part).
