# AgentWeave

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · **Español** · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Русский](README.ru.md)

Plataforma unificada de gestión de configuración de agentes de IA entre proveedores    Unified Cross-Vendor AI Agent Configuration Management   Features  •  Quick Start  •  Vendors  •  Architecture  •  Docs  •  中文文档  AgentWeave define una **especificación superconjunto** para la configuración de agentes de IA y ofrece una cadena de herramientas completa para: - **Definir una vez, g

<strong>Plataforma unificada de gestión de configuración de agentes de IA entre proveedores</strong><br>
<em>Unified Cross-Vendor AI Agent Configuration Management</em>

<a href="#features">Funciones</a> •
<a href="#quick-start">Inicio rápido</a> •
<a href="#supported-vendors">Proveedores</a> •
<a href="#architecture">Arquitectura</a> •
<a href="#documentation">Documentación</a> •
<a href="README_zh-CN.md">中文文档</a>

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

```bash

## Documentación

- [Registro de cambios](CHANGELOG.md)
- [Archivo de licencia](LICENSE)

## Contribuir

Se aceptan incidencias y solicitudes de incorporación. Consulte [CONTRIBUTING.md](CONTRIBUTING.md). Si existe [SECURITY.md](SECURITY.md), informe los problemas de seguridad en privado según ese documento, y siga [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) al participar.

## Licencia

Este proyecto se publica bajo la licencia MIT. Consulte el archivo [LICENSE](LICENSE) para más detalles.
