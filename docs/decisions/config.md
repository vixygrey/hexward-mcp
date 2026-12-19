---
status: accepted
date: 2026-12-10
area: config
scope: repo
---

# Configuration

Every configuration file is TOML, parsed into typed structs and validated against generated schemas, over mixing YAML, TOML, and JSON.
Invalid configuration names its file, key, and reason, and nothing is partly applied.
The cost is that internal events and exports, which are JSON, use a second format.

## Decision

- Layers, lowest first: built-in defaults, user configuration (`<config dir>/hexward/config.toml`), project configuration (`hexward.toml`), project-local configuration (`.hexward/local.toml`), and `HEXWARD_*` environment variables.
- A higher layer overrides only the keys it sets, and `hexward config explain <key>` names the layer and file that supplied a value.
- Policy packs merge under the project configuration, in the order `extends` lists them.
- Committed layers can't loosen safety ([project-trust](project-trust.md)).

## Options considered

- **TOML only (chosen):** one format and one parser for every file.
- **YAML for rules:** its Rust crates were unmaintained or unsound.

## Consequences

- Configuration errors are reported before anything applies.

## History

- 2026-12-10: decided as ADR-0014; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0014-toml-only-config.md).
- 2026-12-19: moved from ADR-0014 to this topic file (#214).
