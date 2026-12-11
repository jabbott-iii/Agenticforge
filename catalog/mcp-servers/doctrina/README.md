# `doctrina`

The `doctrina` MCP server lets an AI coding agent list, read, and search the rules and skills of
[Doctrina](https://github.com/jabbott-iii/Doctrina) that this Agenticforge binary carries, at
the commit that `agenticforge --version` names. An agent can look up a rule or a skill this way
without it being installed in the project. Agenticforge carries the server as a module, and
`agenticforge mcp doctrina` runs it. `agenticforge add 39` adds it to the MCP configuration of
each client the project uses.

The tools cover Doctrina's rules and skills only. Agenticforge's own agents and MCP servers, this
one included, are left out; `agenticforge list` shows them.

## Tools

| Tool | Arguments | Result |
| --- | --- | --- |
| `list_entries` | optional `kind`: `"rule"` or `"skill"` | each rule and skill, or each one of that kind, on a line of its own: its number, kind, name, and summary |
| `get_entry` | `number` or `name`, not both | the entry's whole text: a rule's Markdown file, or a skill's `SKILL.md`, front matter included. A skill with more files gives each one after a line `==> <path> <==`, `SKILL.md` first |
| `search` | `query`: 1 to 1,000 characters | each rule and skill whose name or text contains the query within one line, ignoring case, given as `list_entries` gives it, then up to 5 of its matching lines, each with its file and line number, and a count of the rest. A line longer than 200 characters is cut and ends with `…` |

`list_entries` and `search` write each entry as `<number> <kind> <name>: <summary>`, with its
whole summary, such as `19 rule rust: how to write Rust as a senior engineer, covering type
design, …` for the rule `rust`, whose summary goes on. `search` writes each matching line below
it as `  <file>:<line number>: <line>`.

Each tool refuses an argument it doesn't know, and a value of the wrong type, with an error that
says what it needs. `get_entry` also refuses a number or a name that isn't one rule or skill,
such as a retired number or the number of a module, and a name that a rule and a skill share.

## What it may touch

Each tool only reads, as every tool of an Agenticforge MCP server does: none writes a file or
opens a network connection. They read only the catalog compiled into the binary, never a file on
disk.
