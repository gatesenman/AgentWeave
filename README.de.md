# AgentWeave

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · **Deutsch** · [Português](README.pt.md) · [Русский](README.ru.md)

Vereinheitlichte herstellerübergreifende Verwaltungsplattform für KI-Agentenkonfiguration    Unified Cross-Vendor AI Agent Configuration Management   Features  •  Quick Start  •  Vendors  •  Architecture  •  Docs  •  中文文档  AgentWeave definiert eine **Obermengenspezifikation** für die KI-Agentenkonfiguration und stellt eine vollständige Werkzeugkette bereit, um: - **Einmal festlegen, g

<strong>Vereinheitlichte herstellerübergreifende Verwaltungsplattform für KI-Agentenkonfiguration</strong><br>
<em>Unified Cross-Vendor AI Agent Configuration Management</em>

<a href="#screenshots">Screenshots</a> •
<a href="#funktionen">Funktionen</a> •
<a href="#konfiguration">Konfiguration</a> •
<a href="#dokumentation">Dokumentation</a> •
<a href="docs/zh-CN.md">中文文档</a>

AgentWeave definiert eine **Obermengenspezifikation** für die KI-Agentenkonfiguration und stellt eine vollständige Werkzeugkette bereit, um:

- **Einmal festlegen, für alle erzeugen** — Schreiben Sie eine Konfiguration, geben Sie für 12+ Anbieter aus
- **Nahtlose Wanderung** — Wechseln Sie zwischen KI-Codierungswerkzeugen ohne Neukonfiguration
- **Echtzeit-Synchronisierung** — Mehrere IDEs teilen eine Konfiguration mit Live-Synchronisierung
- **Unternehmenssteuerung** — Vollständige Prüfungsspur, RBAC, Durchsetzung von Richtlinien, Kostenüberwachung
- **Herstellerübergreifende Beobachtbarkeit** — Vereinheitlichte Protokolle, Spuren und Kennzahlen über alle Anbieter

## Screenshots

![Dashboard](docs/screenshots/01-dashboard.png)

*Dashboard*

![Konfigurations-Hub](docs/screenshots/02-config-hub.png)

*Konfigurations-Hub*

![Erzeugen](docs/screenshots/03-generate.png)

*Erzeugen*

![Vergleichen](docs/screenshots/04-compare.png)

*Vergleichen*

![Trace](docs/screenshots/06-trace.png)

*Trace*

![Einstellungen](docs/screenshots/10-settings.png)

*Einstellungen*

## Funktionen

- | Kategorie | Fähigkeiten |
|----------|-------------|
| **Obermengenspezifikation** | 46 vereinheitlichte Begriffe zu Agenten, Regeln, Fähigkeiten, Arbeitsabläufen, Haken, Gedächtnis, MCP und mehr |
| **Adapter** | Codex, Claude Code, Cursor, Windsurf, Gemini CLI, GitHub Copilot, Devin, Cline, CodeBuddy, Qoder, Grok Build, OpenClaw |
| **ACP-Gateway** | Vereinheitlichte Zustellung des Agent Communication Protocol mit Leitung, Lastverteilung und Leistungsschalter |
| **Echtzeit-Synchronisierung** | Dateiwächterbasierte Synchronisierung über mehrere IDEs mit Konfliktlösung |
| **Spuren** | OpenTelemetry-kompatible Vollketten-Spuren mit Spannenvisualisierung |
| **Versionsverwaltung** | Git-basierte Konfigurationsversionierung mit Unterschied, Zurücksetzen und Kennzeichnung |
| **Entfernte Aktualisierung** | Signierte schrittweise Aktualisierungen mit Kanarienbereitstellung |
| **Internationalisierung** | Unterstützung mehrerer Sprachen (zh-CN, en-US) |
| **Plattformübergreifend** | macOS, Windows, Linux (Tauri-Desktop-App + CLI) |

## Konfiguration


## Dokumentation

- [Änderungsprotokoll](CHANGELOG.md)
- [Lizenzdatei](LICENSE)

## Mitwirken

Issues und Pull Requests sind willkommen. Siehe [CONTRIBUTING.md](CONTRIBUTING.md). Falls [SECURITY.md](SECURITY.md) vorhanden ist, melden Sie Sicherheitsprobleme vertraulich gemäß dieser Datei, und halten Sie sich beim Mitwirken an [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

## Lizenz

Dieses Projekt steht unter der MIT-Lizenz. Details stehen in der Datei [LICENSE](LICENSE).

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

