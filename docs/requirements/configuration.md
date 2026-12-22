---
area: configuration
paths: [crates/hexward-config/**]
anchored: true
---

# Configuration

## Purpose

As a Developer, I want one predictable configuration system, so that I always know which setting applies.

**Capabilities:** F14

**Milestone:** M0

## Requirements

- **CONFIG-1:** THE Config_Loader MUST read only TOML, in the layers built-in defaults, user config, `hexward.toml`, `.hexward/local.toml`, and `HEXWARD_*` environment variables, lowest to highest ([config](../decisions/config.md)).
  Check: the test for Property 20.
- **CONFIG-2:** THE Config_Loader MUST apply precedence per key.
  Check: the test for Property 20.
- **CONFIG-3:** WHEN the Developer runs `hexward config explain <key>`, THE Config_Loader MUST report the value and the layer and file that supplied it.
  Check: the test for Property 20.
- **CONFIG-4:** IF any configuration file fails to parse or validate against its schema, THEN THE Config_Loader MUST report the file, the key, and the reason, and MUST NOT apply any part of the configuration.
  Check: the test for Property 20.
- **CONFIG-5:** WHEN configuration files change while the Daemon runs, THE Daemon MUST reload them and apply the result only if it is valid.
  Check: review of task 8.1.
- **CONFIG-6:** THE Config_Loader MUST let committed project configuration and policy packs tighten but never loosen a safety key (hook policy and fallbacks, approval settings, unattended pre-authorizations, and privacy settings) below the value from defaults and user configuration, and MUST report each ignored loosening value in `hexward config explain` and `hexward doctor` ([project-trust](../decisions/project-trust.md)).
  Check: the test for Property 48.
- **CONFIG-7:** WHEN a safety key changes other than through an approved change set, THE Daemon MUST announce the change to the Developer through the event stream and, from M2, record it in the logbook ([protected-paths](../decisions/protected-paths.md)).
  Check: review of tasks 8.1 and 18.1.

## Non-goals

- Configuration formats other than TOML.
- Configuration fetched from a server; packs are files the Developer adds (PACK-4).

## Related decisions

- [config](../decisions/config.md)
- [project-trust](../decisions/project-trust.md)
- [protected-paths](../decisions/protected-paths.md)

## History

- 2026-12-19: first recorded (#214).
