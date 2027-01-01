---
spec: leases
paths: [crates/hexward-leases/**]
anchored: false
---

# Leases

## Purpose

As a Developer running several agents, I want them to avoid trampling each other's work.

**Capabilities:** F31

**Milestone:** M4

## Requirements

- **LEASE-1:** When a session calls `lease` with files or symbols, the Lease_Manager MUST grant the lease if no other session holds a conflicting one, and otherwise report the holder.
  Test: `leases_never_conflict_in_enforced_mode`
- **LEASE-2:** The Lease_Manager MUST expire a lease after its time to live (default 10 minutes), extended automatically by the holder's activity on the leased items.
  Test: `leases_never_conflict_in_enforced_mode`
- **LEASE-3:** If `leases.mode = "enforced"`, the Pipeline MUST reject a change set touching items leased by another session and name the holder.
  Test: `leases_never_conflict_in_enforced_mode`
- **LEASE-4:** If `leases.mode = "advisory"` (the default), the Pipeline MUST apply the change set and include a notice naming the other holder.
  Check: inspection, in the review of #156.
- **LEASE-5:** When a session edits a file without holding a lease and no one else holds one, the Lease_Manager MUST grant it an implicit lease on the touched symbols.
  Check: inspection, in the review of #155.
- **LEASE-6:** When a session ends, the Lease_Manager MUST release its leases.
  Test: `leases_never_conflict_in_enforced_mode`

## Non-goals

- Locking files against the Developer or tools outside Hexward.

## Related decisions

- [daemon](../decisions/daemon.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, and LEASE-3 and LEASE-4 open in the EARS form, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/leases.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/leases.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/leases.md).
