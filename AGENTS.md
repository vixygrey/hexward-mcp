<!-- markdownlint-disable MD013 -->

# AGENTS.md

Guidance for AI coding agents working in this repository.
People should start with the [README](README.md), [CONTRIBUTING.md](CONTRIBUTING.md), and the decision records in [docs/decisions/](docs/decisions/); this file is the short version for agents.

## What this project is

Hexward is a Rust library, MCP server, CLI, and host hook adapters that give AI coding agents grounded reads, hash-validated edits, deterministic rules, and privacy controls.
It plugs into existing agent hosts; it is **not** an agent harness ([ADR-0001](docs/decisions/0001-library-and-mcp-server.md)).

**Current status: early implementation.** The Cargo workspace, its crates (stubs until their tasks land), and CI exist (task 1.1), and so does the store's writer, read pool, and migrations (tasks 1.2 and 1.3); no capability is implemented yet.
Work proceeds through [docs/tasks.md](docs/tasks.md) in order.

## Read before you change anything

| If you are changing... | Read first |
| :--- | :--- |
| Anything | [docs/vision.md](docs/vision.md), [docs/overview.md](docs/overview.md) |
| A design choice | The relevant record in [docs/decisions/](docs/decisions/) |
| Scope or milestones | [docs/roadmap.md](docs/roadmap.md) |
| Any user-facing text, CLI output, or tool result wording | [docs/experience.md](docs/experience.md) (normative), the [Identity rules](#identity-rules) below with the estate's [Theme rules](https://github.com/vixygrey/vixygrey/blob/main/.assets/BRAND.md#theme-rules), and the [brand guide](.assets/BRAND.md) |
| Security or privacy behavior | [docs/threat-model.md](docs/threat-model.md) |
| Requirements, design, or tasks | All three, together: [requirements](docs/requirements.md), [design](docs/design.md), and [tasks](docs/tasks.md) |
| Terminology | [docs/glossary.md](docs/glossary.md) |

## Document hierarchy and the spec-first rule

Documents are layered; derived documents must never contradict their sources.

1. `docs/vision.md`: why. Changes rarely.
2. `docs/decisions/NNNN-*.md`: design decisions. **Never edit an accepted decision's substance.** Write a new record that supersedes it, and mark the old one `Superseded by ADR-NNNN`.
3. `docs/overview.md`, `docs/roadmap.md`, `docs/experience.md`, `docs/threat-model.md`: what and when.
4. `docs/requirements.md` → `docs/design.md` → `docs/tasks.md`: the build spec.

Behavior changes start in the documents. Code follows.
When you change a source document, update every derived document **in the same change**.

## Identifiers and traceability

These identifiers link the documents. Keep them consistent.

- **Capabilities:** `F01`–`F37` in the overview. Every capability that is not retired appears in at least one requirement's `**Capabilities:**` line.
- **Retired identifiers:** a retired capability, requirement, or property keeps its number with a *Retired* note, and the number is never reused.
- **Milestones:** `M0` Salt, `M1` Ward, `M2` Veil (MVP), `M3` Augury, `M4` Coven, `M5` Bloom (MLP).
- **Requirements:** `### Requirement N: Title (Mx)` with numbered EARS criteria (`WHEN … THE <Component> SHALL …`). Cite a criterion as `N.M`.
- **Components:** names such as `Edit_Engine` and `Ledger` are defined in the requirements glossary; use them exactly.
- **Properties:** `### Property N: Title` in the design, each with `**Validates:** Requirements …`. Tasks reference them as `**Property N: Title**` with a matching `_Validates: Requirements …_` line.
- **Tasks:** each leaf task ends with `_Requirements: …_`.
- **Decisions:** cite as `ADR-NNNN` with a relative link.

Invariants to preserve on every change:

- every requirement criterion is covered by at least one task;
- every property that is not retired exists in both the design and the tasks, with identical titles and `Validates` lists;
- every requirement or property reference points to something that exists;
- no requirement or task depends on a component from a later milestone;
- renumbering is a last resort; if you must, update every reference in the same change.

## Writing style

- **One sentence per line** in prose, so diffs stay readable.
- Start every Markdown file with `<!-- markdownlint-disable MD013 -->`.
- State targets as targets and measurements as measurements. Never present an unmeasured figure as a result.
- Put costs and limitations next to the feature they belong to. Be candid about weak defenses.
- Plain, direct language. Avoid "magic", "seamless", "simply", "just", and "AI-powered".
- Follow the vocabulary in `docs/experience.md` (The Book of Shadows): every themed word (ward, tome, pact, oath, seal, grimoire, coven, scry) has a plain meaning nearby, and the [Identity rules](#identity-rules) below decide where the theme may appear.

## Identity rules

Where the theme may appear in every room is set by the estate's [Theme rules](https://github.com/vixygrey/vixygrey/blob/main/.assets/BRAND.md#theme-rules); Hexward follows them, and the rules below add to them, stricter ([ADR-0031](docs/decisions/0031-plain-where-it-matters.md)).
Hexward shares these rules with Malefica.
Malefica's `CONVENTIONS.md` carries the same rule text.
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
```

`cargo xtask check` enforces the invariants above except one: whether a requirement's wording relies on a later milestone's component is checked in review.
Its Markdown lint runs rumdl with the rules in `.markdownlint.jsonc`, so it needs rumdl at the version CI pins: `cargo install rumdl --locked --version 0.4.2`.
`cargo xtask check markdown` runs the lint alone, and `rumdl fmt <file>` fixes most of what it reports.
CI runs `cargo xtask check` on every pull request.

## Product rules that code must honor

These are design commitments, not preferences. Do not work around them.

- **Hexward never calls a model** and contains no network client or inference code ([ADR-0011](docs/decisions/0011-no-model-calls.md)).
- **All file changes go through the gate pipeline**, which has a single commit point; nothing touches the working tree before it ([ADR-0006](docs/decisions/0006-gate-pipeline.md)).
- **Lines are addressed by `LINE:HASH` anchors**; only served lines are editable ([ADR-0023](docs/decisions/0023-keyed-line-anchors.md)).
- **Symbols keep stable keys**; re-indexing is a diff, never a replace ([ADR-0003](docs/decisions/0003-stable-symbol-keys.md)).
- **One daemon per repository owns all state**, with one writer task ([ADR-0004](docs/decisions/0004-per-repo-daemon.md)).
- **Secrets are tokenized** before any text leaves the daemon; the vault is never persisted ([ADR-0024](docs/decisions/0024-session-tagged-secret-tokens.md)).
- **Configuration is TOML only** ([ADR-0014](docs/decisions/0014-toml-only-config.md)).
- **Two registers:** developer-facing text comes from the message catalogue in the `familiar`, `ritual`, `plain`, and `quiet` voices; model-facing text is terse, structured, and never decorated. Errors, approval prompts, and safety notices contain no themed word in any voice ([ADR-0030](docs/decisions/0030-full-occult-identity.md), [ADR-0031](docs/decisions/0031-plain-where-it-matters.md)).
- **Hexward and TrueNorth MCP have separate jobs:** no code dependency either way; they meet only at the evidence export and the hook coexistence rules. Hexward makes no provenance or compliance claims ([ADR-0017](docs/decisions/0017-compass-and-truenorth-boundary.md)).

## Rust checks

The workspace layout and crate responsibilities are in [docs/design.md](docs/design.md).

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --all-targets --locked
```

CI runs the same commands on macOS and Linux on every pull request and every push to `main`.

- Rust 2024 edition. `rust-toolchain.toml` pins the Rust release Hexward builds with, and Dependabot moves it to each new stable release. `Cargo.toml`'s `rust-version` is the oldest Rust Hexward supports; raise it only when the code needs a newer release.
- Crates depend downward only; a feature crate must not depend on one first delivered in a later milestone. Only the composition crates named in the design may, and later features plug in through traits (see the workspace layout in `docs/design.md`).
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

Use [Jujutsu](https://jj-vcs.github.io/jj/) (`jj`) by default, and fall back to `git` only for what jj can't do.
The repository is colocated: `.jj/` and `.git/` sit side by side, so GitHub and every git tool see an ordinary git repository, and jj picks up anything done with `git` on its next command.
To colocate an existing clone, run `jj git init --colocate` in it once; it changes nothing on GitHub.
The rules below hold whichever tool makes the commit.

### Commands

| Step | jj (default) | git (fallback) |
| :--- | :--- | :--- |
| Start work from the latest `main` | `jj git fetch`, then `jj new main@origin` | `git fetch`, then `git switch -c <branch> origin/main` |
| Write the commit message | `jj describe -m "<message>"` | `git commit -m "<message>"` |
| Start the next commit | `jj new` | Stage and commit again |
| Name the branch | `jj bookmark create <branch> -r <commit>` | Named when created, above |
| Stay current with `main` | `jj git fetch`, then `jj rebase -o main@origin` | `git fetch`, then `git rebase origin/main` |
| Fold a fix into an earlier commit | `jj absorb`, or `jj squash --into <commit>` | `git commit --fixup <commit>`, then `git rebase --autosquash origin/main` |
| Push the branch | `jj push --bookmark <branch>` | `git push -u origin <branch>` |
| Find the commit that broke something | `jj bisect run --range <good>..<bad> -- <test command>` | `git bisect run <test command>` |

jj doesn't read git's configuration, so it needs your identity and signing key in its own (`jj config edit --user`):

```toml
[user]
name = "Your Name"
email = "you@example.com"  # the email GitHub verifies your signatures against

[signing]
behavior = "drop"  # don't sign while working: jj rewrites commits on almost every command
backend = "ssh"    # or "gpg"
key = "/path/to/your-signing-key.pub"

[revsets]
git-sign-on-push = "~signed() & mine()"

[working-copy]
eol-conversion = "input"  # store text with LF line endings, as .gitattributes asks git to
```

With this, `jj git push` signs every unsigned commit of yours before it leaves the machine, so every commit that reaches GitHub is signed.
Commits made with git are signed by git's own settings, as before.
To check signatures locally, set `signing.backends.ssh.allowed-signers` to the same allowed-signers file as git's `gpg.ssh.allowedSignersFile`.
Push with `jj push`, never plain `jj git push`.
`jj push` is the estate's alias: it runs this repository's pre-push hooks from `.pre-commit-config.yaml`, which scan the commits being pushed for secrets with gitleaks, and then runs `jj git push` with the same arguments.
Hallow's jj configuration provides it; on a machine Hallow doesn't manage, copy it from Hallow's `dotfiles/.config/jj/conf.d/estate.toml`.
With git, install the hooks once, so they scan staged changes before each commit and the commits being pushed before each push: `pre-commit install --hook-type pre-commit --hook-type pre-push`.
`eol-conversion` applies only to files jj reads after it is set, so set it before creating or cloning a repository.

### Trunk-based development

- `main` is the trunk. It is always releasable: it builds, every test and property test passes, and the docs are consistent.
- All work happens on short-lived branches (bookmarks, in jj) cut from the latest `main`, landed on `main` within a day or two. There are no long-lived feature, develop, or release branches.
- Name branches `<type>/<issue-number>-<short-slug>`, for example `feat/42-ledger-remap` or `docs/57-lease-expiry`.
- Rebase on `main` to stay current; never merge `main` into a branch.
- Nothing is pushed directly to `main`. Every change lands through a pull request with passing CI, without squashing, so each atomic commit reaches `main` intact.
  The `Land` workflow lands it, never GitHub's merge button, as [Pull requests](#pull-requests) describes.
- Every commit is signed with a key on its author's GitHub account, whichever tool makes it.
- Work too large for one short-lived branch is split into a sequence of issues and pull requests, each leaving `main` correct and complete. Unfinished capabilities stay unwired from user-facing surfaces (not registered as tools, commands, or config keys) until they are done. They are never merged in a broken or half-working state.

### Issue before code

Every change, including documentation, starts with a GitHub issue.

1. **Open or find the issue first.** It states the problem, why it matters, the acceptance criteria, and the spec items it touches (capability, requirement, task, property, or ADR).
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
- Clean up history before opening a pull request. Fold fixes to earlier commits into the commit they belong to (`jj absorb` or `jj squash --into <commit>`; with git, `git commit --fixup` then an autosquash rebase), so no `wip`, `fix typo`, or `address review` commits reach `main`.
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
- **Land** with the `Land` workflow, which pushes the pull request's head commit to `main` as a fast-forward, so the commits keep their hashes and their authors' signatures:
  1. Rebase the branch on the current `main`, and wait for every required check to pass on its head commit.
  2. Start `Land` from `main`, in the Actions tab or with `gh workflow run land.yml --ref main -f pull-request=<number>`.
  3. Its `check` job runs `quickening land-check <number>`, which refuses the pull request, saying what to do next, unless every rule on `main` holds for it.
  4. The maintainer approves the `push` job, which pushes the checked commit with the `land` environment's deploy key.
     GitHub marks the pull request merged and closes its issue.
  5. Delete the branch.
- **Why a workflow.** GitHub's "Rebase and merge" rewrites each commit and can't sign the result, and "Squash and merge" signs with GitHub's key and lands one commit in place of the atomic ones.
  A fast-forward push needs a bypass, and only the deploy key holds one, because a bypass held by an account goes with every credential that acts as it.
- **The cost.** `land-check` stands in for every rule the deploy key bypasses, so it refuses any rule or setting it can't verify, and a new rule on `main` blocks landing until `land-check` verifies it.
  Anyone who can approve the `push` job, or add a deploy key, can still put a commit on `main`; both stay with the maintainer.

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
