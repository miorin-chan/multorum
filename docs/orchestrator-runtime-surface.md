---
updates:
  - workspace-layout
  - worker-runtime-surface
  - candidate-groups-and-conflicts
  - perspective-operations
  - worker-lifecycle
  - merge-pipeline
  - cli-orchestrator-worker-commands
---

# Orchestrator Runtime Surface

See also: [Docs Index](index.md), [Workspace Layout](workspace-layout.md), [Worker Runtime Surface](worker-runtime-surface.md).

The orchestrator's control plane lives under `.multorum/orchestrator/`, created during `multorum init`:

```text
.multorum/orchestrator/
  group/
    <Perspective>.toml   # one candidate-group record per perspective
  worker/
    <worker>.toml        # one worker record per worker id
  exclusion-set.txt      # materialized orchestrator exclusion set
```

`group/<Perspective>.toml` stores the group-scoped runtime state for one perspective: the perspective name, the pinned base commit, and the compiled boundary (read and write sets as concrete file lists).

`worker/<worker>.toml` stores the worker-scoped runtime state for one worker: the worker id, owning perspective, lifecycle state, managed worktree path, and submitted head commit where applicable.

`multorum init` creates empty `group/` and `worker/` directories. Subsequent operations update them as follows:

- `worker create` forming a new group writes `group/<Perspective>.toml` with perspective, base commit (HEAD), and compiled boundary, then writes the first `worker/<worker>.toml`.
- `worker create` joining an existing group writes only the new `worker/<worker>.toml`.
- `worker merge` marks the chosen worker `MERGED`, marks siblings `DISCARDED`, and clears the boundary in `group/<Perspective>.toml` so the group no longer contributes to the exclusion set.
- `worker discard` marks `worker/<worker>.toml` as `DISCARDED`. If the group has no remaining non-finalized members, the boundary in `group/<Perspective>.toml` is cleared.
- `worker delete` removes `worker/<worker>.toml`. If that was the last worker for the perspective, it also removes `group/<Perspective>.toml`.
- `perspective forward` rewrites `group/<Perspective>.toml` with the new base commit and recompiled boundary, then rewrites each forwarded worker's `read-set.txt` and `write-set.txt` to match.

Workers also update their own entries directly:

- Acknowledging a `task`, `resolve`, or `revise` inbox message updates `worker/<worker>.toml` to `ACTIVE`.
- `local report` updates `worker/<worker>.toml` to `BLOCKED`.
- `local commit` updates `worker/<worker>.toml` to `COMMITTED` and records the submitted head commit.

The orchestrator writes only the terminal states `MERGED` and `DISCARDED`. Once an entry reaches either terminal state, the worker must treat it as read-only.

`exclusion-set.txt` is a flat projection of the persisted group and worker state: the union of all read and write sets from groups that still have live workers. A pre-commit hook in the canonical workspace reads it and rejects commits that touch any listed file. Multorum regenerates it whenever group or worker state changes. When no groups carry a boundary the file is empty.

## Audit Trail

The merge audit trail lives under `.multorum/audit/`, a sibling of `orchestrator/` and `tr/`:

```text
.multorum/audit/
  <audit-entry-id>/
    entry.toml
    body.md
    artifacts/
```

Audit entries are committed project history. They sit outside the `orchestrator/` subtree and travel with the repository.

Each entry is written atomically when `merge` succeeds and contains the worker, perspective, base commit, integrated head commit, the list of changed files, which checks ran or were skipped, and the orchestrator-supplied rationale. The audit entry id format is `<worker>-<head-prefix6>`, where `<head-prefix6>` is the first six characters of the integrated worker head commit. The rationale is a bundle — a `body.md` and optional `artifacts/` — attached by the orchestrator at merge time to explain what the worker accomplished and why the merge was accepted. Multorum writes `entry.toml` and rationale files under the same audit-entry-id directory. Audit entries are append-only; Multorum never modifies or deletes them.
