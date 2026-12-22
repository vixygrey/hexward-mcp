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

- **LEASE-1:** WHEN a session calls `lease` with files or symbols, THE Lease_Manager MUST grant the lease if no other session holds a conflicting one, and otherwise report the holder.
  Check: the test for Property 40.
- **LEASE-2:** THE Lease_Manager MUST expire a lease after its time to live (default 10 minutes), extended automatically by the holder's activity on the leased items.
  Check: the test for Property 40.
- **LEASE-3:** WHERE `leases.mode = "enforced"`, THE Pipeline MUST reject a change set touching items leased by another session and name the holder.
  Check: the test for Property 40.
- **LEASE-4:** WHERE `leases.mode = "advisory"` (the default), THE Pipeline MUST apply the change set and include a notice naming the other holder.
  Check: review of task 26.2.
- **LEASE-5:** WHEN a session edits a file without holding a lease and no one else holds one, THE Lease_Manager MUST grant it an implicit lease on the touched symbols.
  Check: review of task 26.1.
- **LEASE-6:** WHEN a session ends, THE Lease_Manager MUST release its leases.
  Check: the test for Property 40.

## Non-goals

- Locking files against the Developer or tools outside Hexward.

## Related decisions

- [daemon](../decisions/daemon.md)

## History

- 2026-12-19: first recorded (#214).
