---
name: Check Pipeline
desc: The project-defined checks that run after mandatory scope enforcement.
category:
  - concept
belongs:
  - rulebook
refines:
  - rulebook
---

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

`[check.command]` maps check names to shell commands.
`[check.policy]` overrides the default behavior for specific checks.

Checks may declare one of two policies:

- `always`, the default, runs unconditionally
- `skippable` may be skipped if the orchestrator accepts submitted evidence

The write-set scope check is mandatory.
It always runs first and cannot be configured away.
The pipeline contains only project-defined checks that follow it.

Every declared check must appear exactly once in the pipeline.
Every pipeline entry must have a corresponding command.
No command may be empty.
These constraints are enforced at compilation time.

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [rulebook](rulebook.md)
- belongs (from): (none)

> **Sirno generated links end.**
