# AgentWeave

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · **日本語** · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Русский](README.ru.md)

クロスベンダー統一エージェント設定管理プラットフォーム    Unified Cross-Vendor AI Agent Configuration Management   Features  •  Quick Start  •  Vendors  •  Architecture  •  Docs  •  中文文档  AgentWeave は AI エージェント設定の **上位集合仕様** を定義し、次のための完全なツールチェーンを提供します： - **一度定義し、g

<strong>クロスベンダー統一エージェント設定管理プラットフォーム</strong><br>
<em>Unified Cross-Vendor AI Agent Configuration Management</em>

<a href="#スクリーンショット">スクリーンショット</a> •
<a href="#機能">機能</a> •
<a href="#設定">設定</a> •
<a href="#関連ドキュメント">関連ドキュメント</a> •
<a href="docs/zh-CN.md">中文文档</a>

AgentWeave は AI エージェント設定の **上位集合仕様** を定義し、次のための完全なツールチェーンを提供します：

- **一度定義し、すべてに生成** — 一つの設定を書き、12 以上のベンダー向けに出力
- **途切れない移行** — 再構成せずに AI コーディングツールを切り替え
- **リアルタイム同期** — 複数の IDE が一つの設定をライブ同期で共有
- **企業ガバナンス** — 完全な監査証跡、RBAC、方針の執行、コスト監視
- **クロスベンダーの可観測性** — すべてのベンダーをまたぐ統一ログ、トレーシング、指標

## スクリーンショット

![ダッシュボード](docs/screenshots/01-dashboard.png)

*ダッシュボード*

![設定ハブ](docs/screenshots/02-config-hub.png)

*設定ハブ*

![生成](docs/screenshots/03-generate.png)

*生成*

![比較](docs/screenshots/04-compare.png)

*比較*

![トレース](docs/screenshots/06-trace.png)

*トレース*

![設定](docs/screenshots/10-settings.png)

*設定*

## 機能

- | 分類 | 能力 |
|----------|-------------|
| **上位集合仕様** | エージェント、規則、スキル、ワークフロー、フック、記憶、MCP などをカバーする 46 の統一概念 |
| **アダプタ** | Codex、Claude Code、Cursor、Windsurf、Gemini CLI、GitHub Copilot、Devin、Cline、CodeBuddy、Qoder、Grok Build、OpenClaw |
| **ACP ゲートウェイ** | 経路制御、負荷分散、サーキットブレーカ付きの統一 Agent Communication Protocol 配送 |
| **リアルタイム同期** | 競合解決付きで、複数 IDE をまたぐファイル監視ベースの同期 |
| **トレーシング** | スパンの可視化付きの、OpenTelemetry 互換の全鎖トレーシング |
| **版管理** | 差分、巻き戻し、タグ付きの、Git ベースの設定版管理 |
| **遠隔更新** | カナリア配備付きの、署名された増分更新 |
| **国際化** | 複数言語対応（zh-CN、en-US） |
| **クロスプラットフォーム** | macOS、Windows、Linux（Tauri デスクトップアプリ + CLI） |

## 設定


## 関連ドキュメント

- [変更履歴](CHANGELOG.md)
- [ライセンスファイル](LICENSE)

## 貢献

Issue とプルリクエストを歓迎します。詳細は [CONTRIBUTING.md](CONTRIBUTING.md) を参照してください。 [SECURITY.md](SECURITY.md) がある場合は、その手順に従ってセキュリティ問題を非公開で報告し、参加時は [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) を守ってください。

## ライセンス

このプロジェクトは MIT ライセンスです。詳細は [LICENSE](LICENSE) を参照してください。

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

