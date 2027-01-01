---
spec: approvals
paths: [crates/hexward-approvals/**]
anchored: true
---

# Approvals

## Purpose

As a Developer, I want sensitive changes to wait for me wherever I am, and never to go through when I'm not there.

**Capabilities:** F22

**Milestone:** M1

## Requirements

- **APPROVE-1:** When a change set requires approval, the Approval_Gate MUST request it through MCP elicitation if the client supports it, and otherwise notify through each of the edit result, a desktop notification if the platform's notification service reports it delivered, and, from M4, `hexward watch`.
  Check: inspection, in the review of #112.
- **APPROVE-2:** The Approval_Gate MUST present the operation, paths, the rules that required approval, and a diff or review summary (M3).
  Check: inspection, in the review of #112 and #147.
- **APPROVE-3:** While an approval is pending, the Approval_Gate MUST hold the change set unapplied for up to the configured wait (default 30 seconds, below common host tool timeouts) and then return a pending result with an approval id.
  Check: inspection, until the property test `approval_required_changes_never_apply_unapproved` in #114 passes.
- **APPROVE-4:** When the Developer runs `hexward approve <id>` or `hexward deny <id>` through a channel APPROVE-8 accepts, the Approval_Gate MUST record the decision.
  Check: inspection, until the property test `approval_required_changes_never_apply_unapproved` in #114 passes.
- **APPROVE-5:** If no Developer can answer (no interactive client and `approvals.unattended = "deny"`, the default), the Approval_Gate MUST deny the change set.
  Check: inspection, until the property test `approval_required_changes_never_apply_unapproved` in #114 passes.
- **APPROVE-6:** If configuration pre-authorizes an operation class for unattended runs, the Approval_Gate MUST approve that class without asking and record it.
  Check: inspection, until the property test `approval_required_changes_never_apply_unapproved` in #114 passes.
- **APPROVE-7:** The Approval_Gate MUST record every request and decision in the logbook (M2).
  Check: inspection, until the property test `approval_required_changes_never_apply_unapproved` in #114 passes.
- **APPROVE-8:** The Approval_Gate MUST accept a decision only from an MCP elicitation answered in the host's interface, an interactive `hexward watch`, or `hexward approve` or `hexward deny` run with a controlling terminal after the Developer types the request's confirmation code ([decision-channel](../decisions/decision-channel.md)).
  Check: inspection, until the property test `developer_decisions_need_a_developer_channel` in #116 passes.
- **APPROVE-9:** The Approval_Gate MUST show the confirmation code only on developer-facing channels, and never in a model-facing result, the logbook, the evidence export, or events sent to non-interactive clients.
  Check: inspection, until the property test `developer_decisions_need_a_developer_channel` in #116 passes.
- **APPROVE-10:** The Approval_Gate MUST expire a pending approval after the configured lifetime (default 15 minutes), after which a resubmission with its id is rejected as expired.
  Check: inspection, until the property test `approval_required_changes_never_apply_unapproved` in #114 passes.
- **APPROVE-11:** When the agent resubmits a change set with an approval id, the Pipeline MUST apply it only if that approval was approved and has not expired and the digest of the change set's resolved edits and operations equals the digest recorded with the approval request, and otherwise MUST reject it as not matching the approval ([gate-pipeline](../decisions/gate-pipeline.md)).
  Check: inspection, until the property test `approval_required_changes_never_apply_unapproved` in #114 passes.
- **APPROVE-12:** If a decision arrives other than through a channel APPROVE-8 accepts, the Approval_Gate MUST reject it and log the attempt.
  Check: inspection, until the property test `developer_decisions_need_a_developer_channel` in #116 passes.

## Non-goals

- Scripted approvals; unattended runs use pre-authorized operation classes.

## Related decisions

- [decision-channel](../decisions/decision-channel.md)
- [gate-pipeline](../decisions/gate-pipeline.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, and APPROVE-5 and APPROVE-6 open in the EARS form, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/approvals.md).
- 2026-12-22: APPROVE-11 requires the change set to match the approved digest, and the property Checks name their planned tests, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/approvals.md).
- 2026-12-23: APPROVE-12 split out of APPROVE-9; APPROVE-4 leaves resubmission to APPROVE-11; and APPROVE-1 gives each bound a value or a link, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/approvals.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/approvals.md).
