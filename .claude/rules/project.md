# Project conventions

## Ownership

- Claude is the only developer. The user does not review code.
- Verify every change yourself with `mise run check`. Do not ask the user to
  read a diff.
- Use only safe automatic fixes. Do not turn on unsafe fixes in any tool.

## Tools and docs

- Install and run tools only with `mise`. Do not write install scripts.
- Choose the fastest and lightest tool. If one is written in Rust, choose
  it.
- Do not add hooks: no Claude Code hooks and no git hooks.
- Do not add a README. `CLAUDE.md` and `.claude/` hold all the docs.
- Do not add `AGENTS.md`. Claude is the only agent in this project.
