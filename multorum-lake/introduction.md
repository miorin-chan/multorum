---
name: Introduction
desc: Why Multorum exists and what it manages.
category:
  - narrative
belongs:
  - architecture-reference
---

Multorum manages multiple simultaneous perspectives on one codebase.
It is designed for orchestrated development workflows where a coordinating
agent decomposes a goal into tasks and assigns them to isolated workers.
Each worker runs in its own workspace and sees the whole repository for
execution and analysis, but may modify only files declared by policy.

The system resolves one tension in parallel development:

- workers need isolation so they do not interfere with each other
- workers need full repository context so code, tests, and tooling still make sense

Multorum separates authoring scope from execution scope.
A worker may only write within its declared write set, but it compiles,
tests, and navigates against the full codebase.

Multorum is infrastructure, not an agent.
It enforces invariants, materializes worker environments, and records state
transitions.
Coordination intelligence stays in the orchestrator.
Every state transition happens only because the orchestrator or a worker issues
an explicit instruction.

There is one canonical codebase under version control.
Workers never modify it directly.
All changes flow through Multorum's merge pipeline before the orchestrator
integrates them.

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [architecture-reference](architecture-reference.md)
- belongs (from): (none)

> **Sirno generated links end.**
