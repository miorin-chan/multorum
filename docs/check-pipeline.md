---
updates:
  - rulebook-overview
  - rulebook-template
  - rulebook-authoring
  - merge-pipeline
  - cli-orchestrator-worker-commands
---

# Check Pipeline

See also: [Docs Index](index.md), [File-Set Algebra](file-set-algebra.md), [Rulebook Template](rulebook-template.md).

The rulebook declares the project-specific merge pipeline:

```toml
[check]
pipeline = ["fmt", "clippy", "test"]

[check.command]
fmt = "cargo fmt --check"
clippy = "cargo clippy --workspace --all-targets -- -D warnings"
test = "cargo test --workspace"

[check.policy]
test = "skippable"
```

`[check.command]` maps check names to shell commands. `[check.policy]` overrides the default behavior for specific checks. Checks may declare one of two policies:

- `always` (the default): the check runs unconditionally
- `skippable`: the check may be skipped if the orchestrator accepts submitted evidence

The write-set scope check is always mandatory and cannot be configured away.
