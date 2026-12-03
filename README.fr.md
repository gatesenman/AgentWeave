# AgentWeave

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · **Français** · [Deutsch](README.de.md) · [Português](README.pt.md) · [Русский](README.ru.md)

Plateforme unifiée de gestion de la configuration d'agents IA multi-fournisseurs    Unified Cross-Vendor AI Agent Configuration Management   Features  •  Quick Start  •  Vendors  •  Architecture  •  Docs  •  中文文档  AgentWeave définit une **spécification surensemble** pour la configuration d'agents IA et fournit une chaîne d'outils complète pour : - **Définir une fois, g

<strong>Plateforme unifiée de gestion de la configuration d'agents IA multi-fournisseurs</strong><br>
<em>Unified Cross-Vendor AI Agent Configuration Management</em>

<a href="#features">Fonctions</a> •
<a href="#quick-start">Démarrage rapide</a> •
<a href="#supported-vendors">Fournisseurs</a> •
<a href="#architecture">Architecture</a> •
<a href="#documentation">Documentation</a> •
<a href="README_zh-CN.md">中文文档</a>

AgentWeave définit une **spécification surensemble** pour la configuration d'agents IA et fournit une chaîne d'outils complète pour :

- **Définir une fois, générer pour tous** — Écrivez une seule configuration, produisez pour 12+ fournisseurs
- **Migration sans rupture** — Passez d'un outil de codage IA à un autre sans reconfigurer
- **Synchronisation en temps réel** — Plusieurs IDE partageant une configuration avec synchronisation en direct
- **Gouvernance d'entreprise** — Piste d'audit complète, RBAC, application des politiques, surveillance des coûts
- **Observabilité multi-fournisseurs** — Journaux, traces et indicateurs unifiés pour tous les fournisseurs

## Captures d'écran

![Tableau de bord](docs/screenshots/01-dashboard.png)

*Tableau de bord*

![Hub de configuration](docs/screenshots/02-config-hub.png)

*Hub de configuration*

![Générer](docs/screenshots/03-generate.png)

*Générer*

![Comparer](docs/screenshots/04-compare.png)

*Comparer*

![Trace](docs/screenshots/06-trace.png)

*Trace*

![Paramètres](docs/screenshots/10-settings.png)

*Paramètres*

## Fonctionnalités

- | Catégorie | Capacités |
|----------|-------------|
| **Spécification surensemble** | 46 concepts unifiés couvrant les agents, règles, compétences, flux de travail, crochets, mémoire, MCP et plus |
| **Adaptateurs** | Codex, Claude Code, Cursor, Windsurf, Gemini CLI, GitHub Copilot, Devin, Cline, CodeBuddy, Qoder, Grok Build, OpenClaw |
| **Passerelle ACP** | Distribution unifiée du Agent Communication Protocol avec routage, répartition de charge et coupure de circuit |
| **Synchronisation en temps réel** | Synchronisation basée sur la surveillance de fichiers entre plusieurs IDE, avec résolution des conflits |
| **Traçage** | Traçage de chaîne complète compatible OpenTelemetry, avec visualisation des portées |
| **Contrôle de versions** | Versionnage de configuration basé sur Git, avec différences, retour arrière et étiquetage |
| **Mise à jour distante** | Mises à jour incrémentales signées avec déploiement canari |
| **Internationalisation** | Prise en charge de plusieurs langues (zh-CN, en-US) |
| **Multiplateforme** | macOS, Windows, Linux (application de bureau Tauri + CLI) |

## Configuration

```bash

## Documentation

- [Journal des modifications](CHANGELOG.md)
- [Fichier de licence](LICENSE)

## Contribution

Les issues et les pull requests sont les bienvenues. Voir [CONTRIBUTING.md](CONTRIBUTING.md). Si [SECURITY.md](SECURITY.md) existe, signalez les problèmes de sécurité en privé selon ce document, et respectez [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) lorsque vous participez.

## Licence

Ce projet est placé sous licence MIT. Voir le fichier [LICENSE](LICENSE) pour les détails.
