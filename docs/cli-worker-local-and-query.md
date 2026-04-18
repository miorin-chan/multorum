---
updates:
  - worker-runtime-surface
  - worker-lifecycle
  - mailbox-protocol
  - merge-pipeline
  - cli-orchestrator-worker-commands
  - mcp-surface
  - cli-utility-and-server
---

# CLI Worker-Local and Query

See also: [Docs Index](index.md), [CLI Orchestrator Worker Commands](cli-orchestrator-worker-commands.md), [CLI Utility and Server](cli-utility-and-server.md).

## Worker-Local Commands

- `multorum local contract` — Load the worker contract for the current worktree.
- `multorum local status` — Return the projected status for the current worktree.
- `multorum local inbox [--from <sequence>] [--to <sequence>] [--exact <sequence>]` — List messages sent by the orchestrator to this worker. `--from`/`--to` define an inclusive range; `--exact` selects one message (mutually exclusive with range). No lifecycle transition.
- `multorum local outbox [--from <sequence>] [--to <sequence>] [--exact <sequence>]` — List messages sent by this worker to the orchestrator. Same filtering semantics as `inbox`. No lifecycle transition.
- `multorum local ack <sequence>` — Acknowledge one inbox message. Acknowledging `task`, `resolve`, or `revise` transitions the worker into `ACTIVE`.
- `multorum local report [--head-commit <commit>] [--reply-to <sequence>] (--body-text <text> | --body-path <file>) [--artifact <file>]...` — Publish a blocker report from the current worktree. `--reply-to` correlates the report with an earlier inbox sequence number. The required body carries blocker details and optional artifacts carry evidence. Transition: `ACTIVE` to `BLOCKED`.
- `multorum local commit --head-commit <commit> (--body-text <text> | --body-path <file>) [--artifact <file>]...` — Publish a completed worker submission from the current worktree. The required body carries submission evidence or conclusions. For analysis-only outcomes with no code diff, submit an intentionally empty commit (`git commit --allow-empty`) and publish that `head_commit`. Transition: `ACTIVE` to `COMMITTED`.

## Query

- `multorum status` — Return the full orchestrator status snapshot, including active workers and candidate-group membership.
