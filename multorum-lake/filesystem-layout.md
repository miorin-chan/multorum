---
name: Filesystem Layout
desc: The committed and runtime paths under .multorum.
category:
  - concept
belongs:
  - workspace-model
refines:
  - workspace-model
---

A Multorum project adds a `.multorum/` directory at the repository root.

```text
<project-root>/
  .multorum/
    .gitignore          # committed - ignores runtime directories
    rulebook.toml       # committed - file sets, perspectives, check pipeline
    audit/              # committed - append-only merge audit trail
    orchestrator/       # gitignored - orchestrator-local control plane
    tr/                 # gitignored - managed worker worktrees
  src/
  tests/
  ...
```

`.multorum/.gitignore` contains:

```text
orchestrator/
tr/
```

Multorum verifies these entries during `multorum init` and warns if they are
missing.

Committed project state:

- `.multorum/rulebook.toml`
- `.multorum/.gitignore`
- `.multorum/audit/`

Runtime state:

- `.multorum/orchestrator/`
- `.multorum/tr/`

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [workspace-model](workspace-model.md)
- belongs (from): (none)

> **Sirno generated links end.**
