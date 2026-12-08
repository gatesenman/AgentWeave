# AgentWeave

[English](README.md) · [简体中文](README.zh-CN.md) · **繁體中文** · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Русский](README.ru.md)

跨廠商 AI 智能體統一配置管理平臺    定義一次，生成全部 — 無縫遷移 AI 開發工具   功能  •  快速開始  •  廠商  •  架構  •  文檔  •  English  AgentWeave 定義了一套 **AI 智能體配置超集規範**，並提供完整工具鏈： - **一次配置，全部生成** — 編寫一份配置，輸出到 12+ 廠商 - **無縫遷移** — 在 AI 編碼工具間切換，無需重新配置 - **即時同步** — 多個 IDE 共享同一配置，即時同步 - **企業治理** — 完整審計追蹤、RBAC 角色控制、策略執行、成本監控

<strong>跨廠商 AI 智能體統一配置管理平臺</strong><br>
<em>定義一次，生成全部 — 無縫遷移 AI 開發工具</em>

<a href="#介面截圖">介面截圖</a> •
<a href="#功能特色">功能特色</a> •
<a href="#設定">設定</a> •
<a href="#相關文件">相關文件</a> •
<a href="README.md">English</a>

AgentWeave 定義了一套 **AI 智能體配置超集規範**，並提供完整工具鏈：

- **一次配置，全部生成** — 編寫一份配置，輸出到 12+ 廠商
- **無縫遷移** — 在 AI 編碼工具間切換，無需重新配置
- **即時同步** — 多個 IDE 共享同一配置，即時同步
- **企業治理** — 完整審計追蹤、RBAC 角色控制、策略執行、成本監控
- **跨廠商可觀測性** — 統一日誌、追蹤、指標

| 類別 | 能力 |
|------|------|
| **超集規範** | 46+ 統一概念：智能體、規則、技能、工作流、Hook、記憶、MCP 等 |
| **適配器** | Codex, Claude Code, Cursor, Windsurf, Gemini CLI, GitHub Copilot, Devin, Cline, CodeBuddy, Qoder, Grok Build, OpenClaw |
| **ACP 網關** | 統一智能體通信協議調度，路由、負載均衡、熔斷 |
| **即時同步** | 基於文件監聽的跨 IDE 同步 + 衝突解決 |
| **全鏈路追蹤** | OpenTelemetry 相容，Span 可視化 |
| **版本管理** | 基於 Git 的配置版本控制 (diff/rollback/tag) |
| **遠程更新** | 籤名增量更新 + 金絲雀發布 |
| **多語言** | 中文 / English |
| **跨平臺** | macOS / Windows / Linux (Tauri 桌面端 + CLI) |

```bash
cargo install --path crates/agentweave-cli

```

## 介面截圖

![儀錶盤](docs/screenshots/01-dashboard.png)

*儀錶盤*

![配置中心](docs/screenshots/02-config-hub.png)

*配置中心*

![廠商生成](docs/screenshots/03-generate.png)

*廠商生成*

![對比](docs/screenshots/04-compare.png)

*對比*

![追蹤](docs/screenshots/06-trace.png)

*追蹤*

![設定](docs/screenshots/10-settings.png)

*設定*

## 功能特色

- | 類別 | 能力 |
|------|------|
| **超集規範** | 46+ 統一概念：智能體、規則、技能、工作流、Hook、記憶、MCP 等 |
| **適配器** | Codex, Claude Code, Cursor, Windsurf, Gemini CLI, GitHub Copilot, Devin, Cline, CodeBuddy, Qoder, Grok Build, OpenClaw |
| **ACP 網關** | 統一智能體通信協議調度，路由、負載均衡、熔斷 |
| **即時同步** | 基於文件監聽的跨 IDE 同步 + 衝突解決 |
| **全鏈路追蹤** | OpenTelemetry 相容，Span 可視化 |
| **版本管理** | 基於 Git 的配置版本控制 (diff/rollback/tag) |
| **遠程更新** | 籤名增量更新 + 金絲雀發布 |
| **多語言** | 中文 / English |
| **跨平臺** | macOS / Windows / Linux (Tauri 桌面端 + CLI) |

## 設定


## 相關文件

- [更新日誌](CHANGELOG.md)
- [許可證文件](LICENSE)

## 貢獻

歡迎透過 Issue 和 Pull Request 參與，詳見 [CONTRIBUTING.md](CONTRIBUTING.md)。安全問題請按 [SECURITY.md](SECURITY.md) 私下回報。參與時請遵守 [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)。

## 安全性

請透過 [GitHub Security Advisories](https://github.com/gatesenman/AgentWeave/security/advisories/new) 私下回報安全漏洞，不要在公開 Issue 中回報。詳見 [SECURITY.md](SECURITY.md)。

## 授權條款

本專案使用 MIT 授權條款。詳見 [LICENSE](LICENSE) 檔案。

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

