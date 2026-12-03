# AgentWeave

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **Português** · [Русский](README.ru.md)

Plataforma unificada de gestão de configuração de agentes de IA entre fornecedores    Unified Cross-Vendor AI Agent Configuration Management   Features  •  Quick Start  •  Vendors  •  Architecture  •  Docs  •  中文文档  O AgentWeave define uma **especificação superconjunto** para a configuração de agentes de IA e fornece uma cadeia de ferramentas completa para: - **Definir uma vez, g

<strong>Plataforma unificada de gestão de configuração de agentes de IA entre fornecedores</strong><br>
<em>Unified Cross-Vendor AI Agent Configuration Management</em>

<a href="#features">Funções</a> •
<a href="#quick-start">Início rápido</a> •
<a href="#supported-vendors">Fornecedores</a> •
<a href="#architecture">Arquitetura</a> •
<a href="#documentation">Documentação</a> •
<a href="README_zh-CN.md">中文文档</a>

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

```bash

## Documentação

- [Registo de alterações](CHANGELOG.md)
- [Ficheiro de licença](LICENSE)

## Contribuir

Issues e pull requests são bem-vindos. Consulte [CONTRIBUTING.md](CONTRIBUTING.md). Se existir [SECURITY.md](SECURITY.md), reporte problemas de segurança em privado conforme esse ficheiro, e siga [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) ao participar.

## Licença

Este projeto é licenciado sob a licença MIT. Consulte o ficheiro [LICENSE](LICENSE) para mais pormenores.
