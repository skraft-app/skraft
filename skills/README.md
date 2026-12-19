# Skills for agents that model in Skraft

Skills for an AI agent that models through Skraft's MCP server (`skraft --mcp`,
[docs/control-protocol.md](../docs/control-protocol.md#agent-skills)). Each folder is one skill
in the [Agent Skills](https://agentskills.io) format: a `SKILL.md` whose name and description
tell the agent when to load it.

They are built into the server: its `skill_read` tool reads them, and its instructions point
an agent to them first, so an agent connected to Skraft needs nothing installed. The skills for
working on Skraft's code are another set, in `.claude/skills/` (`sk-*`).

| Skill | Loads when the agent |
|---|---|
| [`skraft-modeling`](skraft-modeling/SKILL.md) | models, changes or checks parts through the server |

## Install by hand

For Claude Code, in every project (an agent driving the control protocol without the server,
or wanting the skill before connecting):

```sh
git clone --depth 1 https://github.com/skraft-app/skraft
cp -r skraft/skills/skraft-modeling ~/.claude/skills/
```

Copy it again after updating Skraft: the server's own copy is always its version's.

## Maintaining

- The worked example of `skraft-modeling` is played headless and its bounds checked
  (`the_modelling_skill_s_example_builds_as_written`, `apps/skraft-mcp/src/backend.rs`).
- Every tool and tool id a skill names exists (`the_skills_name_only_real_tools`,
  `apps/skraft-mcp/src/docs.rs`).
- A change of a behaviour a skill describes updates it in the same branch.
