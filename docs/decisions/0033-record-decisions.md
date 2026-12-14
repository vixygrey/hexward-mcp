<!-- markdownlint-disable MD013 -->

# ADR-0033: Hexward records its design decisions as numbered ADRs

**Status:** Accepted
**Date:** 2026-12-14, in UTC
**Refs:** [issue #189](https://github.com/vixygrey/hexward-mcp/issues/189), Quickening [ADR-0001](https://github.com/vixygrey/quickening/blob/main/docs/decisions/0001-record-decisions.md)

## Context

Hexward has recorded its design decisions as numbered ADRs from the start, 32 of them before this one, but no record said so, and there was no template for a new one.
Every room in the estate keeps its decisions the same way, starting from the record and template Quickening writes.

## Decision

- Every design decision is written down as a numbered record in `docs/decisions/`, starting from [0000-template.md](0000-template.md): Status, Date in UTC, Refs, then Context, Decision, Consequences, and Alternatives considered.
- Records written before this one keep their form; they have no Date line.
- An accepted record's substance never changes. A new record supersedes it, and the old one's status says `Superseded by ADR-NNNN`; a record that changes only part of another amends it, and both status lines say so, as ADR-0031 and ADR-0032 do.
- The [index](README.md) lists every record with its current status. The specs cite records by their plain id, for example "ADR-0002".

## Consequences

Agents and people can find why Hexward works the way it does before changing it, and every room's records read the same way.
Writing a record takes time, and a decision that skips one is invisible to the next contributor.

## Alternatives considered

- **No record of the practice:** Hexward already follows it, but a new contributor learns it only by reading the other records.
- **Renumber the template into the existing sequence:** `0000` keeps it first in the folder and out of the numbering, as in every other room.
