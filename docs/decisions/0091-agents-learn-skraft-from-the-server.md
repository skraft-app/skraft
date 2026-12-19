# Agents learn Skraft from its MCP server: a skill and the guide's pages built in

- Status: accepted (2026-12-19)
- Design: [Agent skills](../control-protocol.md#agent-skills)

## Context

An agent modelling through `skraft --mcp` had the methods' schemas and a paragraph of
instructions with one example, a cuboid. Given a table, a stool, a fillet and a bookshelf with
nothing else, it succeeded in ~72 calls, three parts redone: it guessed the tools' ids, learnt
each tool's typing from its status line, and lost most calls to the protocol itself — world
points taken as the pixel's inference (a corner snapped onto an axis, a point in the air put on
the ground) and inputs given while the kernel computed, lost (2026-12-19). SolidCraft, the
project Skraft's protocol comes from, ships agent skills by task (modelling, editing, checking)
in its repository, built into its MCP server (`skill_reference`), their worked examples run in
its CI.

## Decision

1. **What the protocol did wrong is fixed in the protocol**, not explained: a pointer's `at` is
   exact unless it `snap`s, and a `tool.input` call's inputs wait for the kernel between them
   ([Tool input](../control-protocol.md#tool-input-and-the-view)).
2. **What the code knows comes from the code**: `tool.list` (ids, names, guide pages),
   `tool.state`'s status (the next step, what to type), its options' keys.
3. **A tool's gesture is its guide page**, served by the server (`guide_read`): the guide
   already describes every tool, its keys and options, kept up to date with them by its tests.
4. **What no code nor page says** — the way to work, the checks, the traps — is one skill by
   task (`skills/skraft-modeling`), short, read by the server (`skill_read`), its worked example
   played by a test and every tool it names checked.
5. **Built into the server**, as SolidCraft's: an installed app serves those of its version, to
   any MCP client, without files to copy.

## Alternatives

- **A sheet per tool written for agents** (its inputs, its typing): a second description of 31
  tools beside the guide, drifting from it — the hardest to keep true. Refused.
- **Methods of a higher level** (`place_cuboid(dims, at)`): simple for an agent, but beside the
  tools a user drives, their inferences, previews and undo; the protocol drives the tools
  ([0020](0020-control-protocol-one-method-set.md)). Refused.
- **Skills to install by hand** (`~/.claude/skills/`): Claude Code only, and a copy that ages
  with the app updated. Kept as a second way (`skills/README.md`), not the first.
- **MCP prompts and resources**: unevenly supported by the clients; tools reach every one.

## Consequences

- An agent's second run on the same objects: 33 calls, one pick corrected (2026-12-19).
- A skill naming a tool or a method that goes, or an example that no longer builds, fails a
  test; a change of a tool's gesture updates its guide page, as before.
- The desktop binary grows by the guide's text (~0.5 MB); the web's does not.
