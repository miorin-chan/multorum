---
name: MCP Surface
desc: The Model Context Protocol projection of Multorum runtime state.
category:
  - concept
belongs:
  - architecture-reference
---

Multorum exposes the runtime model over the Model Context Protocol as a
transport projection.
It is not a separate source of truth.
The filesystem-backed runtime remains canonical.

High-level role guidance ships with the binary.
The CLI prints it with `multorum util methodology <role>`.
Each MCP server exposes the same Markdown through a role-specific `methodology`
resource.
Repository-local skill files may exist as thin wrappers around methodology
loading and MCP directory verification, but they are not a second documentation
source.

The MCP surface is split into two stdio servers:

- orchestrator mode
- worker mode

Each mode exposes only the tools and resources that make sense for that runtime
role.

Both servers default to the process working directory at startup.
If that directory is a valid workspace or worktree, the runtime is immediately
available.
Otherwise, startup failure is deferred until the first tool or resource call.
The `cwd` tool returns the current runtime directory when called without
arguments.
When called with `path`, it rebinds the runtime to that directory.

MCP tools mirror explicit runtime instructions.
Their arguments are typed in the protocol schema so hosts can validate and render
them correctly:

- strings for identifiers, paths, and commit references
- integers for mailbox sequence numbers
- booleans for explicit flags
- arrays of strings for repeated path or check arguments

Tool results are JSON payloads.
Runtime failures remain tool-level failures rather than protocol transport
failures.

MCP resources expose read-only projections of runtime state.
Most resources return JSON snapshots.
Role methodology resources return Markdown because they are advisory operating
guides meant for direct agent or human consumption.

Orchestrator-mode concrete resources:

| URI                                    | Description                                                          |
| -------------------------------------- | -------------------------------------------------------------------- |
| `multorum://orchestrator/methodology`  | High-level orchestrator operating methodology shipped with Multorum. |
| `multorum://orchestrator/status`       | Full orchestrator snapshot: active perspectives and workers.         |
| `multorum://orchestrator/perspectives` | Compiled perspective summaries from the current rulebook.            |
| `multorum://orchestrator/workers`      | Worker summary listing for the current runtime.                      |

Orchestrator-mode resource templates:

| URI template                                      | Description                                    |
| ------------------------------------------------- | ---------------------------------------------- |
| `multorum://orchestrator/workers/{worker}`        | Detailed orchestrator-side view of one worker. |
| `multorum://orchestrator/workers/{worker}/outbox` | Outbox mailbox listing for one worker.         |

Worker-mode concrete resources:

| URI                             | Description                                                    |
| ------------------------------- | -------------------------------------------------------------- |
| `multorum://worker/methodology` | High-level worker operating methodology shipped with Multorum. |
| `multorum://worker/contract`    | Immutable worker contract for the active perspective.          |
| `multorum://worker/inbox`       | Inbox mailbox listing for the active worker.                   |
| `multorum://worker/status`      | Projected worker lifecycle status.                             |

Worker-mode resources carry no worker identity parameter.
The server is bound to a single worker worktree with `cwd`.
The identity is implicit.

MCP-visible error codes are stable protocol values independent of Rust enum
variant names.
Tool-level failures and resource-read failures should preserve the underlying
domain category where possible, such as distinguishing invalid parameters from
missing runtime objects.

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [architecture-reference](architecture-reference.md)
- belongs (from): (none)

> **Sirno generated links end.**
