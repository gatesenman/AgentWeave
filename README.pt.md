# AgentWeave

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **Português** · [Русский](README.ru.md)

Plataforma unificada de gestão de configuração de agentes de IA entre fornecedores    Unified Cross-Vendor AI Agent Configuration Management   Features  •  Quick Start  •  Vendors  •  Architecture  •  Docs  •  中文文档  O AgentWeave define uma **especificação superconjunto** para a configuração de agentes de IA e fornece uma cadeia de ferramentas completa para: - **Definir uma vez, g

<strong>Plataforma unificada de gestão de configuração de agentes de IA entre fornecedores</strong><br>
<em>Unified Cross-Vendor AI Agent Configuration Management</em>

<a href="#capturas-de-ecrã">Capturas de ecrã</a> •
<a href="#funcionalidades">Funcionalidades</a> •
<a href="#configuração">Configuração</a> •
<a href="#documentação">Documentação</a> •
<a href="docs/zh-CN.md">中文文档</a>

O AgentWeave define uma **especificação superconjunto** para a configuração de agentes de IA e fornece uma cadeia de ferramentas completa para:

- **Definir uma vez, gerar para todos** — Escreva uma só configuração, produza para 12+ fornecedores
- **Migração sem cortes** — Mude entre ferramentas de codificação de IA sem reconfigurar
- **Sincronização em tempo real** — Vários IDE a partilhar uma configuração com sincronização em direto
- **Governação empresarial** — Rasto de auditoria completo, RBAC, aplicação de políticas, monitorização de custos
- **Observabilidade entre fornecedores** — Registos, rastos e indicadores unificados em todos os fornecedores

## Capturas de ecrã

![Painel](docs/screenshots/01-dashboard.png)

*Painel*

![Centro de configuração](docs/screenshots/02-config-hub.png)

*Centro de configuração*

![Gerar](docs/screenshots/03-generate.png)

*Gerar*

![Comparar](docs/screenshots/04-compare.png)

*Comparar*

![Rasto](docs/screenshots/06-trace.png)

*Rasto*

![Definições](docs/screenshots/10-settings.png)

*Definições*

## Funcionalidades

- | Categoria | Capacidades |
|----------|-------------|
| **Especificação superconjunto** | 46 conceitos unificados que abrangem agentes, regras, competências, fluxos de trabalho, ganchos, memória, MCP e mais |
| **Adaptadores** | Codex, Claude Code, Cursor, Windsurf, Gemini CLI, GitHub Copilot, Devin, Cline, CodeBuddy, Qoder, Grok Build, OpenClaw |
| **Porta ACP** | Distribuição unificada do Agent Communication Protocol com encaminhamento, equilíbrio de carga e corte de circuito |
| **Sincronização em tempo real** | Sincronização baseada em vigilância de ficheiros entre vários IDE, com resolução de conflitos |
| **Rastreio** | Rastreio de cadeia completa compatível com OpenTelemetry, com visualização de spans |
| **Controlo de versões** | Versionamento de configuração baseado em Git, com diferenças, reversão e etiquetagem |
| **Atualização remota** | Atualizações incrementais assinadas com implantação canário |
| **Internacionalização** | Suporte a vários idiomas (zh-CN, en-US) |
| **Multiplataforma** | macOS, Windows, Linux (aplicação de ambiente de trabalho Tauri + CLI) |

## Configuração


## Documentação

- [Registo de alterações](CHANGELOG.md)
- [Ficheiro de licença](LICENSE)

## Contribuir

Issues e pull requests são bem-vindos. Consulte [CONTRIBUTING.md](CONTRIBUTING.md). Se existir [SECURITY.md](SECURITY.md), reporte problemas de segurança em privado conforme esse ficheiro, e siga [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) ao participar.

## Licença

Este projeto é licenciado sob a licença MIT. Consulte o ficheiro [LICENSE](LICENSE) para mais pormenores.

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

