---
name: Instruction Reference
desc: The CLI instruction surface mirrored by MCP tools.
category:
  - concept
belongs:
  - architecture-reference
refines:
  - mcp-surface
---

The instruction surface lists the commands the orchestrator and workers may
issue.
MCP tools mirror the same runtime operations with typed arguments.

Initialization:

- `multorum init` initializes `.multorum/`, writes default committed artifacts if absent, prepares `.multorum/.gitignore`, creates orchestrator runtime directories, and installs the shared pre-commit hook when the repository backend is already available.

Perspective:

- `multorum perspective list` lists perspectives from the current rulebook.
- `multorum perspective validate <perspectives>...` compiles named perspectives, checks conflict freedom between them, and checks them against active candidate groups.
- `multorum perspective validate <perspectives>... --no-live` checks only the named perspectives against each other.
- `multorum perspective forward <perspective>` moves the whole live candidate group for the perspective to HEAD.
- `perspective forward` recompiles the boundary from the current rulebook.
- `perspective forward` is rejected unless every live worker in the group is non-`ACTIVE` and the recompiled boundary is a superset of the current materialized boundary.
- `perspective forward` preserves progress only from durable checkpoints already recorded for each worker: latest blocking `report` for `BLOCKED` workers, or submitted head commit for `COMMITTED` workers.
- `perspective forward` is not a lifecycle transition.

Orchestrator worker commands:

- Every bundle-publishing instruction requires exactly one body source: `--body-text` or `--body-path`.
- Artifacts remain optional.
- `multorum worker create <perspective> [--worker <worker>] [--overwriting-worktree] [--no-auto-forward] (--body-text <text> | --body-path <file>) [--artifact <file>]...` compiles the perspective boundary, joins an existing candidate group or forms a new one, creates the worker worktree, and materializes the runtime surface.
- `worker create` always creates the initial `task` inbox bundle.
- `--worker` sets an explicit worker identity.
- When `--worker` is omitted, Multorum derives one from the perspective name.
- Reusing an explicit worker id is allowed only after that worker is finalized.
- If a finalized worktree still exists, pass `--overwriting-worktree` to replace it.
- A new worker enters `ACTIVE`.
- `multorum worker list` lists active workers.
- `multorum worker show <worker>` returns one worker in detail.
- `multorum worker outbox <worker> [--from <sequence>] [--to <sequence>] [--exact <sequence>]` lists messages sent by a worker to the orchestrator.
- `multorum worker inbox <worker> [--from <sequence>] [--to <sequence>] [--exact <sequence>]` lists messages sent by the orchestrator to a worker.
- `--from` and `--to` define an inclusive range.
- `--exact` selects one message by sequence number and is mutually exclusive with a range.
- Listing inbox or outbox messages is not a lifecycle transition.
- `multorum worker ack <worker> <sequence>` records orchestrator receipt for one worker outbox bundle and is not a lifecycle transition.
- `multorum worker hint <worker> [--reply-to <sequence>] (--body-text <text> | --body-path <file>) [--artifact <file>]...` publishes a `hint` bundle to an active worker inbox.
- A hint carries new project information or asks the worker to stop gracefully by issuing `report`.
- A hint is not a lifecycle transition.
- `multorum worker resolve <worker> [--no-auto-forward] [--reply-to <sequence>] (--body-text <text> | --body-path <file>) [--artifact <file>]...` publishes a `resolve` bundle to a blocked worker inbox.
- `worker resolve` may auto-forward the worker's live candidate group when the full forward proof succeeds.
- The worker returns to `ACTIVE` when it acknowledges the `resolve` inbox message.
- `multorum worker revise <worker> [--reply-to <sequence>] (--body-text <text> | --body-path <file>) [--artifact <file>]...` publishes a `revise` bundle to a committed worker inbox.
- The worker returns to `ACTIVE` when it acknowledges the `revise` inbox message.
- `multorum worker merge <worker> [--skip-check <check>]... (--body-text <text> | --body-path <file>) [--artifact <file>]...` verifies the submitted head commit, enforces the write set, runs the merge pipeline, and integrates the worker if checks pass.
- The merge body attaches audit rationale and should contain self-contained findings instead of references to worker outbox paths.
- `worker merge` transitions `COMMITTED` to `MERGED`.
- `multorum worker discard <worker>` finalizes a worker without integration.
- `worker discard` is allowed from `ACTIVE`, `BLOCKED`, or `COMMITTED`.
- `worker discard` transitions the worker to `DISCARDED`.
- The workspace remains until deleted.
- `multorum worker delete <worker>` deletes the worktree and removes `worker/<worker>.toml`.
- If the worker is the last member of its candidate group, `worker delete` also removes `group/<Perspective>.toml`.
- `worker delete` is allowed only from `MERGED` or `DISCARDED`.

Worker-local commands:

- `multorum local contract` loads the worker contract for the current worktree.
- `multorum local status` returns the projected status for the current worktree.
- `multorum local inbox [--from <sequence>] [--to <sequence>] [--exact <sequence>]` lists messages sent by the orchestrator to this worker.
- `multorum local outbox [--from <sequence>] [--to <sequence>] [--exact <sequence>]` lists messages sent by this worker to the orchestrator.
- Local inbox and outbox filters use the same range and exact-selection semantics as orchestrator mailbox commands.
- Local inbox and outbox listing is not a lifecycle transition.
- `multorum local ack <sequence>` acknowledges one inbox message.
- Acknowledging `task`, `resolve`, or `revise` transitions the worker into `ACTIVE`.
- `multorum local report [--head-commit <commit>] [--reply-to <sequence>] (--body-text <text> | --body-path <file>) [--artifact <file>]...` publishes a blocker report from the current worktree.
- `local report` transitions `ACTIVE` to `BLOCKED`.
- `multorum local commit --head-commit <commit> (--body-text <text> | --body-path <file>) [--artifact <file>]...` publishes a completed worker submission.
- The required commit body carries submission evidence or conclusions.
- For analysis-only outcomes with no code diff, submit an intentionally empty commit with `git commit --allow-empty` and publish that `head_commit`.
- `local commit` transitions `ACTIVE` to `COMMITTED`.

Query:

- `multorum status` returns the full orchestrator status snapshot, including active workers and candidate-group membership.

Utility:

- `multorum util methodology orchestrator` prints the high-level orchestrator methodology as Markdown and does not require a managed repository.
- `multorum util methodology worker` prints the high-level worker methodology as Markdown and does not require a managed repository.
- `multorum util completion <shell>` emits shell completions to stdout.
- Supported shells are `bash`, `zsh`, `fish`, `elvish`, and `powershell`.

Completion setup:

```bash
# bash
command -v multorum &>/dev/null && source <(multorum util completion bash)

# zsh
autoload -U compinit
compinit
command -v multorum &>/dev/null && source <(multorum util completion zsh)

# fish
command -v multorum &>/dev/null && multorum util completion fish | source

# elvish
command -v multorum &>/dev/null && source <(multorum util completion elvish)

# powershell
multorum util completion powershell | Out-String | Invoke-Expression
```

MCP server:

- `multorum serve orchestrator` starts the orchestrator MCP server on stdio.
- `multorum serve worker` starts the worker MCP server on stdio.
- Each server defaults to the process working directory.
- The client may call `cwd` without arguments to read the current directory.
- The client may call `cwd` with `path` to rebind.

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [architecture-reference](architecture-reference.md)
- belongs (from): (none)

> **Sirno generated links end.**
