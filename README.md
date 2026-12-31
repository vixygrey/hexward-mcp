<!-- markdownlint-disable MD013 -->
<!-- The masthead image deliberately comes before the title, so MD041 (first line must be a heading) does not apply to it. -->
<!-- markdownlint-disable-next-line MD041 -->
![Hexward, the scrying room: a masthead Gildframe drew, with the unicursal hexagram sigil inside a hexagon, a crescent at its heart, glowing leaf green, in a deep sage-green night sky, petals drifting, and the tagline: Every line warded.](.assets/hexward-masthead.png)

# 🔮 Hexward

**Every line warded.**

Hexward is a Rust library, MCP server, and CLI that gives AI coding agents a grounded, safe way to read and change code.
It plugs into the agent you already use (Claude Code, Codex, OpenCode, or any client that speaks the Model Context Protocol) and adds three things those agents lack:

- **Grounding.** The agent queries your repository as a typed structure (symbols, references, folded outlines) instead of guessing names and reading whole files.
- **Edits that can't clobber.** Every line the agent is shown carries a `LINE:HASH` tag. Edits name those tags, are checked against the file on disk, apply all-or-nothing across files, and can be undone.
- **Rules that hold.** Project rules run as deterministic Rust code before a change lands, and, on hosts with pre-tool hooks (Claude Code first), host hooks hold the agent's built-in tools to the same rules, so a prompt can't talk its way around them.

Hexward runs locally, ships as one static binary, and never calls a model.
It targets Linux first; Windows support is planned for M5 Bloom, and macOS is a later decision.

> **Status: early development.**
> The Cargo workspace, its crates (stubs until their work lands), its spec checks, and CI exist, and so does the store's writer, read pool, and migrations; no capability is implemented yet.
> Every capability described here is intended behavior, and every performance figure is a target to be measured, not a result.
> Work starts with M0 Salt as a benchmark experiment; later milestones wait for the sequencing gate in [docs/roadmap.md](docs/roadmap.md).

## What it feels like

Setting up a repository:

```text
$ hexward init --host claude-code

  ⬡  Casting the circle on ~/src/billing-api

  ✓ 1,284 files woven     rust · typescript · toml · sql
  ✓ 9,912 symbols found    in 3.1s
  ✓ Claude Code bound      native edits now go to Hexward's edit tool
  ✓ the pact is written    hexward.toml · 1 example ward, 1 verification command

  The circle is cast. Your familiar is bound to this repository;
  start Claude Code here and ask it to find something.
  Run `hexward watch` in another pane to see what it's doing.
```

What the agent sees when it asks for an outline (no flourishes, just what it needs):

```text
src/billing/invoice.rs  (rust, 214 lines, 9 symbols)
  12:4c1e  pub struct Invoice {
  13:9a07      pub id: InvoiceId,
  14:e2b5      pub lines: Vec<LineItem>,
  15:7d3f  }
  17:0b62  impl Invoice {
  18:c81a      pub fn total(&self) -> Money { … 11 lines }
  31:5f90      pub fn apply_discount(&mut self, pct: Percent) -> Result<(), BillingError> { … 23 lines }
  56:d13c  }
hint: read(symbol: "Invoice.apply_discount") to see a body.
```

And when something it tried is unsafe:

```text
$ hexward watch
  14:02  ⚠ stale edit caught   src/billing/invoice.rs:31
         You changed this line after the agent read it. Your version is safe;
         the agent has been asked to re-read.
```

## How it fits

```mermaid
flowchart LR
    DEV[Developer] --> HOST[Agent host: Claude Code, Codex, OpenCode, ...]
    HOST -- MCP tools --> MCP[hexward mcp]
    HOST -- native tool hooks --> HOOK[hexward hook]
    MCP --> D[(hexward daemon, one per repo)]
    HOOK --> D
    WATCH[hexward watch] --> D
    D --> REPO[Your repository]
    D --> STATE[(.hexward/state.db)]
```

The agent host keeps doing what it does well: running the model, the conversation, and its own sandbox.
Hexward owns the layer underneath: what the code is, what changed, which edits are safe, and which rules apply.

## Roadmap at a glance

| Release | Milestones | What you get |
| :--- | :--- | :--- |
| **MVP** (v0.3 *Imbolc*) | M0 Salt, M1 Ward, M2 Veil | Grounded reads, hash-validated edits, undo, deterministic rules, host hooks, approvals, secret tokenization, local-only files, a logbook with an evidence export |
| **MLP** (v1.0 *Litha*) | M3 Augury, M4 Coven, M5 Bloom | Structural codemods, impact analysis and affected tests, change reviews, edit-ready diagnostics, budgeted context, multi-agent coordination, a live scrying view, policy packs (tomes), stats, tarot-card session readings, and Windows support |

See [docs/roadmap.md](docs/roadmap.md) for exit criteria and benchmark gates.

## Hexward and Malefica

[Malefica](https://github.com/vixygrey/malefica-mcp), from the same author, is a verification and provenance layer: it proves that agent-written code was test-verified.
It succeeds TrueNorth MCP, which was archived on 2026-12-15, so decision records written before then still call it TrueNorth.
The two have separate jobs ([malefica-boundary](docs/decisions/malefica-boundary.md)):

- **Hexward** helps the agent read and change code correctly.
- **Malefica** proves what happened.

Each works on its own, and neither depends on the other.
Used together, each installs its own host hooks without disturbing the other's, and Hexward's evidence export lets Malefica include edits made through Hexward in its evidence.
Malefica also checks edits made through Hexward: a project declares Malefica's edit check as a pre-apply check, and Hexward runs it with every path a change set touches before the change is applied, so it can refuse the change.

## Documents

- [docs/vision.md](docs/vision.md): why Hexward exists and how we judge changes.
- [docs/overview.md](docs/overview.md): architecture, the capability list, and how Hexward compares with what exists.
- [The Book of Shadows](docs/experience.md): voice, personality, and the user experience on every surface.
- [docs/roadmap.md](docs/roadmap.md): milestones, the MVP and MLP lines, and benchmark gates.
- [Pacts](docs/decisions/): one record per design decision.
- [The Bestiary](docs/threat-model.md): the threats Hexward wards against, and what it does not.
- [docs/open-questions.md](docs/open-questions.md): what is still undecided and how each question gets answered.
- [docs/glossary.md](docs/glossary.md): every term, with its plain-language meaning.
- [docs/specs/](docs/specs/README.md), [docs/design/](docs/design/README.md), [docs/tasks.md](docs/tasks.md): the build spec.
- [CONTRIBUTING.md](CONTRIBUTING.md): how to take part.
- [SECURITY.md](SECURITY.md): how to report a vulnerability.
- [The Rede](CODE_OF_CONDUCT.md): how contributors treat each other.
- [AGENTS.md](AGENTS.md): how work is done in this repository, for agents and people: checks, traceability, and version control.
- [The brand guide](.assets/BRAND.md): Hexward's room, glyph, motif, and assets on the estate.

New here? Read the vision, then the overview, then The Book of Shadows.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

---

🌸 Hexward is part of [the estate](https://github.com/vixygrey), vixygrey's family of projects.
