# AgentWeave

[English](README.md) · **简体中文** · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Русский](README.ru.md)

跨厂商 AI 智能体统一配置管理平台    定义一次，生成全部 — 无缝迁移 AI 开发工具   功能  •  快速开始  •  厂商  •  架构  •  文档  •  English  AgentWeave 定义了一套 **AI 智能体配置超集规范**，并提供完整工具链： - **一次配置，全部生成** — 编写一份配置，输出到 12+ 厂商 - **无缝迁移** — 在 AI 编码工具间切换，无需重新配置 - **实时同步** — 多个 IDE 共享同一配置，实时同步 - **企业治理** — 完整审计追踪、RBAC 角色控制、策略执行、成本监控

<strong>跨厂商 AI 智能体统一配置管理平台</strong><br>
<em>定义一次，生成全部 — 无缝迁移 AI 开发工具</em>

<a href="#界面截图">界面截图</a> •
<a href="#功能特性">功能特性</a> •
<a href="#配置">配置</a> •
<a href="#相关文档">相关文档</a> •
<a href="README.md">English</a>

AgentWeave 定义了一套 **AI 智能体配置超集规范**，并提供完整工具链：

- **一次配置，全部生成** — 编写一份配置，输出到 12+ 厂商
- **无缝迁移** — 在 AI 编码工具间切换，无需重新配置
- **实时同步** — 多个 IDE 共享同一配置，实时同步
- **企业治理** — 完整审计追踪、RBAC 角色控制、策略执行、成本监控
- **跨厂商可观测性** — 统一日志、追踪、指标

| 类别 | 能力 |
|------|------|
| **超集规范** | 46+ 统一概念：智能体、规则、技能、工作流、Hook、记忆、MCP 等 |
| **适配器** | Codex, Claude Code, Cursor, Windsurf, Gemini CLI, GitHub Copilot, Devin, Cline, CodeBuddy, Qoder, Grok Build, OpenClaw |
| **ACP 网关** | 统一智能体通信协议调度，路由、负载均衡、熔断 |
| **实时同步** | 基于文件监听的跨 IDE 同步 + 冲突解决 |
| **全链路追踪** | OpenTelemetry 兼容，Span 可视化 |
| **版本管理** | 基于 Git 的配置版本控制 (diff/rollback/tag) |
| **远程更新** | 签名增量更新 + 金丝雀发布 |
| **多语言** | 中文 / English |
| **跨平台** | macOS / Windows / Linux (Tauri 桌面端 + CLI) |

```bash
cargo install --path crates/agentweave-cli

```

## 界面截图

![仪表盘](docs/screenshots/01-dashboard.png)

*仪表盘*

![配置中心](docs/screenshots/02-config-hub.png)

*配置中心*

![厂商生成](docs/screenshots/03-generate.png)

*厂商生成*

![对比](docs/screenshots/04-compare.png)

*对比*

![追踪](docs/screenshots/06-trace.png)

*追踪*

![设置](docs/screenshots/10-settings.png)

*设置*

## 功能特性

- | 类别 | 能力 |
|------|------|
| **超集规范** | 46+ 统一概念：智能体、规则、技能、工作流、Hook、记忆、MCP 等 |
| **适配器** | Codex, Claude Code, Cursor, Windsurf, Gemini CLI, GitHub Copilot, Devin, Cline, CodeBuddy, Qoder, Grok Build, OpenClaw |
| **ACP 网关** | 统一智能体通信协议调度，路由、负载均衡、熔断 |
| **实时同步** | 基于文件监听的跨 IDE 同步 + 冲突解决 |
| **全链路追踪** | OpenTelemetry 兼容，Span 可视化 |
| **版本管理** | 基于 Git 的配置版本控制 (diff/rollback/tag) |
| **远程更新** | 签名增量更新 + 金丝雀发布 |
| **多语言** | 中文 / English |
| **跨平台** | macOS / Windows / Linux (Tauri 桌面端 + CLI) |

## 配置


## 相关文档

- [更新日志](CHANGELOG.md)
- [许可证文件](LICENSE)

## 贡献

欢迎通过 Issue 和 Pull Request 参与，详见 [CONTRIBUTING.md](CONTRIBUTING.md)。安全问题请按 [SECURITY.md](SECURITY.md) 私下报告。参与时请遵守 [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)。

## 安全

请通过 [GitHub Security Advisories](https://github.com/gatesenman/AgentWeave/security/advisories/new) 私下报告安全漏洞，不要在公开 Issue 中报告。详见 [SECURITY.md](SECURITY.md)。

## 许可证

本项目使用 MIT 许可证。详见 [LICENSE](LICENSE) 文件。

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

