# rust-agent

## Setup

Run `./bin/mise install`. Toolchain work (install, update mise, add a tool)
follows the `toolchain` skill.

## Done means checked

- Work is done only when `mise run check` passes.
- If it fails, run `mise run fix`, then `mise run check` again.
- The sandbox blocks `mise run fix` from writing protected files. Fix those
  files and all other remaining problems with the `Edit` tool, from the
  tool's message.
- After each fix, run only the failing `mise run check:<name>` again.
- If a check can pass only by disabling a rule, adding an ignore or
  suppression, or skipping it, stop and ask the user to decide.
- Edit check configs (`mise.toml`, tool config files, `.claude/settings.json`)
  only with the Edit tool, never with shell commands.
