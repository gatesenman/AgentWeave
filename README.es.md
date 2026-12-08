# AgentWeave

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · **Español** · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Русский](README.ru.md)

Plataforma unificada de gestión de configuración de agentes de IA entre proveedores    Unified Cross-Vendor AI Agent Configuration Management   Features  •  Quick Start  •  Vendors  •  Architecture  •  Docs  •  中文文档  AgentWeave define una **especificación superconjunto** para la configuración de agentes de IA y ofrece una cadena de herramientas completa para: - **Definir una vez, g

<strong>Plataforma unificada de gestión de configuración de agentes de IA entre proveedores</strong><br>
<em>Unified Cross-Vendor AI Agent Configuration Management</em>

<a href="#capturas-de-pantalla">Capturas de pantalla</a> •
<a href="#funciones">Funciones</a> •
<a href="#configuración">Configuración</a> •
<a href="#documentación">Documentación</a> •
<a href="docs/zh-CN.md">中文文档</a>

AgentWeave define una **especificación superconjunto** para la configuración de agentes de IA y ofrece una cadena de herramientas completa para:

- **Definir una vez, generar para todos** — Escriba una sola configuración, salga para 12+ proveedores
- **Migración sin cortes** — Cambie entre herramientas de codificación de IA sin reconfigurar
- **Sincronización en tiempo real** — Varios IDE que comparten una configuración con sincronización en vivo
- **Gobernanza empresarial** — Rastro de auditoría completo, RBAC, aplicación de políticas, supervisión de costes
- **Observabilidad entre proveedores** — Registros, trazas e indicadores unificados en todos los proveedores

## Capturas de pantalla

![Panel](docs/screenshots/01-dashboard.png)

*Panel*

![Centro de configuración](docs/screenshots/02-config-hub.png)

*Centro de configuración*

![Generar](docs/screenshots/03-generate.png)

*Generar*

![Comparar](docs/screenshots/04-compare.png)

*Comparar*

![Rastreo](docs/screenshots/06-trace.png)

*Rastreo*

![Ajustes](docs/screenshots/10-settings.png)

*Ajustes*

## Funciones

- | Categoría | Capacidades |
|----------|-------------|
| **Especificación superconjunto** | 46 conceptos unificados que cubren agentes, reglas, habilidades, flujos de trabajo, ganchos, memoria, MCP y más |
| **Adaptadores** | Codex, Claude Code, Cursor, Windsurf, Gemini CLI, GitHub Copilot, Devin, Cline, CodeBuddy, Qoder, Grok Build, OpenClaw |
| **Pasarela ACP** | Despacho unificado del Agent Communication Protocol con enrutamiento, equilibrio de carga y corte de circuito |
| **Sincronización en tiempo real** | Sincronización basada en vigilancia de archivos entre varios IDE, con resolución de conflictos |
| **Trazado** | Trazado de cadena completa compatible con OpenTelemetry, con visualización de tramos |
| **Control de versiones** | Versionado de configuración basado en Git, con diferencias, reversión y etiquetas |
| **Actualización remota** | Actualizaciones incrementales firmadas con despliegue canario |
| **Internacionalización** | Compatibilidad con varios idiomas (zh-CN, en-US) |
| **Multiplataforma** | macOS, Windows, Linux (aplicación de escritorio Tauri + CLI) |

## Configuración


## Documentación

- [Registro de cambios](CHANGELOG.md)
- [Archivo de licencia](LICENSE)

## Contribuir

Se aceptan incidencias y solicitudes de incorporación. Consulte [CONTRIBUTING.md](CONTRIBUTING.md). Si existe [SECURITY.md](SECURITY.md), informe los problemas de seguridad en privado según ese documento, y siga [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) al participar.

## Licencia

Este proyecto se publica bajo la licencia MIT. Consulte el archivo [LICENSE](LICENSE) para más detalles.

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

