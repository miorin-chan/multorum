---
updates:
  - rulebook-overview
  - file-set-algebra
  - check-pipeline
  - rulebook-authoring
  - workspace-layout
  - orchestrator-runtime-surface
  - cli-initialization-and-perspectives
---

# Rulebook Template

See also: [Docs Index](index.md), [Check Pipeline](check-pipeline.md), [Rulebook Authoring](rulebook-authoring.md).

`multorum init` creates the sparse committed rulebook template shown below and prepares the empty orchestrator runtime scaffold under `.multorum/orchestrator/` (`group/`, `worker/`, and `exclusion-set.txt`):

```toml
# Define shared file ownership vocabulary first.
# `Name.path` binds a glob; `Name = "Expr"` combines names with |, &, and -.
[fileset]

# Add one table per perspective under `[perspective.<Name>]`.
# `write` names the files that perspective may modify (optional, default empty).
# `read` names stable context files that concurrent work must not write (optional, default empty).
[perspective]

# Add pre-merge gates in execution order.
# Add commands under `[check.command]` and optional skip policies under `[check.policy]`.
[check]
pipeline = []
```
