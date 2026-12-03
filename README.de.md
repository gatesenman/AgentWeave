# AgentWeave

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · **Deutsch** · [Português](README.pt.md) · [Русский](README.ru.md)

Vereinheitlichte herstellerübergreifende Verwaltungsplattform für KI-Agentenkonfiguration    Unified Cross-Vendor AI Agent Configuration Management   Features  •  Quick Start  •  Vendors  •  Architecture  •  Docs  •  中文文档  AgentWeave definiert eine **Obermengenspezifikation** für die KI-Agentenkonfiguration und stellt eine vollständige Werkzeugkette bereit, um: - **Einmal festlegen, g

<strong>Vereinheitlichte herstellerübergreifende Verwaltungsplattform für KI-Agentenkonfiguration</strong><br>
<em>Unified Cross-Vendor AI Agent Configuration Management</em>

<a href="#features">Funktionen</a> •
<a href="#quick-start">Schnellstart</a> •
<a href="#supported-vendors">Anbieter</a> •
<a href="#architecture">Architektur</a> •
<a href="#documentation">Dokumentation</a> •
<a href="README_zh-CN.md">中文文档</a>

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

```bash

## Dokumentation

- [Änderungsprotokoll](CHANGELOG.md)
- [Lizenzdatei](LICENSE)

## Mitwirken

Issues und Pull Requests sind willkommen. Siehe [CONTRIBUTING.md](CONTRIBUTING.md). Falls [SECURITY.md](SECURITY.md) vorhanden ist, melden Sie Sicherheitsprobleme vertraulich gemäß dieser Datei, und halten Sie sich beim Mitwirken an [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

## Lizenz

Dieses Projekt steht unter der MIT-Lizenz. Details stehen in der Datei [LICENSE](LICENSE).
