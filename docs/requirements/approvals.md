---
area: approvals
paths: [crates/hexward-approvals/**]
anchored: true
---

# Approvals

## Purpose

As a Developer, I want sensitive changes to wait for me wherever I am, and never to go through when I'm not there.

**Capabilities:** F22

**Milestone:** M1

## Requirements

- **APPROVE-1:** When a change set requires approval, the Approval_Gate MUST request it through MCP elicitation if the client supports it, and otherwise notify through `hexward watch` (M4), a desktop notification where available, and the edit result.
  Check: review of task 13.1.
- **APPROVE-2:** The Approval_Gate MUST present the operation, paths, the rules that required approval, and a diff or review summary (M3).
  Check: review of tasks 13.1 and 22.1.
- **APPROVE-3:** While an approval is pending, the Approval_Gate MUST hold the change set unapplied for up to the configured wait (default 30 seconds, below common host tool timeouts) and then return a pending result with an approval id.
  Check: the test for Property 30.
- **APPROVE-4:** When the Developer runs `hexward approve <id>` or `hexward deny <id>`, the Approval_Gate MUST record the decision, and when the agent resubmits with that id, the Pipeline MUST apply or reject the change set accordingly.
  Check: the test for Property 30.
- **APPROVE-5:** If no Developer can answer (no interactive client and `approvals.unattended = "deny"`, the default), the Approval_Gate MUST deny the change set.
  Check: the test for Property 30.
- **APPROVE-6:** If configuration pre-authorizes an operation class for unattended runs, the Approval_Gate MUST approve that class without asking and record it.
  Check: the test for Property 30.
- **APPROVE-7:** The Approval_Gate MUST record every request and decision in the logbook (M2).
  Check: the test for Property 30.
- **APPROVE-8:** The Approval_Gate MUST accept a decision only from an MCP elicitation answered in the host's interface, an interactive `hexward watch`, or `hexward approve` or `hexward deny` run with a controlling terminal after the Developer types the request's confirmation code ([decision-channel](../decisions/decision-channel.md)).
  Check: the test for Property 46.
- **APPROVE-9:** The Approval_Gate MUST show the confirmation code only on developer-facing channels and MUST NOT include it in any model-facing result, the logbook, the evidence export, or events sent to non-interactive clients; a decision arriving any other way MUST be rejected and logged.
  Check: the test for Property 46.
- **APPROVE-10:** The Approval_Gate MUST expire a pending approval after the configured lifetime (default 15 minutes), after which a resubmission with its id is rejected as expired.
  Check: the test for Property 30.

## Non-goals

- Scripted approvals; unattended runs use pre-authorized operation classes.

## Related decisions

- [decision-channel](../decisions/decision-channel.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, and APPROVE-5 and APPROVE-6 open in the EARS form, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/approvals.md).
