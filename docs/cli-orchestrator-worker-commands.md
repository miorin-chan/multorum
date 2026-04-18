---
updates:
  - perspective-operations
  - candidate-groups-and-conflicts
  - worker-runtime-surface
  - worker-lifecycle
  - mailbox-protocol
  - merge-pipeline
  - mcp-surface
  - cli-worker-local-and-query
---

# CLI Orchestrator Worker Commands

See also: [Docs Index](index.md), [CLI Initialization and Perspectives](cli-initialization-and-perspectives.md), [CLI Worker-Local and Query](cli-worker-local-and-query.md).

Every bundle-publishing instruction requires exactly one body source: `--body-text` or `--body-path`. Artifacts remain optional.

- `multorum worker create <perspective> [--worker <worker>] [--overwriting-worktree] [--no-auto-forward] (--body-text <text> | --body-path <file>) [--artifact <file>]...` — Compile the perspective boundary from the current rulebook against the working tree. If a candidate group for this perspective already exists, join it. Otherwise, form a new group with base commit set to HEAD and check conflict-freedom against all active candidate groups. Before creating the worker, Multorum may auto-forward the existing live candidate group for the same perspective when the full forward proof succeeds; `--no-auto-forward` disables that convenience and leaves the forward manual. Create the worker worktree and materialize the runtime surface, always creating the initial `task` inbox bundle; the required body populates that bundle's primary content and optional artifacts add supporting files. `--worker` sets an explicit worker identity; when omitted, Multorum derives one from the perspective name. Reusing an explicit worker id is allowed only after that worker is finalized; if its finalized worktree still exists, pass `--overwriting-worktree` to replace it. Transition: new worker enters `ACTIVE`.
- `multorum worker list` — List active workers.
- `multorum worker show <worker>` — Return one worker in detail.
- `multorum worker outbox <worker> [--from <sequence>] [--to <sequence>] [--exact <sequence>]` — List messages sent by a worker to the orchestrator. `--from`/`--to` define an inclusive range; `--exact` selects one message by sequence number (mutually exclusive with range). No lifecycle transition.
- `multorum worker inbox <worker> [--from <sequence>] [--to <sequence>] [--exact <sequence>]` — List messages sent by the orchestrator to a worker. Same filtering semantics as `outbox`. No lifecycle transition.
- `multorum worker ack <worker> <sequence>` — Record orchestrator receipt for one worker outbox bundle. No lifecycle transition.
- `multorum worker hint <worker> [--reply-to <sequence>] (--body-text <text> | --body-path <file>) [--artifact <file>]...` — Publish a `hint` bundle to an active worker inbox. `--reply-to` correlates the hint with an earlier outbox sequence number. The required body carries new project information or asks the worker to stop gracefully by issuing `report`. No lifecycle transition.
- `multorum worker resolve <worker> [--no-auto-forward] [--reply-to <sequence>] (--body-text <text> | --body-path <file>) [--artifact <file>]...` — Publish a `resolve` bundle to a blocked worker inbox. `--reply-to` correlates the resolve with an earlier outbox sequence number. Before publishing the bundle, Multorum may auto-forward the worker's live candidate group when the full forward proof succeeds; `--no-auto-forward` disables that convenience and leaves the forward manual. The required body carries resolution context for the worker. The worker returns to `ACTIVE` when it acknowledges that inbox message.
- `multorum worker revise <worker> [--reply-to <sequence>] (--body-text <text> | --body-path <file>) [--artifact <file>]...` — Publish a `revise` bundle to a committed worker inbox. `--reply-to` correlates the revision with an earlier outbox sequence number. The required body carries revision context for the worker. The worker returns to `ACTIVE` when it acknowledges that inbox message.
- `multorum worker merge <worker> [--skip-check <check>]... (--body-text <text> | --body-path <file>) [--artifact <file>]...` — Verify the submitted head commit, enforce the write set, run the merge pipeline, and integrate the worker if checks pass. The required body attaches an audit rationale; this rationale should contain self-contained findings instead of references to worker outbox paths. Transition: `COMMITTED` to `MERGED`.
- `multorum worker discard <worker>` — Finalize a worker without integration. Allowed from `ACTIVE`, `BLOCKED`, or `COMMITTED`. Transition: worker enters `DISCARDED`. The workspace remains until deleted.
- `multorum worker delete <worker>` — Delete the worktree and remove `worker/<worker>.toml`. If the worker is the last member of its candidate group, also remove `group/<Perspective>.toml`. Allowed only from `MERGED` or `DISCARDED`.
