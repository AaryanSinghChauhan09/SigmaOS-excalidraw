# SigmaOS-excalidraw

Excalidraw .excalidraw JSON file parser and validator in Rust for SigmaOS.

## Testing

```bash
cargo test
```

## License

GPL-3.0-or-later


## Commands

```sh
usage: sigmaos-excalidraw <command> <file.excalidraw>
commands:
  validate <file>   validate file structure and elements
  stats <file>      element counts by type
  export <file>     print normalized JSON
```

Run `sigmaos-excalidraw --help` (or with no arguments) for usage.

## See Also

Related SigmaOS **tools** repositories:

- [SigmaOS-blender](../SigmaOS-blender/README.md) — Blender project/file manager, reads .blend file metadata (magic bytes, version)
- [SigmaOS-cline](../SigmaOS-cline/README.md) — AI-powered code editor integration for SigmaOS
- [SigmaOS-codexcli](../SigmaOS-codexcli/README.md) — OpenAI Codex CLI integration for SigmaOS
- [SigmaOS-crewai](../SigmaOS-crewai/README.md) — CrewAI multi-agent orchestration for SigmaOS
- [SigmaOS-cryptomator](../SigmaOS-cryptomator/README.md) — Cryptomator vault management for SigmaOS
