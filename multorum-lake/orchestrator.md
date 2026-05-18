---
name: The Orchestrator
desc: The sole coordination authority in a Multorum workspace.
category:
  - concept
belongs:
  - core-model
refines:
  - core-model
---

The orchestrator may be a human, an LLM, or a hybrid.
It is the sole coordination authority.

Its responsibilities are:

- decomposing development goals into tasks
- declaring the rulebook that defines ownership boundaries
- creating, revising, merging, discarding, and deleting workers
- receiving worker reports and resolving blockers
- evolving the rulebook over time

The communication topology is a strict star:

```text
       Orchestrator
      /      |      \
     /       |       \
Worker A  Worker B  Worker C
```

Workers never communicate directly with each other.

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [core-model](core-model.md)
- belongs (from): (none)

> **Sirno generated links end.**
