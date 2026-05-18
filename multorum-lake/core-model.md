---
name: Core Model
desc: The runtime objects that make orchestrated parallel work explicit.
category:
  - concept
belongs:
  - architecture-reference
---

The core model has five main objects:

- the orchestrator
- the rulebook
- perspectives
- workers
- candidate groups

The orchestrator is the sole coordination authority.
The rulebook declares ownership boundaries and merge checks.
A perspective is a named role from the rulebook.
A worker is a runtime instantiation of one perspective.
A candidate group is the runtime unit that shares one perspective boundary and
one base commit.

Multorum uses a strict star topology.
Workers report to the orchestrator and never communicate directly with each
other.

Conflict detection belongs to candidate groups rather than perspective names.
Perspectives are static policy.
Candidate groups are concurrent runtime entities that must not interfere.

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [architecture-reference](architecture-reference.md)
- belongs (from):
  - [candidate-groups](candidate-groups.md)
  - [conflict-free-invariant](conflict-free-invariant.md)
  - [orchestrator](orchestrator.md)
  - [perspective-forward](perspective-forward.md)
  - [perspective-validation](perspective-validation.md)
  - [rulebook-perspectives-workers](rulebook-perspectives-workers.md)

> **Sirno generated links end.**
