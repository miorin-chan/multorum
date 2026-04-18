---
updates:
  - candidate-groups-and-conflicts
  - rulebook-overview
  - rulebook-authoring
  - worker-lifecycle
  - orchestrator-runtime-surface
  - cli-initialization-and-perspectives
  - cli-orchestrator-worker-commands
---

# Perspective Operations

See also: [Docs Index](index.md), [Candidate Groups and Conflicts](candidate-groups-and-conflicts.md), [Rulebook Overview](rulebook-overview.md).

## Perspective Validation

The orchestrator can check whether a set of perspectives satisfies the conflict-free invariant before creating workers. `perspective validate` compiles the named perspectives from the current rulebook, checks them against each other, and checks them against active candidate groups. With `--no-live`, the check covers only the named perspectives and ignores active groups.

## Perspective Forward

`perspective forward` moves a live candidate group from its current base commit to HEAD, recompiling the perspective boundary from the current rulebook.

The recompiled boundary must be a superset of the group's current materialized boundary, both read and write sets independently. Boundary expansion is permitted. Boundary reduction is rejected, because it would break the contract that live workers were created under.

Before moving any worktree, Multorum validates the whole live candidate group: every live worker must be non-`ACTIVE`, must have a durable replay checkpoint, and must still be clean at that checkpoint. Worktrees are then forwarded one by one. If a later worker fails to forward, Multorum rolls back every worker it already moved and does not persist the new group base or boundary. The atomicity boundary is therefore the persisted runtime state, not each individual Git operation.

Auto-forward applies this same operation from orchestrator actions that already mean "continue this perspective under current HEAD". Multorum may auto-forward only after proving that the whole live candidate group can be forwarded successfully by the normal `perspective forward` rules.

Auto-forward is valid only when it is observationally equivalent to the orchestrator running `perspective forward <perspective>` first and then retrying the original command. When that proof is unavailable, Multorum leaves the group unchanged and tells the user to run `multorum perspective forward <perspective>` explicitly if they still want to move the group.

The rules are:

- it addresses the whole live candidate group for one perspective, never one worker in isolation
- it is rejected unless every live worker in that candidate group is non-`ACTIVE`
- it preserves progress only from a durable checkpoint already recorded for each worker: the latest blocking `report` for `BLOCKED` workers, or the submitted head commit for `COMMITTED` workers
- it rejects dirty or drifted worktrees rather than trying to invent recovery
- it leaves every forwarded worker in its current non-`ACTIVE` state; blocked workers still need `resolve`, and committed workers still need `revise`, `merge`, or `discard`
- every successful auto-forward is announced to the caller
