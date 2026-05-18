---
name: Rulebook
desc: The committed ownership and check policy for a Multorum project.
category:
  - concept
belongs:
  - architecture-reference
---

The rulebook lives at `.multorum/rulebook.toml`.
It is committed to version control alongside the codebase it governs.

The rulebook declares perspectives.
It is not pinned to a specific version.
It acts as a convenient shorthand for reasoning about the project's structure,
layout, and how harnessed production can be tested and verified.

The rulebook has three main surfaces:

- file-set algebra
- perspective declarations
- merge-time check pipeline

Multorum compiles the rulebook when operations need concrete boundaries.
Those operations include `perspective list`, `perspective validate`,
`worker create`, and `perspective forward`.

Rulebook edits on disk affect subsequent operations immediately, even before
commit.
For reproducible orchestration decisions, commit rulebook edits before creating
workers.
Active workers still run under their pinned snapshots.
Their materialized boundaries change only when the orchestrator forwards the
candidate group to HEAD.

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [architecture-reference](architecture-reference.md)
- belongs (from):
  - [check-pipeline](check-pipeline.md)
  - [default-rulebook-template](default-rulebook-template.md)
  - [file-set-algebra](file-set-algebra.md)
  - [rulebook-writing-guide](rulebook-writing-guide.md)

> **Sirno generated links end.**
