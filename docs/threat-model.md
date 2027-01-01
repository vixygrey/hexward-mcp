---
reviewed: 2026-12-25
---

# The Bestiary

*The Hexward threat model.*

This document states what Hexward protects, against whom, and what it explicitly does not protect.
Each threat has a plain ID and a creature's name, the requirements that counter it, the ward they make up, and how strong that ward is; the plain description of the threat always sits beside the name.
A threat's type is safety when an agent that is wrong or confused could cause it, security when it evades a protection or needs a hostile or steered actor, and privacy when local-only data could reach the model.
It is reviewed at every milestone's exit criterion in the [roadmap](roadmap.md), and `reviewed` records the last review.

## Assets

- The developer's working tree, including uncommitted work.
- Secrets and sensitive data in the repository.
- Files designated `privacy.local`.
- The integrity of project rules and the logbook.

## Adversaries and trust boundaries

The adversaries are an agent that is wrong, confused, or steered, hostile repository content, and other local processes.

- **Developer:** trusted. Their configuration, approvals, and edits are authoritative.
- **Agent (the host's model):** partially trusted. It can be wrong, confused, or steered by malicious content in its context.
- **Repository content:** untrusted as instructions. Code, comments, and docs may contain prompt-injection text.
- **Host agent process:** trusted to call Hexward's hooks when configured, and responsible for its own sandbox and network.
- **Other hook tools and pre-apply checks** (for example Malefica): trusted peers on the same host. Hexward never edits their hook entries, and they are expected not to edit Hexward's. A pre-apply check can refuse any change set, so a broken check blocks Hexward's edits until it is fixed or removed ([malefica-boundary](decisions/malefica-boundary.md)).
- **Other local processes:** outside Hexward's control.

## Threats

| ID | Name | Threat | Type | Countered by | Ward | Strength |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| THREAT-1 | The Revenant | Agent edits a file based on a stale view and overwrites the developer's work | safety | ANCHOR-3, ANCHOR-4, ANCHOR-5, ANCHOR-6, ANCHOR-9, FRESH-7 | Anchors validated against disk, stale rejection, served-line remapping ([line-anchors](decisions/line-anchors.md)) | Strong |
| THREAT-2 | The Sundered | Multi-file change half-applies, including after a crash or power loss | safety | CHANGE-2, CHANGE-7, PIPE-3, PIPE-4, PIPE-5, PIPE-7, PIPE-8 | Change sets with a single apply step ([gate-pipeline](decisions/gate-pipeline.md)) and an apply journal replayed on start ([undo](decisions/undo.md)) | Strong; a file someone changed after the crash is reported, never overwritten |
| THREAT-3 | The Blind Hand | Agent edits code it never looked at | safety | ANCHOR-2, ANCHOR-3, CHANGE-4 | Unserved lines cannot be edited; deletes require a file token | Strong |
| THREAT-4 | The Oathbreaker | Agent violates a project rule through Hexward's edit tool | security | PIPE-1, RULES-3, RULES-5 | Deterministic rules before the apply step | Strong |
| THREAT-5 | The Changeling | Agent bypasses Hexward with the host's native edit or write tool, including by creating new files | security | HOOK-2, HOOK-4, HOOK-6 | Host hooks deny native writes to any repository path ([native-writes](decisions/native-writes.md)) | Strong on full-support hosts, partial or none elsewhere |
| THREAT-6 | The Poltergeist | Agent writes files through shell commands (`sed -i`, redirection) | security | HOOK-3, RULES-2 | Command rules through the hook | Weak: pattern matching can be evaded; the host sandbox is the real boundary |
| THREAT-7 | The Hellhound | Agent runs a destructive shell command | safety | HOOK-3, RULES-2 | Command rules through the hook | Weak: pattern matching can be evaded; the host sandbox is the real boundary |
| THREAT-8 | The Whisperer | Secrets reach the model through Hexward's output | security | SECRET-1, SECRET-3, SECRET-6, SECRET-9, LOG-3, EVIDENCE-5 | Reversible tokenization ([secret-tokens](decisions/secret-tokens.md)) | Best-effort detection |
| THREAT-9 | The Peeping Shade | Local-only files reach the model | privacy | LOCAL-1, LOCAL-2, LOCAL-3, LOCAL-4, LOCAL-6 | Never served by Hexward; native reads denied by hooks, also when the daemon is unreachable ([native-writes](decisions/native-writes.md)) | Strong through Hexward and native read tools on full-support hosts; weak against shell reads such as `cat` |
| THREAT-10 | The Augur | Served hashes let someone confirm guesses about a secret | security | ANCHOR-8, LOG-8 | Keyed hashes for every served anchor, file token, and logbook hash, with the key outside the repository ([line-anchors](decisions/line-anchors.md)) | Strong for transcripts and logs; none against a process that can read the key; the evidence export carries git blob ids, which do not have this protection ([logbook](decisions/logbook.md)) |
| THREAT-11 | The Doppelgänger | A secret token resolves to the wrong secret after a reconnect | security | SECRET-1, SECRET-5, SECRET-10 | Tokens carry a vault tag; unknown tags and numbers are rejected ([secret-tokens](decisions/secret-tokens.md)) | Strong |
| THREAT-12 | The Forger | Agent approves its own change or decides an undo conflict | security | APPROVE-8, APPROVE-9, APPROVE-12, UNDO-7 | Decisions only through elicitation, scry, or an interactive terminal with a confirmation code the model never sees ([decision-channel](decisions/decision-channel.md)) | Strong unless the agent can read the developer's screen or notifications |
| THREAT-13 | The Ward-Eater | Agent weakens its own rules by editing configuration or hook settings | security | RULES-8, RULES-9, HOOK-11, CONFIG-7 | Protected paths require approval through Hexward and are denied to native tools ([protected-paths](decisions/protected-paths.md)) | Strong through Hexward and native tools; shell writes are only announced and logged |
| THREAT-14 | The Cursed Gift | A cloned repository runs commands or loosens protections through its committed configuration | security | VERIFY-9, VERIFY-10, CONFIG-6 | Declared commands run only after `hexward trust`; committed layers cannot loosen safety keys ([project-trust](decisions/project-trust.md)) | Strong |
| THREAT-15 | The Siren | Prompt injection in repository content steers the agent into a harmful change | security | RULES-3, RULES-5, APPROVE-1, APPROVE-8 | Rules, approvals, and review apply regardless of why the agent proposed the change | Moderate: Hexward constrains actions, not intent |
| THREAT-16 | The Grave-Robber | Undo overwrites the developer's later edits | safety | UNDO-3, UNDO-7, UNDO-8 | Hash check and confirmation before restore ([undo](decisions/undo.md)) | Strong |
| THREAT-17 | The Palimpsest | Logbook is altered or truncated to hide an action | security | LOG-2, LOG-4, LOG-6, LOG-7, EVIDENCE-2 | Hash chain in its own store; chain heads recorded outside the repository; chain hashes carried in the evidence export ([logbook](decisions/logbook.md)) | Tamper-evident up to the last recorded head, not tamper-proof; anchoring outside the machine is the job of a provenance tool |
| THREAT-18 | The Stranger at the Door | Another local process talks to the daemon | security | DAEMON-5, DAEMON-12, DAEMON-13, POLISH-3 | IPC endpoint permissions restricted to the user; every connection's user checked against the daemon's own | Moderate: a process running as the developer is let in |

## Out of scope

- Isolating commands the agent runs (the host's sandbox).
- What the host sends to its model by means other than Hexward and its hooks.
- A compromised developer account or machine.
- Secrets that detection does not recognize; use `privacy.local` for anything that must never be served.
- Proving that verification ran or binding results to commits: that is the job of a provenance tool such as Malefica ([malefica-boundary](decisions/malefica-boundary.md)).
- Verification commands and pre-apply checks the developer has trusted ([project-trust](decisions/project-trust.md), [malefica-boundary](decisions/malefica-boundary.md)): they run with the developer's privileges, exactly as if the developer ran them. A pre-apply check runs before Hexward's apply step, and Hexward cannot stop it from writing files.
- An agent with an unsandboxed shell: it can read and write anything the developer can, including Hexward's configuration and key. Hexward announces configuration changes it did not make, but only the host's sandbox can prevent them.

## History

- 2026-12-25: first recorded, with plain IDs and the requirements that counter each threat (#238).
- 2026-12-27: THREAT-18's peer credential check cites DAEMON-12, and its strength says what it still lets in (#239); [the old text](https://github.com/vixygrey/hexward-mcp/blob/2a55297def80865e65f6ad571b0969c1e2fe9a1a/docs/threat-model.md).
- 2027-01-01: THREAT-2, THREAT-4, and the trust boundary call the step at which files change the apply step, not the commit point, because the glossary gives it one name (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/threat-model.md).
