---
name: Conflict-Free Invariant
desc: The central rule that keeps active candidate groups from interfering.
category:
  - concept
belongs:
  - core-model
refines:
  - core-model
---

The central correctness invariant is:

> A file may either be written by exactly one active candidate group, or read by
> any number of active candidate groups, but never both.

For any two distinct active candidate groups `G` and `H`:

- `write(G) ∩ write(H) = ∅`
- `write(G) ∩ read(H) = ∅`
- `read(G) ∩ write(H) = ∅`

Inside one candidate group, every worker has the same boundary.
Conflict detection belongs at candidate-group level.
Perspective names describe policy.
Candidate groups are the concurrent runtime entities that must not interfere.

The invariant extends to the canonical branch.
While any candidate group is active, the union of every active group's read and
write sets forms the orchestrator exclusion set.
Those are the files the orchestrator must not commit to until the owning workers
are merged or discarded.
The orchestrator may commit freely only to files outside the exclusion set.

Multorum enforces the conflict-free invariant at worker creation time.
The invariant is a runtime property of active candidate groups, not a static
property of the rulebook.
The same set of perspectives may or may not conflict depending on which files
their globs match in a given repository state.

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [core-model](core-model.md)
- belongs (from): (none)

> **Sirno generated links end.**
