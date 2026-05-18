---
name: Git Worktrees
desc: How Multorum materializes isolated worker workspaces.
category:
  - concept
belongs:
  - workspace-model
refines:
  - workspace-model
---

Each worker workspace is a git worktree created from the candidate group's base
commit:

```text
git worktree add .multorum/tr/<worker> <base-commit>
```

Workers in the same candidate group share the same base commit.
The first worker in the group sets that base.

Workers in different candidate groups may have different base commits.

After a worker reaches `MERGED` or `DISCARDED`, its identity may be reused for a
new worker.
Reuse always means "create a new worker here", not "reopen old state".

When reusing an explicit worker id with `--worker <worker>`, and the finalized
workspace still exists, `worker create` requires `--overwriting-worktree` to
replace that preserved worktree.
If the finalized workspace was already deleted, reuse does not require the
overwrite flag.

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [workspace-model](workspace-model.md)
- belongs (from): (none)

> **Sirno generated links end.**
