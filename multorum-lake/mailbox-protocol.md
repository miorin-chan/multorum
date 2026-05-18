---
name: Mailbox Protocol
desc: The file-based protocol for orchestrator-worker communication.
category:
  - concept
belongs:
  - architecture-reference
refines:
  - worker-runtime-surface
---

All orchestrator-worker communication is file-based.
Each worker exposes two mailbox trees in its `.multorum/` directory:

- `inbox/`: messages from the orchestrator to the worker
- `outbox/`: messages from the worker to the orchestrator

Every message is a bundle extended with an `envelope.toml`.
The envelope carries mailbox routing metadata.
It is the only file Multorum interprets inside a mailbox bundle.

Message layout:

```text
<mailbox>/new/<sequence>-<kind>/
  envelope.toml    # machine-readable routing metadata
  body.md          # primary content, always present and may be empty
  artifacts/       # optional auxiliary files
```

Envelope fields:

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

Message kinds:

- `task`: orchestrator assigns or updates a task for the worker
- `hint`: orchestrator sends advisory follow-up context to an active worker
- `report`: worker reports a blocker and transitions to `BLOCKED`
- `commit`: worker submits completed work and transitions to `COMMITTED`
- `resolve`: orchestrator resolves a blocker
- `revise`: orchestrator requests revisions to a submission

Mailbox bundles are published atomically.
Multorum writes to a temporary name inside `new/`, then renames into place.
Readers see either the complete bundle or nothing.

Sequence numbers are assigned by the author at publication time and never reused.
Published bundles are immutable.

Receipt is recorded by writing an acknowledgement file with the same sequence
number into the corresponding `ack/` directory.
The unique runtime identity in all exchanges is the worker, not the perspective
name.

Each mailbox subtree has exactly one writer:

- orchestrator writes `inbox/new/`
- worker writes `inbox/ack/`
- worker writes `outbox/new/`
- orchestrator writes `outbox/ack/`

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [architecture-reference](architecture-reference.md)
- belongs (from): (none)

> **Sirno generated links end.**
