---
name: Merge Pipeline
desc: The gates a worker commit must pass before integration.
category:
  - concept
belongs:
  - architecture-reference
refines:
  - worker-lifecycle
---

Before a worker commit reaches the canonical codebase, it must pass two gates:

1. scope enforcement
2. project checks

Scope enforcement verifies that every touched file is inside the worker's
compiled write set.
This check cannot be skipped, waived, or overridden.
It is the authoritative enforcement point for write ownership.

An intentionally empty worker commit is valid.
It touches no files, so scope enforcement passes with an empty changed-file set.
This supports analysis-only merges that carry evidence in bundle content rather
than code diffs.

Client-side hooks in worker worktrees are early warnings only.
Merge-time scope enforcement is authoritative.

After scope enforcement passes, Multorum runs the checks declared in
`[check.pipeline]` in order.
The checks may be builds, tests, linters, format checks, or any other command.

Workers may submit evidence with reports or commits.
Evidence supports the case for merging or asks the orchestrator to skip
`skippable` checks.
Evidence should include actual output or analysis, not just a claim.
Failed evidence is still valid when the worker wants the orchestrator to make a
judgment call.
Multorum carries evidence but does not judge it.
The orchestrator decides whether to trust it.

After a successful merge, Multorum writes an audit entry to
`.multorum/audit/<worker>-<head-prefix6>/entry.toml`.
The entry records:

- worker
- perspective
- base commit
- integrated head commit
- changed files
- checks that ran
- checks that were skipped
- orchestrator rationale

The rationale is a bundle attached to the `merge` command with exactly one of
`--body-text` or `--body-path`, plus optional `--artifact` flags.
Multorum writes rationale files under the same audit entry directory.

Audit rationale should be self-contained.
It should record findings in the audit bundle body and artifacts rather than
references to worker outbox paths.
Worker worktrees and outboxes are runtime state and may be deleted after merge
confirmation.

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [architecture-reference](architecture-reference.md)
- belongs (from): (none)

> **Sirno generated links end.**
