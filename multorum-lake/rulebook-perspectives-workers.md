---
name: Rulebook, Perspectives, and Workers
desc: How static ownership policy becomes worker runtime state.
category:
  - concept
belongs:
  - core-model
refines:
  - core-model
---

The rulebook is the project's declaration of ownership boundaries.
It defines named file sets, perspectives, and the merge-time check pipeline.

A perspective is a named role in the rulebook.
It declares a write set and a read set.
The write set is the files a worker from this role may modify.
The read set is the files that must remain stable while this role is active.

Either set may be empty by omission or by `""`.
An empty write set means the perspective cannot modify files.
An empty read set places no stability constraints on the rest of the repository.

The write set is a closed list of existing files.
Workers may not write to or create files outside it.
If a blocked worker discovers that a task needs a new file, the orchestrator must
update the canonical workspace and the rulebook, then forward the blocked
candidate group to HEAD before resolving the blocker.

The read set declares which files must remain untouched by other concurrent work.
It also tells the worker what the orchestrator considers stable context.
Workers may read any file in the repository regardless of the read set.

A worker is a runtime instantiation of a perspective.
Perspectives are static policy.
Workers are ephemeral executions with state.

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [core-model](core-model.md)
- belongs (from): (none)

> **Sirno generated links end.**
