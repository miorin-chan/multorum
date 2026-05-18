---
name: Perspective Forward
desc: How a live candidate group is repinned to HEAD.
category:
  - concept
belongs:
  - core-model
refines:
  - candidate-groups
---

`perspective forward` moves a live candidate group from its current base commit
to HEAD.
It recompiles the perspective boundary from the current rulebook.

The recompiled boundary must be a superset of the group's current materialized
boundary.
Read and write sets are checked independently.
Boundary expansion is permitted.
Boundary reduction is rejected because it would break the contract live workers
were created under.

Before moving worktrees, Multorum validates the whole live candidate group.
Every live worker must be non-`ACTIVE`.
Every live worker must have a durable replay checkpoint.
Every live worker must still be clean at that checkpoint.

Worktrees are then forwarded one by one.
If a later worker fails to forward, Multorum rolls back every worker already
moved and does not persist the new group base or boundary.
The atomicity boundary is the persisted runtime state, not each individual Git
operation.

Auto-forward applies the same operation from orchestrator actions that already
mean "continue this perspective under current HEAD".
Multorum may auto-forward only after proving that the whole live candidate group
can be forwarded successfully by the normal rules.

Auto-forward is valid only when it is observationally equivalent to the
orchestrator running `multorum perspective forward <perspective>` first and then
retrying the original command.
When that proof is unavailable, Multorum leaves the group unchanged and tells the
user to run the command explicitly.

The rules are:

- it addresses the whole live candidate group for one perspective
- it is never one worker in isolation
- it is rejected unless every live worker in the candidate group is non-`ACTIVE`
- it preserves progress only from a durable checkpoint already recorded for each worker
- the checkpoint is the latest blocking `report` for `BLOCKED` workers
- the checkpoint is the submitted head commit for `COMMITTED` workers
- it rejects dirty or drifted worktrees rather than inventing recovery
- it leaves every forwarded worker in its current non-`ACTIVE` state
- blocked workers still need `resolve`
- committed workers still need `revise`, `merge`, or `discard`
- every successful auto-forward is announced to the caller

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [core-model](core-model.md)
- belongs (from): (none)

> **Sirno generated links end.**
