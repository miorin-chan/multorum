---
updates:
  - bundles
  - rulebook-template
  - rulebook-overview
  - orchestrator-runtime-surface
  - worker-runtime-surface
  - cli-initialization-and-perspectives
---

# Workspace Layout

See also: [Docs Index](index.md), [Bundles](bundles.md), [Orchestrator Runtime Surface](orchestrator-runtime-surface.md).

A Multorum project adds a `.multorum/` directory at the repository root:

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

The project commits `.multorum/rulebook.toml`, `.multorum/.gitignore`, and the contents of `.multorum/audit/`. Everything else under `.multorum/` is runtime state that does not travel with the repository.

`.multorum/.gitignore` contains:

```text
orchestrator/
tr/
```

Multorum verifies these entries during `multorum init` and warns if they are missing.

The runtime directory names are intentionally short. `tr/` keeps managed worktree paths compact, while `group/` and `worker/` keep the orchestrator control plane shallow without forcing unrelated state updates into one monolithic file.
