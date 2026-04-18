---
updates:
  - check-pipeline
  - bundles
  - orchestrator-runtime-surface
  - worker-lifecycle
  - mailbox-protocol
  - mcp-surface
  - cli-orchestrator-worker-commands
---

# Merge Pipeline

See also: [Docs Index](index.md), [Mailbox Protocol](mailbox-protocol.md), [MCP Surface](mcp-surface.md).

Before a worker's commit reaches the canonical codebase, it must pass two gates.

## Scope Enforcement

Multorum verifies that every touched file is inside the worker's compiled write set. This check cannot be skipped, waived, or overridden. It is the authoritative enforcement point for write ownership.

An intentionally empty worker commit is valid: it touches no files, so scope enforcement passes with an empty changed-file set. This supports analysis-only merges that carry evidence in bundle content rather than code diffs.

Client-side hooks in worker worktrees serve as early warnings only; scope enforcement at merge time is authoritative.

## Project Checks

After scope enforcement passes, Multorum runs the checks declared in `[check.pipeline]` in order. These may be builds, tests, linters, format checks, or any other command.

## Evidence

Workers may submit evidence with their reports or commits to support the case for merging or to ask the orchestrator to skip `skippable` checks. Evidence should include actual output or analysis, not just a claim — failed evidence is still valid when the worker wants the orchestrator to make a judgment call. Multorum carries evidence but does not judge it; the orchestrator decides whether to trust it or not.

## Audit

After a successful merge, Multorum writes an audit entry to `.multorum/audit/<worker>-<head-prefix6>/entry.toml`. The entry records the worker, perspective, base commit, integrated head commit, changed files, checks ran, checks skipped, and the orchestrator's rationale. The rationale is a bundle attached to the `merge` command via exactly one of `--body-text` or `--body-path`, plus any `--artifact` flags. Multorum writes rationale files under `.multorum/audit/<worker>-<head-prefix6>/` (see [Bundles](bundles.md)).

Audit rationale should be self-contained. Record actual findings in the audit bundle body and artifacts rather than references to worker outbox paths, because worker worktrees and outboxes are runtime state and may be deleted after merge confirmation.
