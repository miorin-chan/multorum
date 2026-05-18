---
name: Audit Trail
desc: The append-only committed record written after successful merges.
category:
  - concept
belongs:
  - workspace-model
refines:
  - merge-pipeline
  - workspace-model
---

The merge audit trail lives under `.multorum/audit/`.
It is a sibling of `orchestrator/` and `tr/`.

```text
.multorum/audit/
  <audit-entry-id>/
    entry.toml
    body.md
    artifacts/
```

Audit entries are committed project history.
They travel with the repository.

Each entry is written atomically when `merge` succeeds.
It records:

- worker
- perspective
- base commit
- integrated head commit
- changed files
- checks that ran
- checks that were skipped
- orchestrator-supplied rationale

The audit entry id format is `<worker>-<head-prefix6>`.
`<head-prefix6>` is the first six characters of the integrated worker head
commit.

The rationale is a bundle.
It is attached by the orchestrator at merge time with exactly one of
`--body-text` or `--body-path`, plus optional `--artifact` flags.
Multorum writes `entry.toml` and rationale files under the same audit-entry-id
directory.

Audit entries are append-only.
Multorum never modifies or deletes them.

Audit rationale should be self-contained.
Record actual findings in the audit bundle body and artifacts rather than
references to worker outbox paths.
Worker worktrees and outboxes are runtime state and may be deleted after merge
confirmation.

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [workspace-model](workspace-model.md)
- belongs (from): (none)

> **Sirno generated links end.**
