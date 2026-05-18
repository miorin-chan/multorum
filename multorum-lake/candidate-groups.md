---
name: Candidate Groups
desc: The runtime grouping for workers that share one perspective boundary.
category:
  - concept
belongs:
  - core-model
refines:
  - core-model
---

A candidate group forms when the orchestrator creates the first worker for a
perspective.
The group's base commit is HEAD at the moment of creation.
Its compiled boundary is the perspective evaluated against that snapshot.

Subsequent workers created for the same perspective join the existing group.
They share its base commit and boundary.

If the orchestrator wants a fresh base for a perspective with an active
candidate group, the existing group must first be fully merged, discarded, or
forwarded to HEAD with `perspective forward`.

Only one worker from a candidate group may be merged.
Once one member is merged, the remaining members are discarded.

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [core-model](core-model.md)
- belongs (from): (none)

> **Sirno generated links end.**
