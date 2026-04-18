---
updates:
  - workspace-layout
  - orchestrator-runtime-surface
  - worker-lifecycle
  - mailbox-protocol
  - cli-orchestrator-worker-commands
  - cli-worker-local-and-query
---

# Worker Runtime Surface

See also: [Docs Index](index.md), [Orchestrator Runtime Surface](orchestrator-runtime-surface.md), [Worker Lifecycle](worker-lifecycle.md).

## Git Worktrees

Each worker workspace is a git worktree created from the candidate group's base commit:

```text
git worktree add .multorum/tr/<worker> <base-commit>
```

Workers in the same candidate group share the same base commit, set when the first worker in the group is created. Workers in different candidate groups may have different base commits.

After a worker reaches `MERGED` or `DISCARDED`, its identity may be reused for a new worker. Reuse is always "create a new worker here", not "reopen old state". When reusing an explicit worker id (`--worker <worker>`) and the finalized workspace still exists, `worker create` requires `--overwriting-worktree` to replace that preserved worktree. If the finalized workspace was already deleted, reuse does not require the overwrite flag.

## Worker Runtime Surface

Every worker worktree has its own `.multorum/` directory, separate from the orchestrator's. At creation time, Multorum materializes:

```text
.multorum/
  rulebook.toml      # snapshot from the base commit
  contract.toml      # worker, perspective, base commit
  read-set.txt       # compiled read set
  write-set.txt      # compiled write set
  inbox/
    new/
    ack/
  outbox/
    new/
    ack/
```

These files are runtime-only and must never be committed. Multorum installs local ignore rules in each worktree to keep them outside version control.
