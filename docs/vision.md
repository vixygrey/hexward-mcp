<!-- markdownlint-disable MD013 -->

# Hexward Vision

**Every line warded.**

## Purpose

Hexward exists so that an AI coding agent works from what a repository actually contains, changes it safely, and follows the rules its developer set, whichever agent and model are driving.

> **Make every coding agent grounded and safe, without replacing the agent you already use.**

## Where Hexward sits

Model labs and large open-source projects build the agent itself: the loop, the model, the conversation, and the sandbox.
Their agents are tuned to their own models, free to use, and updated often.
Hexward does not compete with them.

Hexward is the layer underneath any of them.
It knows the structure of the code, remembers exactly what the agent has seen, refuses edits made against a stale view, applies project rules deterministically, and keeps a record of what happened.
Those are jobs a model cannot do for itself by getting smarter, because they are about the state of the machine, not the quality of the reasoning.

## Principles

- **Guarantees come from code, not the model.** A better model still cannot promise that an edit was checked against the file on disk, or that a rule ran. Hexward makes those guarantees, so it never calls a model, and every guarantee is written in Rust and tested.
- **Code is structured data.** An agent should look up a symbol the way a database looks up a row. Structural grounding removes one class of error (invented names and stale views); it does not fix logic errors, and we never claim it does.
- **Show the checks working.** When Hexward catches a stale edit, blocks a change with a rule, or withholds a secret, it tells the developer, so they can see what it prevented.
- **A voice, with a plain option.** Hexward speaks to developers in an occult voice: wards, sigils, tarot, and sabbats. The voice never hides information, and the `plain` voice turns it off.
- **Separate text for people and models.** Developers get readable, themed output. Models get terse, structured output with recovery hints. Neither gets the other's text.
- **Local by default.** Hexward runs on the developer's machine and sends nothing anywhere. The one exception is `hexward pack add <git URL>`, which asks the system `git` to fetch a pack the developer named. It cannot control what the host agent sends to its model, so it controls what it serves: secrets are tokenized and local-only files are withheld.
- **Measure, don't assume.** Every claim about saved tokens, fewer failed edits, or faster loops is checked by a benchmark that runs agents with and without Hexward. Features that don't measurably help get cut.
- **Small and complete beats large and partial.** Hexward is useful from its first milestone and stays small enough for one person to understand.

## What Hexward Is Not

- Not an agent, a chat interface, or a model router. It never calls a model.
- Not a sandbox. Command isolation belongs to the host agent.
- Not a memory or skills system. Hosts provide those.
- Not a provenance or compliance-evidence system. [Malefica](https://github.com/vixygrey/malefica-mcp) proves what happened; Hexward helps it happen correctly and reports what it did ([ADR-0034](decisions/0034-malefica-boundary-and-pre-apply-checks.md)).
- Not a cloud service. There is nothing to sign up for.

## How We Judge Our Work

A change belongs in Hexward if it makes agents measurably better on at least one of these axes, and any cost on another axis is stated and accepted on purpose:

- **Grounded:** fewer invented names, fewer edits against stale content.
- **Safe:** fewer rule violations, secrets, or protected files reaching places they shouldn't.
- **Lean:** fewer tokens, fewer round trips, faster verification.
- **Clear:** the developer can see and understand what the agent did.
- **Kept open:** developers choose to keep Hexward's output and views in front of them, and nothing in them costs time.

## The Outcome We Want

A developer casts the circle with `hexward init`, keeps using the agent they like, and notices that it stops inventing functions, stops overwriting their edits, gets caught by the rules they wrote, and leaves behind a clear record of what it did.
They keep `hexward watch` open in a side pane to see what the agent is doing as it happens.
