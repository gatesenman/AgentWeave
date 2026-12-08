# AgentWeave

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · **한국어** · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Русский](README.ru.md)

크로스 벤더 통합 에이전트 구성 관리 플랫폼    Unified Cross-Vendor AI Agent Configuration Management   Features  •  Quick Start  •  Vendors  •  Architecture  •  Docs  •  中文文档  AgentWeave는 AI 에이전트 구성의 **상위 집합 사양**을 정의하고 다음을 위한 완전한 도구 체인을 제공합니다: - **한 번 정의하고, g

<strong>크로스 벤더 통합 에이전트 구성 관리 플랫폼</strong><br>
<em>Unified Cross-Vendor AI Agent Configuration Management</em>

<a href="#스크린샷">스크린샷</a> •
<a href="#기능">기능</a> •
<a href="#구성">구성</a> •
<a href="#관련-문서">관련 문서</a> •
<a href="docs/zh-CN.md">中文文档</a>

AgentWeave는 AI 에이전트 구성의 **상위 집합 사양**을 정의하고 다음을 위한 완전한 도구 체인을 제공합니다:

- **한 번 정의하고, 모두에 생성** — 하나의 구성을 쓰고 12개 이상 벤더용으로 출력
- **끊김 없는 이전** — 다시 구성하지 않고 AI 코딩 도구를 전환
- **실시간 동기화** — 여러 IDE가 하나의 구성을 실시간 동기화로 공유
- **기업 거버넌스** — 완전한 감사 추적, RBAC, 정책 집행, 비용 감시
- **크로스 벤더 관찰 가능성** — 모든 벤더를 가로지르는 통합 로깅, 추적, 지표

## 스크린샷

![대시보드](docs/screenshots/01-dashboard.png)

*대시보드*

![구성 허브](docs/screenshots/02-config-hub.png)

*구성 허브*

![생성](docs/screenshots/03-generate.png)

*생성*

![비교](docs/screenshots/04-compare.png)

*비교*

![추적](docs/screenshots/06-trace.png)

*추적*

![설정](docs/screenshots/10-settings.png)

*설정*

## 기능

- | 분류 | 능력 |
|----------|-------------|
| **상위 집합 사양** | 에이전트, 규칙, 기술, 워크플로, 훅, 메모리, MCP 등을 다루는 통합 개념 46개 |
| **어댑터** | Codex, Claude Code, Cursor, Windsurf, Gemini CLI, GitHub Copilot, Devin, Cline, CodeBuddy, Qoder, Grok Build, OpenClaw |
| **ACP 게이트웨이** | 라우팅, 부하 분산, 회로 차단이 있는 통합 Agent Communication Protocol 전달 |
| **실시간 동기화** | 충돌 해결이 있는, 여러 IDE를 가로지르는 파일 감시 기반 동기화 |
| **추적** | 스팬 시각화가 있는 OpenTelemetry 호환 전체 사슬 추적 |
| **버전 관리** | 차이, 롤백, 태그가 있는 Git 기반 구성 버전 관리 |
| **원격 업데이트** | 카나리 배포가 있는 서명된 증분 업데이트 |
| **국제화** | 여러 언어 지원(zh-CN, en-US) |
| **크로스 플랫폼** | macOS, Windows, Linux(Tauri 데스크톱 앱 + CLI) |

## 구성


## 관련 문서

- [변경 기록](CHANGELOG.md)
- [라이선스 파일](LICENSE)

## 기여

이슈와 풀 리퀘스트를 환영합니다. 자세한 내용은 [CONTRIBUTING.md](CONTRIBUTING.md)를 참고하세요. [SECURITY.md](SECURITY.md)가 있으면 그 안내에 따라 보안 문제를 비공개로 보고하고, 참여 시 [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)를 지켜 주세요.

## 라이선스

이 프로젝트는 MIT 라이선스입니다. 자세한 내용은 [LICENSE](LICENSE) 파일을 참고하세요.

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

