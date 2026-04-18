---
updates:
  - introduction
  - candidate-groups-and-conflicts
  - perspective-operations
  - rulebook-overview
  - worker-lifecycle
  - cli-initialization-and-perspectives
  - cli-orchestrator-worker-commands
---

# Orchestrator Model

See also: [Docs Index](index.md), [Introduction](introduction.md), [Candidate Groups and Conflicts](candidate-groups-and-conflicts.md).

## The Orchestrator

The orchestrator is the sole coordination authority. It may be a human, an LLM, or a hybrid. Its responsibilities are:

- decomposing development goals into tasks
- declaring the rulebook that defines ownership boundaries
- creating, revising, merging, discarding, and deleting workers
- receiving worker reports and resolving blockers
- evolving the rulebook over time

The communication topology is a strict star:

```
       Orchestrator
      /      |      \
     /       |       \
Worker A  Worker B  Worker C
```

Workers never communicate directly with each other.

## Rulebook, Perspectives, and Workers

The rulebook is the project's declaration of ownership boundaries. It defines named file sets, perspectives, and the merge-time check pipeline.

A perspective is a named role in the rulebook. It declares:

- a write set: the files a worker from this role may modify
- a read set: the files that must remain stable while this role is active

Either set may be empty (omitted or set to `""`), meaning the perspective claims no files for that role. A perspective with an empty write set cannot modify any files. A perspective with an empty read set places no stability constraints on the rest of the repository.

The write set is a closed list of existing files. Workers may not write to or create files outside it. When a blocked worker discovers that the task really needs a new file, the orchestrator must update the canonical workspace and the rulebook, then forward the blocked candidate group to HEAD before resolving the blocker. The read set declares which files must remain untouched by other concurrent work and tells the worker what the orchestrator considers stable context. Workers may read any file in the repository regardless of the read set.

A worker is a runtime instantiation of a perspective. Perspectives are static policy. Workers are ephemeral executions with state.
