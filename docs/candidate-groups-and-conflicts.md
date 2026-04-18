---
updates:
  - orchestrator-model
  - perspective-operations
  - worker-lifecycle
  - orchestrator-runtime-surface
  - cli-initialization-and-perspectives
  - cli-orchestrator-worker-commands
---

# Candidate Groups and Conflicts

See also: [Docs Index](index.md), [Orchestrator Model](orchestrator-model.md), [Perspective Operations](perspective-operations.md).

## Candidate Groups

A candidate group forms when the orchestrator creates the first worker for a perspective. The group's base commit is HEAD at the moment of creation, and its compiled boundary is the perspective evaluated against that snapshot. Subsequent workers created for the same perspective join the existing group and share its base commit and boundary.

If the orchestrator wants a fresh base for a perspective that already has an active candidate group, the existing group must be fully merged or discarded first, or forwarded to HEAD via `perspective forward`.

Only one worker from a candidate group may be merged. Once one member is merged, the remaining members are discarded.

## Conflict-Free Invariant

The central correctness invariant is:

> **A file may either be written by exactly one active candidate group, or read by any number of active candidate groups, but never both.**

For any two distinct active candidate groups `G` and `H`:

- `write(G) ∩ write(H) = ∅`
- `write(G) ∩ read(H) = ∅`
- `read(G) ∩ write(H) = ∅`

Inside one candidate group, every worker has the same boundary. Conflict detection belongs at the candidate-group level, not at the level of perspective names: perspectives describe policy, candidate groups are the concurrent runtime entities that must not interfere.

The invariant extends to the canonical branch. While any candidate group is active, the union of every active group's read and write sets forms the *orchestrator exclusion set* — files the orchestrator must not commit to until the owning workers are merged or discarded. The orchestrator may commit freely only to files outside the exclusion set.

Multorum enforces the conflict-free invariant at worker creation time. The invariant is a runtime property of active candidate groups, not a static property of the rulebook — the same set of perspectives may or may not conflict depending on which files their globs match in a given repository state.
