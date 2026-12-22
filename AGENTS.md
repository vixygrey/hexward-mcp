<!-- markdownlint-disable MD013 -->

# AGENTS.md

Guidance for AI coding agents working in this repository.
People should start with the [README](README.md), [CONTRIBUTING.md](CONTRIBUTING.md), and the decision records in [docs/decisions/](docs/decisions/); this file is the short version for agents.

## What this project is

Hexward is a Rust library, MCP server, CLI, and host hook adapters that give AI coding agents grounded reads, hash-validated edits, deterministic rules, and privacy controls.
It plugs into existing agent hosts; it is **not** an agent harness ([library-and-mcp-server](docs/decisions/library-and-mcp-server.md)).

**Current status: early development.** The Cargo workspace, its crates (stubs until their work lands), and CI exist, and so does the store's writer, read pool, and migrations; no capability is implemented yet.
Work proceeds through [docs/tasks.md](docs/tasks.md) in order.

## Read before you change anything

| If you are changing... | Read first |
| :--- | :--- |
| Anything | [docs/vision.md](docs/vision.md), [docs/overview.md](docs/overview.md) |
| A design choice | The relevant record in [docs/decisions/](docs/decisions/) |
| Scope or milestones | [docs/roadmap.md](docs/roadmap.md) |
| Any user-facing text, CLI output, or tool result wording | [docs/experience.md](docs/experience.md) (normative), the [Identity rules](#identity-rules) below with the estate's [Theme rules](https://github.com/vixygrey/muniment/blob/main/.assets/BRAND.md#theme-rules), and the [brand guide](.assets/BRAND.md) |
| Security or privacy behavior | [docs/threat-model.md](docs/threat-model.md) |
| Requirements, design, or tasks | All three, together: [requirements](docs/requirements/README.md), [design](docs/design/README.md), and [tasks](docs/tasks.md), and Muniment's [requirement-areas](https://github.com/vixygrey/muniment/blob/main/docs/decisions/requirement-areas.md) |
| Terminology | [docs/glossary.md](docs/glossary.md) |

## Document hierarchy and the spec-first rule

Documents are layered; derived documents must never contradict their sources.

1. `docs/vision.md`: why. Changes rarely.
2. `docs/decisions/<topic>.md`, and the estate-wide records in Muniment: design decisions, recorded only above the threshold in Muniment's [decision-records](https://github.com/vixygrey/muniment/blob/main/docs/decisions/decision-records.md).
   **A changed decision is rewritten in place**, after the maintainer approves its decision paragraph in the issue, with a dated History line that links the last commit holding the old text.
3. `docs/overview.md`, `docs/roadmap.md`, `docs/experience.md`, `docs/threat-model.md`: what and when.
4. `docs/requirements/<area>.md` → `docs/design/` → `docs/tasks.md`: the build spec.

Behavior changes start in the documents. Code follows.
When you change a source document, update every derived document **in the same change**.

## Identifiers and traceability

These identifiers link the documents. Keep them consistent.

- **Capabilities:** `F01`–`F37` in the overview. Every capability that is not retired appears in at least one requirement area's `**Capabilities:**` line.
- **Retired identifiers:** a retired capability or property keeps its number with a *Retired* note. A removed requirement leaves a gap in its area's IDs. No number or ID is ever reused.
- **Milestones:** `M0` Salt, `M1` Ward, `M2` Veil (MVP), `M3` Augury, `M4` Coven, `M5` Bloom (MLP).
- **Requirements:** one file per area in `docs/requirements/`, each requirement an EARS criterion in sentence case (`When, While, or If …, the <subject> MUST, SHOULD, or MAY …`, or `The <subject> MUST …`) with an ID in the area's prefix, such as `ANCHOR-4`, and a `Check:` or `Test:` line. Cite a requirement by its ID. A `Check:` names every property that validates the requirement, or, when none does, the tasks that cite it. The Former IDs table in [docs/requirements/](docs/requirements/README.md#former-ids) maps the old `N.M` numbers.
- **Components:** names such as `Edit_Engine` and `Ledger` are defined in [docs/glossary.md](docs/glossary.md); use them exactly.
- **Properties:** `### Property N: Title` in the design, each with `**Validates:** ANCHOR-1, …`. Tasks reference them as `**Property N: Title**` with a matching `_Validates: …_` line.
- **Tasks:** each leaf task ends with `_Requirements: …_`.
- **Decisions:** cite a record by its topic, with a relative link, such as [gate-pipeline](docs/decisions/gate-pipeline.md). The former `ADR-NNNN` numbers resolve through the Former numbers table in [docs/decisions/](docs/decisions/README.md#former-numbers).

Invariants to preserve on every change:

- every requirement is covered by at least one task;
- every requirement's `Check:` names the properties that validate it, or the tasks that cite it;
- every property that is not retired exists in both the design and the tasks, with identical titles and `Validates` lists;
- every requirement or property reference points to something that exists;
- no requirement or task depends on a component from a later milestone;
- an anchored area changes in the same pull request as its `paths`;
- requirement IDs are never renumbered or reused; append new ones.

## Writing style

- **One sentence per line** in prose, so diffs stay readable.
- Start every Markdown file with `<!-- markdownlint-disable MD013 -->`, except decision records and requirement areas, which start with the frontmatter Hedgewitch reads.
- State targets as targets and measurements as measurements. Never present an unmeasured figure as a result.
- Put costs and limitations next to the feature they belong to. Be candid about weak defenses.
- Plain, direct language. Avoid "magic", "seamless", "simply", "just", and "AI-powered".
- Follow the vocabulary in `docs/experience.md` (The Book of Shadows): every themed word (ward, tome, pact, oath, seal, grimoire, coven, scry) has a plain meaning nearby, and the [Identity rules](#identity-rules) below decide where the theme may appear.

## Identity rules

Where the theme may appear in every room is set by the estate's [Theme rules](https://github.com/vixygrey/muniment/blob/main/.assets/BRAND.md#theme-rules), kept in Muniment's master guide; Hexward follows them, and the rules below add to them, stricter ([identity](docs/decisions/identity.md)).
Hexward shares these rules with Malefica.
Malefica's `AGENTS.md` carries the same rule text.
Change them in both repositories together.

1. Identifiers stay plain. Package, crate, executable, file, and directory names, configuration keys, environment variables, tool names, JSON fields, and error codes use the project name or a plain word, never a themed word.
2. Model-facing text stays plain. Tool names, tool descriptions, input schemas, tool results, resource contents, and hook messages contain no themed word.
3. Plain command names are primary. Help text, shell completions, and documents lead with the plain name, and a themed name is only an alias that works the same way.
4. Install and setup instructions use only the plain command name, because people copy them from registries and host documentation.
5. Commands that other programs call have no themed alias.
6. Labels are plain. Use the GitHub default name where one exists, so `good first issue` and `help wanted` keep working.
7. Text that asks a person to act is plain in every voice. Errors, approval prompts, and safety notices contain no themed word. A glyph may stay when it has an ASCII fallback and states nothing the text does not also state. A label on a value the person reads, not follows, may keep its themed name, as Hexward's true name does.
8. The theme lives where a person is informed rather than asked: status, feeds, recaps, idle messages, document titles, issue template names, and release names.
9. Every themed word has a plain meaning, shown near its first use on a page.
10. A themed word has one meaning across both projects, or appears in only one of them.
11. The theme never makes light of real people who were persecuted, tortured, or executed.

## Checks to run

```sh
# Traceability invariants, crate milestone order, internal links, and Markdown lint (must pass)
cargo xtask check
# Decision records and requirement areas against Muniment's formats, with the Hedgewitch release CI pins
cargo test --workspace --all-targets --locked -- --list | hedgewitch tend --tests - --base origin/main
```

`cargo xtask check` enforces the invariants above except one: whether a requirement's wording relies on a later milestone's component is checked in review.
Its Markdown lint runs rumdl with the rules in `.markdownlint.jsonc`, so it needs rumdl at the version CI pins: `cargo install rumdl --locked --version 0.4.2`.
`cargo xtask check markdown` runs the lint alone, and `rumdl fmt <file>` fixes most of what it reports.
CI runs `cargo xtask check` on every pull request.

## Product rules that code must honor

These are design commitments, not preferences. Do not work around them.

- **Hexward never calls a model** and contains no network client or inference code ([no-model-calls](docs/decisions/no-model-calls.md)).
- **All file changes go through the gate pipeline**, which has a single commit point; nothing touches the working tree before it ([gate-pipeline](docs/decisions/gate-pipeline.md)).
- **Lines are addressed by `LINE:HASH` anchors**; only served lines are editable ([line-anchors](docs/decisions/line-anchors.md)).
- **Symbols keep stable keys**; re-indexing is a diff, never a replace ([symbol-keys](docs/decisions/symbol-keys.md)).
- **One daemon per repository owns all state**, with one writer task ([daemon](docs/decisions/daemon.md)).
- **Secrets are tokenized** before any text leaves the daemon; the vault is never persisted ([secret-tokens](docs/decisions/secret-tokens.md)).
- **Configuration is TOML only** ([config](docs/decisions/config.md)).
- **Two registers:** developer-facing text comes from the message catalogue in the `familiar`, `ritual`, `plain`, and `quiet` voices; model-facing text is terse, structured, and never decorated. Errors, approval prompts, and safety notices contain no themed word in any voice ([identity](docs/decisions/identity.md), [identity](docs/decisions/identity.md)).
- **Hexward and Malefica have separate jobs:** no code dependency either way; they meet only at the evidence export, the hook coexistence rules, and pre-apply checks. Hexward makes no provenance or compliance claims ([malefica-boundary](docs/decisions/malefica-boundary.md)).

## Rust checks

The workspace layout and crate responsibilities are in [docs/design/](docs/design/README.md).

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --all-targets --locked
```

CI runs the same commands on Linux on every pull request and every push to `main`.

- Rust 2024 edition. `rust-toolchain.toml` pins the Rust release Hexward builds with, and Dependabot moves it to each new stable release. `Cargo.toml`'s `rust-version` is the oldest Rust Hexward supports; raise it only when the code needs a newer release.
- Crates depend downward only; a feature crate must not depend on one first delivered in a later milestone. Only the composition crates named in the design may, and later features plug in through traits (see the workspace layout in `docs/design/`).
- Each correctness property is one `proptest` test named after its number (for example `property_02_served_positions_stay_true`), with at least 256 cases. Property tests are mandatory.
- Run blocking SQLite calls off the async runtime.
- Every error is typed and carries what happened, why, and what to do next.
- No `unwrap()` or `expect()` outside tests, except for invariants documented in a comment.
- New user-facing strings go in the message catalogue with all four voices, never inline.
- Where Hexward works with git, shell out to `git` for anything git decides, so it agrees with the user's git.

## Do it right the first time

Quality is not traded for speed or effort in this repository.
The correct solution is the only acceptable solution, however much work it takes.

- **No hacks, workarounds, or shortcuts.** Fix the root cause, not the symptom.
- **No deferred correctness.** Do not leave `TODO`, `FIXME`, or "temporary" code that papers over a known problem. If something is out of scope, it gets its own issue, and the current change stays correct without it.
- **Never silence a signal.** Do not disable, skip, or weaken tests, property tests, lints, CI checks, or compiler warnings to get a change through. An `#[allow(...)]` needs a comment explaining why the lint is wrong in that exact place.
- **Never swallow errors.** No ignored `Result`s, empty catch-alls, or fallbacks that hide a failure.
- **No special cases to pass a test.** Tests verify behavior; code never detects or bends around them.
- **Fix the design when the design is wrong.** If the right solution conflicts with a spec or decision record, stop, change the document first (a new ADR where needed), then implement.
- **If the right fix is bigger than the task, say so.** Stop, explain what the correct solution requires, and get agreement to widen the scope. Do not ship a smaller workaround in its place.
- Effort, time, and the size of a diff are never reasons to choose a lesser solution. When in doubt, ask rather than compromise.

## Version control

Use `git`, and no other version control tool.

### Commands

| Step | Command |
| :--- | :--- |
| Start work from the latest `main` | `git fetch`, then `git switch -c <branch> --no-track origin/main` |
| Commit | Stage the change, then `git commit` |
| Stay current with `main` | `git fetch`, then `git rebase origin/main` |
| Fold a fix into an earlier commit | `git commit --fixup <commit>`, then `git rebase --autosquash origin/main` |
| Push the branch | `git push -u origin <branch>` |
| Push it again after a rebase | `git push --force-with-lease` |
| Find the commit that broke something | `git bisect start <bad> <good>`, then `git bisect run <test command>` |

Every commit must be signed, so set up signing once on each machine (`git config --global --edit`):

```gitconfig
[user]
    name = Your Name
    email = you@example.com  # the email GitHub verifies your signatures against
    signingkey = /path/to/your-signing-key.pub

[gpg]
    format = ssh  # or "openpgp"

[commit]
    gpgsign = true

[tag]
    gpgsign = true
```

Install the hooks once in each clone, before the first commit: `pre-commit install --hook-type pre-commit --hook-type pre-push`.
They scan staged changes before each commit, and the commits being pushed before each push, for secrets with gitleaks.
Cloning doesn't install them, and without them nothing scans on your machine.
Never skip them with `--no-verify`.

### Trunk-based development

- `main` is the trunk. It is always releasable: it builds, every test and property test passes, and the docs are consistent.
- All work happens on short-lived branches cut from the latest `main`, landed on `main` within a day or two. There are no long-lived feature, develop, or release branches.
- Name branches `<type>/<issue-number>-<short-slug>`, for example `feat/42-ledger-remap` or `docs/57-lease-expiry`.
- Rebase on `main` to stay current; never merge `main` into a branch.
- Nothing is pushed directly to `main`. Every change lands through a pull request with passing CI, without squashing, so each atomic commit reaches `main` intact.
  It lands as a merge commit of a branch that is up to date with `main`, as [Pull requests](#pull-requests) describes.
- Every commit is signed with a key on its author's GitHub account.
- Work too large for one short-lived branch is split into a sequence of issues and pull requests, each leaving `main` correct and complete. Unfinished capabilities stay unwired from user-facing surfaces (not registered as tools, commands, or config keys) until they are done. They are never merged in a broken or half-working state.

### Issue before code

Every change, including documentation, starts with a GitHub issue.

1. **Open or find the issue first.** It states the problem, why it matters, the acceptance criteria, and the spec items it touches (capability, requirement, task, property, or decision record).
2. **Agree on the approach** in the issue when the change involves a design choice, before writing code.
3. **Branch from `main`** using the issue number in the branch name.
4. **Link everything back:** commits reference the issue in a `Refs: #N` footer, and the pull request closes it with `Closes #N`.

If you cannot create or find an issue, stop and ask a human to create one. Do not start the work without it.
The one exception is Dependabot's update pull requests, which describe themselves.

### Atomic commits

- One logical change per commit. A commit does one thing completely, and its subject can say what in one line.
- Every commit builds, passes lint, and passes all tests on its own, so bisecting always works.
- Documents and the code that implements them go in the same commit when they change together.
- Separate refactors from behavior changes: make the refactor commit first, then the change.
- Clean up history before opening a pull request. Fold fixes to earlier commits into the commit they belong to (`git commit --fixup`, then an autosquash rebase), so no `wip`, `fix typo`, or `address review` commits reach `main`.
- Never commit `.hexward/`, secrets, credentials, or generated build output.

### Conventional Commits

Follow [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/):

```text
<type>(<optional scope>): <imperative summary, lowercase, no period>

<body: what changed and why, wrapped at 72 columns>

Refs: #<issue>
```

- **Types:** `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `build`, `ci`, `chore`, `revert`.
- **Scopes:** a crate without the `hexward-` prefix (`edit`, `index`, `daemon`, `mcp`), or a document area (`specs`, `adr`, `experience`, `roadmap`).
- **Breaking changes:** add `!` after the type or scope, and a `BREAKING CHANGE:` footer describing the migration.
- **Merge commits** keep GitHub's default message, "Merge pull request #N from <branch>", and are the one exception: changelog tools skip them, so each change is counted once, from its own commits.
- Summaries stay under about 72 characters, for example `feat(edit): remap served lines after applied change sets`.

### Pull requests

- **Title:** a Conventional Commit summary, the same format as a commit subject.
- **Body:**
  - `Closes #N`;
  - what changed and why;
  - the spec items affected (capabilities, requirements, properties, tasks, ADRs);
  - how it was verified (tests, property tests, lint, manual checks);
  - any follow-up issues opened.
- **Size:** small enough to review in one sitting. Split anything larger into a stack of pull requests that each stand on their own.
- **Before requesting review,** confirm that:
  - CI is green;
  - every commit is atomic and conventional;
  - docs and specs are updated in the same pull request;
  - the traceability invariants above hold.
- **Land** with GitHub's **Create a merge commit** button, the only merge method the repository allows:
  1. Rebase the branch on the current `main`, so the merge commit holds the same files CI tested.
     Never use the **Update branch** button to merge `main` into the branch.
  2. Wait for every required check to pass on the head commit.
  3. The maintainer merges it, with GitHub's default message.
     The branch's commits land unchanged, with their hashes and their authors' signatures, and GitHub signs the merge commit.
  4. Delete the branch.
- **Why merge commits.** GitHub's "Rebase and merge" rewrites each commit and can't sign the result, and "Squash and merge" signs with GitHub's key and lands one commit in place of the atomic ones.
  A merge commit keeps both, with no bypass of the rules on `main`, so GitHub enforces every one of them.
- **The cost.** History on `main` isn't linear.
  Use `git log --first-parent` to see one line for each pull request, and `git bisect --first-parent` to find the pull request that broke something before the commit.
  The rules on `main` can't refuse merge commits, so CI's `Commits` job, which `Checks` needs, refuses a pull request that contains one.

### GitHub CLI

These `gh` commands run without asking first:

- every `gh issue` command except `gh issue delete` and `gh issue transfer`;
- `gh pr create`, `gh pr checkout`, `gh pr status`, `gh pr checks`, `gh pr view`, and `gh pr list`;
- `gh run list`, `gh run watch`, and `gh run view`.

Every other `gh` command needs the user's approval, each time, before it runs: for example `gh pr merge`, `gh pr edit`, `gh pr comment`, `gh issue delete`, `gh repo`, `gh release`, and `gh api`.
Say what the command will do and wait for a yes; approval for one command never covers the next.

## When you're unsure

- If a request conflicts with an accepted decision, stop and say so instead of quietly diverging.
- If the specs are ambiguous, record the question in [docs/open-questions.md](docs/open-questions.md) with how it will be answered, and pick the most conservative reading.
- Prefer a smaller, complete change over a larger, partial one, but never a smaller incorrect one.
