---
spec: configuration
paths: [crates/hexward-config/**]
anchored: true
---

# Configuration

## Purpose

As a Developer, I want one predictable configuration system, so that I always know which setting applies.

**Capabilities:** F14

**Milestone:** M0

## Requirements

- **CONFIG-1:** The Config_Loader MUST read only TOML, in the layers built-in defaults, user config, `hexward.toml`, `.hexward/local.toml`, and `HEXWARD_*` environment variables, lowest to highest ([config](../decisions/config.md)).
  Check: inspection, until the property test `configuration_precedence_per_key` in #91 passes.
- **CONFIG-2:** The Config_Loader MUST apply precedence per key.
  Check: inspection, until the property test `configuration_precedence_per_key` in #91 passes.
- **CONFIG-3:** When the Developer runs `hexward config explain <key>`, the Config_Loader MUST report the value and the layer and file that supplied it.
  Check: inspection, until the property test `configuration_precedence_per_key` in #91 passes.
- **CONFIG-4:** If any configuration file fails to parse or validate against its schema, the Config_Loader MUST report the file, the key, and the reason, and MUST NOT apply any part of the configuration.
  Check: inspection, until the property test `configuration_precedence_per_key` in #91 passes.
- **CONFIG-5:** When configuration files change while the Daemon runs, the Daemon MUST reload them and apply the result only if it is valid.
  Check: inspection, in the review of #85.
- **CONFIG-6:** The Config_Loader MUST let committed project configuration and policy packs tighten but never loosen a safety key (hook policy and fallbacks, approval settings, unattended pre-authorizations, and privacy settings) below the value from defaults and user configuration ([project-trust](../decisions/project-trust.md)).
  Check: inspection, until the property test `untrusted_configuration_neither_runs_commands_nor_loosens_safety` in #107 passes.
- **CONFIG-7:** When a safety key changes other than through an approved change set, the Daemon MUST announce the change to the Developer through the event stream and, from M2, record it in the logbook ([protected-paths](../decisions/protected-paths.md)).
  Check: inspection, in the review of #85 and #133.
- **CONFIG-8:** When the Config_Loader ignores a loosening value under CONFIG-6, the Config_Loader MUST report the key, the layer, and the value in `hexward config explain` and `hexward doctor` ([project-trust](../decisions/project-trust.md)).
  Check: inspection, until the property test `untrusted_configuration_neither_runs_commands_nor_loosens_safety` in #107 passes.

## Non-goals

- Configuration formats other than TOML.
- Configuration fetched from a server; packs are files the Developer adds (PACK-4).

## Related decisions

- [config](../decisions/config.md)
- [project-trust](../decisions/project-trust.md)
- [protected-paths](../decisions/protected-paths.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/configuration.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/configuration.md).
- 2026-12-23: CONFIG-8 split out of CONFIG-6, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/configuration.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/configuration.md).
