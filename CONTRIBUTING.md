<!-- markdownlint-disable MD013 -->

# Contributing to Hexward

Hexward is built spec-first.
A change to behavior starts as a change to the documents, and code follows.

## How the documents fit together

1. [docs/vision.md](docs/vision.md) says why. It changes rarely.
2. [docs/decisions/](docs/decisions/) records each design decision, one file per topic. A changed decision is rewritten in place, with a dated History line, after the maintainer approves it in the issue.
3. [docs/overview.md](docs/overview.md), [docs/roadmap.md](docs/roadmap.md), and [docs/threat-model.md](docs/threat-model.md) describe what Hexward is, when each capability ships, and what it protects.
4. [docs/experience.md](docs/experience.md) governs every user-facing string and interaction.
5. [docs/specs/](docs/specs/README.md) and [docs/design/](docs/design/README.md) are the build spec, derived from the above.

The work that builds the spec is in GitHub issues, one [milestone](https://github.com/vixygrey/hexward-mcp/milestones) per roadmap milestone.
An issue waits only on issues in its own or an earlier milestone.

When a change touches a decision or a capability, update the source document and every derived document in the same pull request, so they never drift apart.

## The coven

Everyone who takes part follows [The Rede](CODE_OF_CONDUCT.md), the project's code of conduct.

- Report bugs with the **Grievance** (bug report) issue form, request features with the **Petition** (feature request) form, and file planned work with the **Writ** (planned work) form; report security problems privately, as [SECURITY.md](SECURITY.md) describes.
- Labels are plain, so anyone can filter on them ([identity](docs/decisions/identity.md)): `bug`, `enhancement`, `documentation`, `build`, `ci`, `accessibility`, `adr`, `spec`, `question`, `duplicate`, `invalid`, `wontfix`, `good first issue`, and `help wanted`.

## Workflow

1. Every change, including documentation, starts with a GitHub issue that states the problem, the acceptance criteria, and the requirements it touches.
2. Agree on the approach in the issue when the change involves a design choice.
3. Branch from the latest `main` as `<type>/<issue-number>-<short-slug>`, for example `docs/57-lease-expiry`.
4. Write atomic, signed [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) with a `Refs: #N` footer.
5. Open a pull request that closes the issue.
6. Once every required check passes on a branch that is up to date with `main`, the maintainer lands it with a merge commit.
   Your commits land unchanged, with your signatures, and GitHub signs the merge commit.
   Keep the branch current by rebasing it, never by merging `main` into it.

[AGENTS.md](AGENTS.md) has the full rules for commits, pull requests, and traceability, and gives the command for each step, and the hooks to install first.

## Writing style

- One sentence per line in Markdown, so diffs show exactly what changed.
- State targets as targets and results as results.
- Name costs and limitations next to the feature they belong to.
- User-facing strings go in the message catalogue and follow the experience guide.

## Checks

Continuous integration runs `cargo fmt`, `cargo clippy`, and `cargo test` on Linux, and `cargo xtask check`, which verifies that:

- every capability F01–F37 that is not retired appears in at least one spec;
- every requirement has a `Test:`, or a `Check:` that names the issue whose work shows it;
- each spec's IDs share one prefix and ascend without repeats;
- every property test a `Check:` names carries the one issue that writes it, the same in every `Check:`;
- no document names a task by its number, since `docs/tasks.md` is retired;
- no crate depends on one from a later milestone, and the crates match the design's workspace table;
- every requirement reference, and every relative link and heading anchor, points to something that exists;
- every Markdown file passes the rules in `.markdownlint.jsonc`, checked with rumdl. Install it once with `cargo install rumdl --locked --version 0.4.3`.

Whether a requirement's wording, or an issue's work, relies on a later milestone's component is checked in review.
Run `cargo xtask check` before opening a pull request.

## Tests

The property tests the specs name are mandatory and implemented with `proptest`.
A milestone is not complete until all of its property tests pass.
