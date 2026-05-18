---
name: Bundles
desc: The atomic content container used by mailboxes and audit rationale.
category:
  - concept
belongs:
  - workspace-model
refines:
  - workspace-model
---

A bundle is a directory containing a `body.md` primary content file and an
`artifacts/` subdirectory for supplementary files.

Bundles are the shared content container used wherever Multorum stores
structured content atomically.
Mailbox messages carry one.
Audit entries carry one for the orchestrator's rationale.

Bundle layout:

```text
<bundle-directory>/
  body.md          # primary Markdown content
  artifacts/       # optional auxiliary files
```

`body.md` and `artifacts/` are opaque to Multorum.
The runtime materializes them from user-supplied payloads but never parses their
content.

When a payload supplies files by path, Multorum consumes them rather than
copying them.
On successful publication, the runtime moves the files into bundle storage and
becomes responsible for retaining them.

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [workspace-model](workspace-model.md)
- belongs (from): (none)

> **Sirno generated links end.**
