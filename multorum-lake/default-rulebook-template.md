---
name: Default Rulebook Template
desc: The sparse rulebook and runtime scaffold created by initialization.
category:
  - concept
belongs:
  - rulebook
refines:
  - rulebook
---

`multorum init` creates a sparse committed rulebook template and prepares the
empty orchestrator runtime scaffold under `.multorum/orchestrator/`.
The runtime scaffold contains `group/`, `worker/`, and `exclusion-set.txt`.

Default rulebook:

```toml
# Define shared file ownership vocabulary first.
# `Name.glob` binds a glob; `Name.opaque` claims a directory exclusively.
# `Name = "Expr"` combines names with |, &, and -.
[fileset]

# Add one table per perspective under `[perspective.<Name>]`.
# `write` names the files that perspective may modify (optional, default empty).
# `read` names stable context files that concurrent work must not write (optional, default empty).
[perspective]

# Add pre-merge gates in execution order.
# Add commands under `[check.command]` and optional skip policies under `[check.policy]`.
[check]
pipeline = []
```

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [rulebook](rulebook.md)
- belongs (from): (none)

> **Sirno generated links end.**
