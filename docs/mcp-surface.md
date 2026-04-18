---
updates:
  - orchestrator-model
  - worker-lifecycle
  - mailbox-protocol
  - cli-initialization-and-perspectives
  - cli-orchestrator-worker-commands
  - cli-worker-local-and-query
  - cli-utility-and-server
---

# MCP Surface

See also: [Docs Index](index.md), [Merge Pipeline](merge-pipeline.md), [CLI Initialization and Perspectives](cli-initialization-and-perspectives.md).

Multorum exposes the runtime model over the Model Context Protocol as a transport projection, not as a separate source of truth. The filesystem-backed runtime remains canonical.

High-level role guidance is shipped with the binary itself. The CLI prints that guidance through `multorum util methodology <role>`, and each MCP server exposes the same Markdown through a role-specific `methodology` resource. Repository-local skill files may exist as thin wrappers, but they are not a second documentation source.

## Server Modes

The MCP surface is split into two stdio servers:

- orchestrator mode
- worker mode

Each mode exposes only the tools and resources that make sense for that runtime role.

Both servers default to the process working directory at startup. If `cwd` is a valid workspace or worktree, the runtime is immediately available. Otherwise, the startup failure is deferred until the first tool or resource call. The `set_working_directory` tool allows the client to rebind the runtime to a different directory at any time.

## Tools

MCP tools mirror the explicit runtime instructions. Their arguments are typed in the protocol schema so hosts can validate and render them correctly:

- strings for identifiers, paths, and commit references
- integers for mailbox sequence numbers
- booleans for explicit flags
- arrays of strings for repeated path or check arguments

Tool results are JSON payloads. Runtime failures remain tool-level failures rather than protocol transport failures.

## Resources

MCP resources expose read-only projections of runtime state.

Most resources return JSON snapshots. The role methodology resources return Markdown because they are advisory operating guides meant for direct agent or human consumption.

### Orchestrator-mode resources

Concrete:

| URI                                    | Description                                                          |
| -------------------------------------- | -------------------------------------------------------------------- |
| `multorum://orchestrator/methodology`  | High-level orchestrator operating methodology shipped with Multorum. |
| `multorum://orchestrator/status`       | Full orchestrator snapshot: active perspectives and workers.         |
| `multorum://orchestrator/perspectives` | Compiled perspective summaries from the current rulebook.            |
| `multorum://orchestrator/workers`      | Worker summary listing for the current runtime.                      |

Templates:

| URI template                                      | Description                                    |
| ------------------------------------------------- | ---------------------------------------------- |
| `multorum://orchestrator/workers/{worker}`        | Detailed orchestrator-side view of one worker. |
| `multorum://orchestrator/workers/{worker}/outbox` | Outbox mailbox listing for one worker.         |

### Worker-mode resources

Concrete:

| URI                             | Description                                                    |
| ------------------------------- | -------------------------------------------------------------- |
| `multorum://worker/methodology` | High-level worker operating methodology shipped with Multorum. |
| `multorum://worker/contract`    | Immutable worker contract for the active perspective.          |
| `multorum://worker/inbox`       | Inbox mailbox listing for the active worker.                   |
| `multorum://worker/status`      | Projected worker lifecycle status.                             |

Worker-mode resources carry no worker identity parameter because the server is bound to a single worker worktree via `set_working_directory` — the identity is implicit.

## Error Contract

MCP-visible error codes are stable protocol values, independent of Rust enum variant names. Tool-level failures and resource-read failures should preserve the underlying domain category where possible, for example distinguishing invalid parameters from missing runtime objects.
