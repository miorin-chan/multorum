---
name: Workspace Model
desc: The filesystem surfaces Multorum uses for project and worker state.
category:
  - concept
belongs:
  - architecture-reference
---

The workspace model defines the content containers and filesystem surfaces used
by Multorum.

The shared content container is the bundle.
The project-level runtime root is `.multorum/`.
Committed project state includes the rulebook, ignore file, and audit trail.
Orchestrator runtime state and worker worktrees are local runtime state.

The main project layout is:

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

The project commits `.multorum/rulebook.toml`, `.multorum/.gitignore`, and
`.multorum/audit/`.
Everything else under `.multorum/` is runtime state that does not travel with
the repository.

The runtime names are intentionally short.
`tr/` keeps managed worktree paths compact.
`group/` and `worker/` keep the orchestrator control plane shallow without
forcing unrelated state updates into one monolithic file.

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [architecture-reference](architecture-reference.md)
- belongs (from):
  - [audit-trail](audit-trail.md)
  - [bundles](bundles.md)
  - [filesystem-layout](filesystem-layout.md)
  - [git-worktrees](git-worktrees.md)
  - [orchestrator-runtime-surface](orchestrator-runtime-surface.md)
  - [worker-runtime-surface](worker-runtime-surface.md)

> **Sirno generated links end.**
