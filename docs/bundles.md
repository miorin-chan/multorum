---
updates:
  - workspace-layout
  - orchestrator-runtime-surface
  - mailbox-protocol
  - merge-pipeline
  - cli-orchestrator-worker-commands
  - cli-worker-local-and-query
---

# Bundles

See also: [Docs Index](index.md), [Rulebook Authoring](rulebook-authoring.md), [Workspace Layout](workspace-layout.md).

A bundle is a directory containing a `body.md` primary content file and an `artifacts/` subdirectory for supplementary files. Bundles are the shared content container used wherever Multorum stores structured content atomically: mailbox messages carry one and audit entries carry one for the orchestrator's rationale.

```text
<bundle-directory>/
  body.md          # primary Markdown content
  artifacts/       # optional auxiliary files
```

`body.md` and `artifacts/` are opaque to Multorum. The runtime materializes them from user-supplied payloads but never parses their content.

When a payload supplies files by path, Multorum consumes them rather than copying. On successful publication, the runtime moves the files into bundle storage and becomes responsible for retaining them.
