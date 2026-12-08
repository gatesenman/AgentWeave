# AgentWeave

**English** · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Русский](README.ru.md)

Unified cross-vendor AI agent configuration management platform    Unified Cross-Vendor AI Agent Configuration Management   Features  •  Quick Start  •  Vendors  •  Architecture  •  Docs  •  Chinese docs  AgentWeave defines a **superset specification** for AI agent configuration and provides a complete toolchain to: - **Define once, g

<strong>Unified cross-vendor AI agent configuration management platform</strong><br>
<em>Unified Cross-Vendor AI Agent Configuration Management</em>

<a href="#screenshots">Screenshots</a> •
<a href="#features">Features</a> •
<a href="#configuration">Configuration</a> •
<a href="#documentation">Documentation</a> •
<a href="docs/zh-CN.md">Chinese docs</a>

AgentWeave defines a **superset specification** for AI agent configuration and provides a complete toolchain to:

- **Define once, generate for all** — Write a single configuration, output for 12+ vendors
- **Seamless migration** — Switch between AI coding tools without reconfiguring
- **Real-time sync** — Multiple IDEs sharing one config with live synchronization
- **Enterprise governance** — Full audit trail, RBAC, policy enforcement, cost monitoring
- **Cross-vendor observability** — Unified logging, tracing, and metrics across all vendors

## Screenshots

![Dashboard](docs/screenshots/01-dashboard.png)

*Dashboard*

![Config Hub](docs/screenshots/02-config-hub.png)

*Config Hub*

![Generate](docs/screenshots/03-generate.png)

*Generate*

![Compare](docs/screenshots/04-compare.png)

*Compare*

![Trace](docs/screenshots/06-trace.png)

*Trace*

![Settings](docs/screenshots/10-settings.png)

*Settings*

## Features

- | Category | Capabilities |
|----------|-------------|
| **Superset Spec** | 46 unified concepts covering agents, rules, skills, workflows, hooks, memory, MCP, and more |
| **Adapters** | Codex, Claude Code, Cursor, Windsurf, Gemini CLI, GitHub Copilot, Devin, Cline, CodeBuddy, Qoder, Grok Build, OpenClaw |
| **ACP Gateway** | Unified Agent Communication Protocol dispatch with routing, load balancing, circuit breaking |
| **Real-time Sync** | File-watch based sync across multiple IDEs with conflict resolution |
| **Tracing** | OpenTelemetry-compatible full-chain tracing with span visualization |
| **Version Control** | Git-based config versioning with diff, rollback, and tagging |
| **Remote Update** | Signed incremental updates with canary deployment |
| **i18n** | Multi-language support (zh-CN, en-US) |
| **Cross-platform** | macOS, Windows, Linux (Tauri desktop app + CLI) |

## Configuration


## Documentation

- [Changelog](CHANGELOG.md)
- [License file](LICENSE)

## Contributing

Issues and pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md). Please report security issues privately as described in [SECURITY.md](SECURITY.md), and follow [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) when participating.

## Security

Please report vulnerabilities privately via [GitHub Security Advisories](https://github.com/gatesenman/AgentWeave/security/advisories/new). Do not open public issues for security reports. See [SECURITY.md](SECURITY.md).

## License

This project is licensed under the MIT license. See the [LICENSE](LICENSE) file for details.

## 版本检查与更新

- **当前版本**：见本仓库 `package.json` / `VERSION` / 应用关于对话框中的版本号。
- **检查最新版**：打开 [GitHub Releases](https://github.com/gatesenman/AgentWeave/releases/latest)，或在桌面应用中使用 **帮助 → 检查更新…**（若提供）。
- **在线更新**：桌面安装版可从关于/帮助入口下载最新 Release 安装包并打开安装；库与 CLI 请使用对应包管理器或 `git pull` 后按文档重新安装。
- **命令行检查（可选）**：

```bash
curl -s https://api.github.com/repos/gatesenman/AgentWeave/releases/latest | python3 -c "import sys,json; d=json.load(sys.stdin); print(d.get('tag_name'), d.get('html_url'))"
```

## 版权说明

Copyright © 2026 gaosichun540（ken · https://x.com/gaosichun540）

