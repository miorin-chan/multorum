---
name: Worker Lifecycle
desc: Worker states, transitions, and ownership of state changes.
category:
  - concept
belongs:
  - architecture-reference
refines:
  - core-model
---

Worker lifecycle states:

```text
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

States:

- `ACTIVE`: the workspace exists and execution may proceed
- `BLOCKED`: the worker has reported a blocker
- `COMMITTED`: the worker has submitted a commit
- `MERGED`: the commit passed the merge pipeline and was integrated
- `DISCARDED`: the worker was finalized without merge

`BLOCKED` returns to `ACTIVE` once the worker acknowledges a `resolve` inbox
message, or is discarded.
`COMMITTED` returns to `ACTIVE` once the worker acknowledges a `revise` inbox
message, is merged, or is discarded.

All non-terminal transitions belong to the worker.
The worker writes `BLOCKED` when it issues `local report`.
The worker writes `COMMITTED` when it issues `local commit`.
The worker writes `ACTIVE` when it acknowledges a `task`, `resolve`, or `revise`
inbox message.

The orchestrator publishes the `resolve` and `revise` messages.
The transition fires only when the worker acknowledges the inbox message.

The orchestrator writes a worker's state only to finalize:

- `MERGED` through `worker merge`
- `DISCARDED` through `worker discard`

A worker must not update its entry once finalized.

The orchestrator may issue `hint` while a worker is `ACTIVE`.
A hint is advisory rather than transitional.
It carries new information or asks the worker to take a follow-up action, such
as reporting a blocker.
Publishing or acknowledging a hint does not change lifecycle state.

`worker create` and `worker resolve` may auto-forward the candidate group before
their own execution, but only when the full candidate-group proof succeeds.
Auto-forward leaves worker lifecycle state unchanged.
If the proof fails, Multorum leaves the group untouched and directs the user
toward manual `perspective forward`.

Analysis-only tasks that intentionally produce no code diff should still submit
through the normal commit and merge path.
The worker creates an empty commit, for example with `git commit --allow-empty`,
publishes it with `local commit`, and attaches evidence in `body.md` and optional
artifacts.
The orchestrator can merge the submission normally, preserving a reviewable audit
trail and explicit lifecycle completion.

Once one worker in a candidate group reaches `MERGED`, every sibling in that
group becomes `DISCARDED`.

`delete` is not a lifecycle transition.
It removes the worktree and worker state file.
If the worker was the last member of its perspective, it also removes the group
state file.

`perspective forward` is not a lifecycle transition.
It repins a candidate group whose live workers are all non-`ACTIVE` to HEAD
while leaving worker states unchanged.

Transition table:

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

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [architecture-reference](architecture-reference.md)
- belongs (from): (none)

> **Sirno generated links end.**
