---
updates:
  - perspective-operations
  - candidate-groups-and-conflicts
  - rulebook-overview
  - rulebook-template
  - mcp-surface
  - cli-orchestrator-worker-commands
---

# CLI Initialization and Perspectives

See also: [Docs Index](index.md), [MCP Surface](mcp-surface.md), [CLI Orchestrator Worker Commands](cli-orchestrator-worker-commands.md).

This section lists the instructions that the orchestrator and workers may issue, in the form of CLI commands. MCP tools mirror the same runtime operations with typed arguments.

## Initialization

- `multorum init` — Initialize `.multorum/`, write the default committed artifacts if absent, prepare `.multorum/.gitignore`, create orchestrator runtime directories, and install the shared pre-commit hook when the repository backend is already available.

## Perspective

- `multorum perspective list` — List perspectives from the current rulebook.
- `multorum perspective validate <perspectives>...` — Compile the named perspectives from the current rulebook, check conflict-freedom between them, and check them against active candidate groups. With `--no-live`, check only the named perspectives against each other.
- `multorum perspective forward <perspective>` — Move the whole live candidate group for `perspective` to HEAD. Recompile the perspective boundary from the current rulebook. Rejected unless every live worker in that candidate group is non-`ACTIVE` and the recompiled boundary is a superset of the current materialized boundary. Progress is preserved only from durable checkpoints already recorded for each worker: the latest blocking `report` for `BLOCKED` workers, or the submitted head commit for `COMMITTED` workers. No lifecycle transition.
