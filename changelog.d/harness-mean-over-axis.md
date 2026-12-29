kind: additive (conformance harness)
---
- **Conformance harness** (ROADMAP R5.12, one item): `reduce_mean` over axis 1 (only) of a rank-2 tensor is now differenced as `div(reduce(sum, x, axis), extents[axis])`, with two dissimilar C kernels accepted and a divide-by-total-count kernel caught. No spec, corpus or wire change.
