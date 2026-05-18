---
name: File-Set Algebra
desc: The rulebook language for compiling ownership boundaries.
category:
  - concept
belongs:
  - rulebook
refines:
  - rulebook
---

Multorum describes ownership boundaries through a small algebra of named file
sets.
The algebra gives the project a stable vocabulary for regions of the repository.

Syntax:

```text
glob       ::= <glob pattern>              e.g. "src/auth/**", "**/*.spec.md"
directory  ::= <literal directory path>    e.g. "third_party/vendor/"
name       ::= <identifier>                e.g. AuthFiles, SpecFiles
expr       ::= name                        reference
             | expr "|" expr               union
             | expr "&" expr               intersection
             | expr "-" expr               difference
             | "(" expr ")"                grouping

definition ::= name ".glob"   "=" glob        primitive - binds a name to a glob
             | name ".opaque" "=" directory   opaque   - binds a name to a directory prefix
             | name "=" expr                  compound - binds a name to an expression
```

`A | B` produces every file in either set.
`A & B` keeps only files present in both.
`A - B` keeps files in `A` that are not in `B`.
Precedence is flat.
Use parentheses when grouping matters.

File-set names and perspective names use CamelCase.
Worker ids use kebab-case.

Names are defined in the `[fileset]` table.
A name may bind a primitive glob with `.glob`, an opaque directory with
`.opaque`, or a compound expression referencing other names.
Perspectives reference these names in their `read` and `write` fields.

Example:

```toml
[fileset]
SpecFiles.glob = "**/*.spec.md"
TestFiles.glob = "**/test/**"

AuthFiles.glob = "auth/**"
AuthSpecs = "AuthFiles & SpecFiles"
AuthTests = "AuthFiles & TestFiles"

[perspective.AuthImplementor]
read  = "AuthSpecs"
write = "AuthFiles - AuthSpecs - AuthTests"

[perspective.AuthTester]
read  = "AuthSpecs | AuthTests"
write = "AuthTests"
```

The example uses intersection to carve out cross-cutting subsets and difference
to partition ownership.
`AuthImplementor` writes production auth code.
`AuthTester` writes auth tests.
Their write sets are disjoint, so they may run concurrently.

An opaque definition declares exclusive ownership of a directory subtree.
Files under an opaque prefix are invisible to every `.glob` expansion in the
same `[fileset]` table.
The opaque owner is the sole gateway to those files in the algebra.

```toml
[fileset]
VendorLibs.opaque = "third_party/vendor/"
AllRust.glob = "**/*.rs"
SpecFiles.glob = "**/*.spec.md"
```

`AllRust` matches every `.rs` file outside `third_party/vendor/`.
A file like `third_party/vendor/lib.rs` appears only in `VendorLibs`.
To reference vendor Rust files in an expression, use `VendorLibs` directly.

An opaque directory path is a literal relative path with no glob metacharacters.
The compiler normalizes it to end with `/`.
Compound expressions operate on already-resolved sets and are unaffected by
opacity.
An opaque set can appear in union, intersection, or difference like any other
name.

When Multorum needs a concrete boundary, it compiles expressions into concrete
file lists by expanding globs against the working tree and evaluating set
operations.

Compilation has three phases:

1. Resolve opaque definitions by collecting every file under each opaque prefix.
2. Build the reduced file list by removing files claimed by opaque definitions.
3. Resolve `.glob` primitives against the reduced file list, then resolve compounds in topological order.

Compile-time validation checks:

- no cycles in file-set definitions
- no undefined references
- `.opaque` paths contain no glob metacharacters: `*`, `?`, `[`, or `{`
- no two `.opaque` definitions have overlapping prefixes
- empty `.opaque` path, `""`, and `"/"` are rejected
- empty sets are allowed but produce a warning

Compilation proves that the rulebook is structurally valid.
It does not prove that a new worker can run concurrently with active workers.
That check happens at worker creation time.

---

> **Sirno generated links begin. Do not edit this section.**

- belongs (to):
  - [rulebook](rulebook.md)
- belongs (from): (none)

> **Sirno generated links end.**
