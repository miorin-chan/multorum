---
name: Perspective Validation
desc: The preflight check for perspective conflict freedom.
category:
  - concept
belongs:
  - core-model
refines:
  - conflict-free-invariant
---

The orchestrator can check whether a set of perspectives satisfies the
conflict-free invariant before creating workers.

`perspective validate` compiles the named perspectives from the current rulebook,
checks them against each other, and checks them against active candidate groups.

With `--no-live`, validation covers only the named perspectives and ignores
active groups.

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [core-model](core-model.md)
- belongs (from): (none)

> **Sirno generated links end.**
