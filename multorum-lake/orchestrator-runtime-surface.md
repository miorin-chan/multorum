---
name: Orchestrator Runtime Surface
desc: The local control plane maintained by the orchestrator.
category:
  - concept
belongs:
  - workspace-model
refines:
  - workspace-model
---

The orchestrator control plane lives under `.multorum/orchestrator/`.
It is created during `multorum init`.

```text
.multorum/orchestrator/
  group/
    <Perspective>.toml   # one candidate-group record per perspective
  worker/
    <worker>.toml        # one worker record per worker id
  exclusion-set.txt      # materialized orchestrator exclusion set
```

`group/<Perspective>.toml` stores group-scoped runtime state for one
perspective:

- perspective name
- pinned base commit
- compiled boundary as concrete read and write file lists

`worker/<worker>.toml` stores worker-scoped runtime state:

- worker id
- owning perspective
- lifecycle state
- managed worktree path
- submitted head commit, when applicable

`multorum init` creates empty `group/` and `worker/` directories.

Subsequent operations update them as follows:

- `worker create` forming a new group writes the group record and the first worker record
- `worker create` joining an existing group writes only the new worker record
- `worker merge` marks the chosen worker `MERGED`, marks siblings `DISCARDED`, and clears the group boundary
- `worker discard` marks the worker `DISCARDED`
- `worker discard` also clears the group boundary when no non-finalized members remain
- `worker delete` removes the worker record and removes the group record if it was the last worker
- `perspective forward` rewrites the group record and each forwarded worker's `read-set.txt` and `write-set.txt`

Workers update their own entries directly:

- acknowledging a `task`, `resolve`, or `revise` message updates the worker to `ACTIVE`
- `local report` updates the worker to `BLOCKED`
- `local commit` updates the worker to `COMMITTED` and records the submitted head commit

The orchestrator writes only terminal states: `MERGED` and `DISCARDED`.
Once a worker reaches either terminal state, the worker must treat its entry as
read-only.

`exclusion-set.txt` is a flat projection of persisted group and worker state.
It is the union of all read and write sets from groups that still have live
workers.
A pre-commit hook in the canonical workspace reads it and rejects commits that
touch any listed file.
Multorum regenerates it whenever group or worker state changes.
When no groups carry a boundary, the file is empty.

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [workspace-model](workspace-model.md)
- belongs (from): (none)

> **Sirno generated links end.**
