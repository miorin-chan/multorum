---
name: "sirno-wiki-entry"
description: "Split a monolithic design or architecture Markdown document into smaller linked 'Sirno Wiki Entry' pages under docs/, preserving source prose as much as possible while adding focused navigation, stable page ids, and review links."
---

# Sirno Wiki Entry

Use this skill when a repository has one large design document and the task is to turn it into smaller linked Markdown pages without rewriting the design itself.

A **Sirno Wiki Entry** is one flattened Markdown page for one coherent concept. Its filename stem is the entry id.

## Outcome

Produce:

- one `docs/index.md` entrypoint
- one flat `.md` file per entry
- minimal navigation links between entries
- YAML front matter when the task asks for metadata such as `updates`

Keep the monolithic source document unless the task explicitly says to replace it.

## Workflow

1. Read the source document and map its heading tree, cross-references, code fences, and repeated concepts.
2. Choose entry boundaries around coherent concepts, not arbitrary heading counts.
3. Extract contiguous source sections with as little prose change as possible.
4. Promote the source heading to the page title when that keeps the page natural.
5. Add one small navigation line near the top of each entry.
6. Rewrite local anchor links so each entry stands alone.
7. Verify that each source section has exactly one destination entry unless the task explicitly allows duplication.

## Segmentation Taste

Prefer these boundaries:

- one entry per top-level concept when the concept already reads as a self-contained page
- one entry for a small cluster of subsections that define the same runtime object, operator surface, or workflow
- one entry for a long advisory section when its subsections are all part of one authoring guide

Avoid these boundaries:

- splitting a concept just because it has multiple `###` headings
- separating definitions that readers must understand together
- creating tiny pages whose only purpose is to preserve heading symmetry

Use this rule of thumb:

- split when it reduces search and reading cost more than it increases cross-link cost
- keep sections together when separating them would create constant page hopping

Good examples:

- group “candidate groups” with “conflict-free invariant”
- group worker-local command subsections that form one CLI surface
- keep a long “writing a good rulebook” guide together

## Linking Taste

Links should help reorientation, not simulate a graph database.

Add:

- an index page that lists entries in reading order
- a short `See also` line with the most relevant neighboring or dependent entries
- rewritten inline links when the source text previously relied on same-page anchors

Do not add:

- exhaustive backlinks everywhere
- links to loosely related pages that do not affect understanding
- duplicate summary prose just to justify a link

Prefer links to:

- direct prerequisites
- direct consequences
- the closest operator or API page that implements the concept

## Entry Ids And Filenames

- Use human-readable kebab-case ids.
- Keep the filename stem equal to the id.
- Prefer stable concept names over temporary editorial names.
- If the source heading is already good, derive the id directly from it.

Examples:

- `candidate-groups-and-conflicts.md`
- `worker-lifecycle.md`
- `cli-orchestrator-worker-commands.md`

## Front Matter

When metadata is requested, add YAML front matter separated by `---`.

For `updates`, list the other entry ids that should be reviewed if this entry changes. Treat `updates` as a review set, not as a full dependency closure.

Include pages that would likely need a sanity check because they:

- restate the same invariant
- expose the same behavior through CLI or MCP surfaces
- depend on the same runtime state or storage layout
- rely on the same examples or policy rules

Do not include every transitive neighbor. The list should stay useful for review.

## Extraction Rules

- Preserve paragraphs, lists, tables, and code fences verbatim whenever possible.
- Remove only scaffolding that no longer makes sense in the smaller page, such as a global table of contents or section separators.
- If a page needs context to stand alone, add only the smallest framing line necessary.
- Keep examples byte-stable when the task cares about fidelity.

## Review Checklist

- every source section has one home
- no important paragraph was dropped
- code fences that serve as canonical examples still match the source
- rewritten links resolve
- `updates` ids refer to real entries
- a reader can understand each entry without reopening the monolith immediately
