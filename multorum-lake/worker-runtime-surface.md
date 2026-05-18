---
name: Worker Runtime Surface
desc: The runtime files materialized inside each worker worktree.
category:
  - concept
belongs:
  - workspace-model
refines:
  - workspace-model
---

Every worker worktree has its own `.multorum/` directory.
It is separate from the orchestrator's `.multorum/` directory.

At creation time, Multorum materializes:

```text
.multorum/
  rulebook.toml      # snapshot from the base commit
  contract.toml      # worker, perspective, base commit
  read-set.txt       # compiled read set
  write-set.txt      # compiled write set
  inbox/
    new/
    ack/
  outbox/
    new/
    ack/
```

These files are runtime-only and must never be committed.
Multorum installs local ignore rules in each worktree to keep them outside
version control.

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [workspace-model](workspace-model.md)
- belongs (from): (none)

> **Sirno generated links end.**
