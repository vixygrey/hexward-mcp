---
area: leases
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
  Check: the test for Property 40.
- **LEASE-2:** The Lease_Manager MUST expire a lease after its time to live (default 10 minutes), extended automatically by the holder's activity on the leased items.
  Check: the test for Property 40.
- **LEASE-3:** If `leases.mode = "enforced"`, the Pipeline MUST reject a change set touching items leased by another session and name the holder.
  Check: the test for Property 40.
- **LEASE-4:** If `leases.mode = "advisory"` (the default), the Pipeline MUST apply the change set and include a notice naming the other holder.
  Check: review of task 26.2.
- **LEASE-5:** When a session edits a file without holding a lease and no one else holds one, the Lease_Manager MUST grant it an implicit lease on the touched symbols.
  Check: review of task 26.1.
- **LEASE-6:** When a session ends, the Lease_Manager MUST release its leases.
  Check: the test for Property 40.

## Non-goals

- Locking files against the Developer or tools outside Hexward.

## Related decisions

- [daemon](../decisions/daemon.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, and LEASE-3 and LEASE-4 open in the EARS form, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/leases.md).
