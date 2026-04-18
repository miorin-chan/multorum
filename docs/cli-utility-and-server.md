---
updates:
  - mcp-surface
  - cli-initialization-and-perspectives
  - cli-worker-local-and-query
  - cli-orchestrator-worker-commands
---

# CLI Utility and Server

See also: [Docs Index](index.md), [CLI Worker-Local and Query](cli-worker-local-and-query.md).

## Utility

- `multorum util methodology orchestrator` — Print the high-level orchestrator methodology as Markdown. This command is self-contained and does not require a managed repository.
- `multorum util methodology worker` — Print the high-level worker methodology as Markdown. This command is self-contained and does not require a managed repository.
- `multorum util completion <shell>` — Emit shell completions to stdout. Supported shells: `bash`, `zsh`, `fish`, `elvish`, `powershell`.

After running the command, source the output in your shell profile to enable tab completion.

```bash
# bash
command -v multorum &>/dev/null && source <(multorum util completion bash)

# zsh
autoload -U compinit
compinit
command -v multorum &>/dev/null && source <(multorum util completion zsh)

# fish
command -v multorum &>/dev/null && multorum util completion fish | source

# elvish
command -v multorum &>/dev/null && source <(multorum util completion elvish)

# powershell
multorum util completion powershell | Out-String | Invoke-Expression
```

## MCP Server

- `multorum serve orchestrator` — Start the orchestrator MCP server on stdio. Defaults to the process working directory; the client may call `set_working_directory` to rebind.
- `multorum serve worker` — Start the worker MCP server on stdio. Defaults to the process working directory; the client may call `set_working_directory` to rebind.
