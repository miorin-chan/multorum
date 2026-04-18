---
updates:
  - worker-runtime-surface
  - mailbox-protocol
  - merge-pipeline
  - candidate-groups-and-conflicts
  - perspective-operations
  - cli-orchestrator-worker-commands
  - cli-worker-local-and-query
---

# Worker Lifecycle

See also: [Docs Index](index.md), [Worker Runtime Surface](worker-runtime-surface.md), [Mailbox Protocol](mailbox-protocol.md).

## State Machine

```
                 BLOCKED ──────►┐
                    ▲ │         │
             report │ │ resolve │
                    │ ▼         │
create ─────────► ACTIVE ──────►┼──────────► DISCARDED
                    │ ▲         │ discard
             commit │ │ revise  │
                    ▼ │         │
                 COMMITTED ────►┘
                     │
               merge │
                     ▼
                  MERGED
```

- `ACTIVE`: the workspace exists and execution may proceed
- `BLOCKED`: the worker has reported a blocker; returns to `ACTIVE` once it acknowledges a `resolve` inbox message, or is discarded
- `COMMITTED`: the worker has submitted a commit; returns to `ACTIVE` once it acknowledges a `revise` inbox message, is merged, or is discarded
- `MERGED`: the commit passed the merge pipeline and was integrated
- `DISCARDED`: the worker was finalized without merge

All non-terminal state transitions belong to the worker: it writes `BLOCKED` when it issues `local report`, `COMMITTED` when it issues `local commit`, and `ACTIVE` when it `local ack` a `task`, `resolve`, or `revise` inbox message. The orchestrator's part in the resolve and revise arcs is to publish the inbox message; the transition fires only when the worker acknowledges it. The orchestrator writes a worker's state only to finalize: `MERGED` via `worker merge` and `DISCARDED` via `worker discard`. A worker must not update its entry once finalized.

The orchestrator may also issue `hint` while a worker is `ACTIVE`. A hint is advisory rather than transitional: it carries new information or asks the worker to take a follow-up action such as reporting a blocker, but publishing or acknowledging the hint does not change lifecycle state on its own.

`worker create` and `worker resolve` may auto-forward the candidate group before their own execution, but only when the full candidate-group proof described above succeeds. Auto-forward leaves worker lifecycle state unchanged. If the proof fails, Multorum leaves the group untouched and directs the user toward manual `perspective forward`.

For analysis-only tasks that intentionally produce no code diff, workers should still submit through the normal commit/merge path: create an empty commit (for example `git commit --allow-empty`), then publish it with `local commit` and attach evidence in `body.md` and optional artifacts. The orchestrator can merge that submission normally, preserving a reviewable audit trail and an explicit lifecycle completion.

Once one worker in a candidate group reaches `MERGED`, every sibling in that group becomes `DISCARDED`.

`delete` is not a lifecycle transition. It removes the worktree and the worker's state file. If that worker was the last member of its perspective, it also removes the group's state file.

`perspective forward` is also not a lifecycle transition. It repins a candidate group whose live workers are all non-`ACTIVE` to HEAD while leaving worker states unchanged.

## Transitions

| From       | To        | Trigger                                     |
| ---------- | --------- | ------------------------------------------- |
| *(create)* | ACTIVE    | worktree and runtime surface materialized   |
| ACTIVE     | BLOCKED   | worker issues `report`                      |
| ACTIVE     | COMMITTED | worker issues `commit`                      |
| ACTIVE     | DISCARDED | orchestrator issues `discard`               |
| ACTIVE     | ACTIVE    | orchestrator publishes `hint`               |
| BLOCKED    | ACTIVE    | worker acknowledges `resolve`               |
| BLOCKED    | DISCARDED | orchestrator issues `discard`               |
| COMMITTED  | ACTIVE    | worker acknowledges `revise`                |
| COMMITTED  | MERGED    | orchestrator issues `merge` and checks pass |
| COMMITTED  | DISCARDED | orchestrator issues `discard`               |
