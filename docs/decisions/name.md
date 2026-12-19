---
status: accepted
date: 2026-12-11
area: identity
scope: repo
---

# Name

The project, binary, library, and crates are named Hexward, and every identifier follows the name, over keeping Compass.
The workspace can publish under its own names, and searches find the project.
The cost was a rename before release, far cheaper than one after.

## Decision

- The binary and command are `hexward`; the crates are `hexward` and `hexward-*`.
- Project configuration is `hexward.toml`, state `.hexward/`, user configuration `<config dir>/hexward/`, and environment variables `HEXWARD_*`.
- The name reads two ways: a ward against harm, and the hex anchor every served line carries.
- The repository is `hexward-mcp`, and GitHub redirects the old names.

## Options considered

- **Hexward (chosen):** free on crates.io, and its own.
- **Compass:** taken on crates.io, and lost in searches beside MongoDB Compass and the Compass CSS framework.

## Consequences

- Names fixed at release, such as the configuration file and export schema, carry the final name.

## History

- 2026-12-11: decided as ADR-0018; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0018-hexward-name.md).
- 2026-12-19: moved from ADR-0018 to this topic file (#214).
