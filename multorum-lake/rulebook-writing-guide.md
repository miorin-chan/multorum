---
name: Writing a Good Rulebook
desc: How to design ownership policy around real parallel work.
category:
  - concept
belongs:
  - rulebook
refines:
  - rulebook
---

A rulebook succeeds when perspectives can run concurrently without the
orchestrator constantly mediating boundary violations.
The goal is a vocabulary of file sets and perspectives that maps naturally onto
the work the project actually does.

Build the file-set vocabulary first.
Start from primitives.
Each primitive binds a glob or opaque directory to a name that describes a
region of the repository in team language, such as `AuthFiles`, `ApiHandlers`,
or `MigrationScripts`.
Use compound expressions to carve those regions into subsets that match how work
is divided, such as specs versus implementation or tests versus production code.

Good file-set names describe what lives in the region, not how it will be used.
`AuthFiles` is better than `AuthWorkerScope` because the same region may appear
in multiple perspectives with different roles.

Use `.opaque` for directories that should be indivisible units of ownership:
vendored dependencies, generated code trees, or any subtree where one
perspective must have unchallenged authority over every file inside.
Opaque directories prevent broad globs such as `**/*.rs` from accidentally
reaching into regions that belong to a dedicated owner.

Use `.glob` for cross-cutting patterns, extension-based selections, and regions
where set operations are expected to subdivide matched files.
Keep primitive globs specific enough that they do not silently swallow unrelated
files as the repository grows.
`src/auth/**` is better than `**/*auth*`.

Order file-set definitions so opaques and primitives come first and compounds
follow, grouped by subsystem.
A reader should be able to scan `[fileset]` top-to-bottom and understand the
repository's ownership map.

A perspective is a role, not a task.
Name it for the kind of work it authorizes.
`AuthImplementor` is reusable.
`FixLoginBug` is a one-shot label that does not explain the boundary.

Each perspective declares two things:

- `write`: the closed set of existing files this role may modify
- `read`: the files that must remain stable while this role is active

Workers cannot create files outside their write set.
If a task needs a new file, the orchestrator must create the file and update the
rulebook before the worker can proceed.
`write` may be omitted or empty for read-only perspectives.

The read set tells Multorum which files concurrent work must not disturb and
tells the worker what the orchestrator considers stable context.
Workers can still read the entire repository.
`read` may be omitted or empty when no stability guarantee is needed.

Design perspectives so intended concurrent work satisfies the conflict-free
invariant naturally.
Two perspectives whose write sets overlap are not actually parallel work.
They must run sequentially.

Keep read sets narrow.
Putting every file in the read set blocks all concurrent writes.
Include only files the worker genuinely depends on as stable context:
specs, interfaces, shared types, and configuration.
The project's own rulebook reads `ProjectSurfaceFiles` rather than the entire
tree.

Partition rather than overlap.
The most useful pattern is splitting a subsystem into non-overlapping write sets
using set difference:

```toml
AuthSpecs = "AuthFiles & SpecFiles"
AuthTests = "AuthFiles & TestFiles"

[perspective.AuthImplementor]
write = "AuthFiles - AuthSpecs - AuthTests"

[perspective.AuthTester]
write = "AuthTests"
```

`AuthImplementor` writes production auth code.
`AuthTester` writes auth tests.
Their write sets are disjoint because one subtracts what the other owns.
Both read the specs, so specs stay stable while either role is active.

When perspectives must share awareness of a region without writing to it, put
the shared files in both read sets.
When one perspective produces files that another consumes, the consumer reads
them and the producer writes them.
They must never both write them.

Declare checks in the order they should run.
Fast checks go first, such as formatting and linting.
Expensive checks, such as full test suites, should run after basic hygiene
passes.

Mark a check `skippable` only when the orchestrator can reasonably judge from
worker-submitted evidence that the check would pass.
Full test suites and whole-workspace lints are common candidates.
Format checks are usually not worth skipping because they are fast and
deterministic.

The rulebook is committed to version control and versioned with the code.
Update it when modules appear, subsystems are reorganized, or ownership
boundaries shift.
Add file sets for new regions.
Adjust perspectives when responsibilities move.
Remove file sets and perspectives that no longer correspond to real work.

Multorum has no separate rulebook activation step.
Operations that compile policy read `.multorum/rulebook.toml` from the current
working tree when they run.

When expanding a perspective boundary for a live candidate group, the recompiled
boundary must be a superset of the current boundary.
Reduction is rejected.
If a perspective needs to shrink, finalize its active workers first.

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [rulebook](rulebook.md)
- belongs (from): (none)

> **Sirno generated links end.**
