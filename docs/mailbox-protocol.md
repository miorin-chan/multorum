---
updates:
  - bundles
  - worker-runtime-surface
  - worker-lifecycle
  - merge-pipeline
  - mcp-surface
  - cli-orchestrator-worker-commands
  - cli-worker-local-and-query
---

# Mailbox Protocol

See also: [Docs Index](index.md), [Worker Lifecycle](worker-lifecycle.md), [Merge Pipeline](merge-pipeline.md).

All orchestrator-worker communication is file-based. Each worker exposes two mailbox trees in its `.multorum/` directory:

- `inbox/`: messages from the orchestrator to the worker
- `outbox/`: messages from the worker to the orchestrator

## Message Bundles

Every message is a bundle (see [Bundles](bundles.md)) extended with an `envelope.toml` that carries mailbox routing metadata. The envelope is the only file Multorum interprets inside a mailbox bundle.

```
<mailbox>/new/<sequence>-<kind>/
  envelope.toml    # machine-readable routing metadata
  body.md          # primary content (always present, may be empty)
  artifacts/       # optional auxiliary files
```

`envelope.toml` fields:

```toml
protocol    = "multorum/v1"
worker      = "my-worker"        # author runtime identity
perspective = "AuthImplementor"  # author perspective
kind        = "report"           # message classification
sequence    = 7                  # monotonic counter per author
created_at  = "2026-03-24T10:00:00Z"
in_reply_to = 5                  # optional, for correlation
head_commit = "a1b2c3d"          # optional, for submission kinds
```

The `kind` field classifies the message:

- `task` — orchestrator assigns or updates a task for the worker
- `hint` — orchestrator sends advisory follow-up context to an active worker
- `report` — worker reports a blocker, transitions worker to `BLOCKED`
- `commit` — worker submits completed work, transitions worker to `COMMITTED`
- `resolve` — orchestrator resolves a blocker
- `revise` — orchestrator requests revisions to a submission

Mailbox bundles are published atomically: Multorum writes to a temporary name inside `new/` then renames into place. Readers see either the complete bundle or nothing. Sequence numbers are assigned by the author at publication time and never reused.

Published bundles are immutable. Receipt is recorded by writing an acknowledgement file with the same sequence number into the corresponding `ack/` directory. The unique runtime identity in all exchanges is the worker, not the perspective name.

## Ownership and Acknowledgement

Each mailbox subtree has exactly one writer:

- orchestrator writes `inbox/new/`
- worker writes `inbox/ack/`
- worker writes `outbox/new/`
- orchestrator writes `outbox/ack/`
