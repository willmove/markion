<p align="center"><img src="assets/markion-logo.svg" width="80" height="80" alt="Markion"></p>
<h1 align="center">Markion</h1>
<p align="center"><strong>자연스럽게 쓰고, Markdown을 온전히 소유하세요.</strong><br>Electron과 내장 WebView 없이 Rust + GPUI로 만든 빠른 네이티브 데스크톱 Markdown 편집기 — 메모부터 기술 문서와 발행까지 한 번에.</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <strong>한국어</strong> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a></p>

<p align="center">
  <a href="https://github.com/willmove/markion/releases/latest"><img src="https://img.shields.io/github/v/release/willmove/markion?color=168a86" alt="Release"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-536878" alt="Windows, macOS, Linux">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/willmove/markion?color=168a86" alt="MIT"></a>
</p>

<p align="center"><a href="#install"><strong>다운로드</strong></a> · <a href="#highlights">핵심 특징</a> · <a href="#performance">실측 성능</a> · <a href="#recent-updates">최근 업데이트</a> · <a href="docs/user-guide.md">사용 안내</a></p>

![Windows의 Markion 실제 화면: 파일 트리와 독립된 오른쪽 개요 사이에 표시된 Markdown, 할 일 목록과 표](docs/images/markion-korean-workspace-windows.png)

<p align="center"><sub>Windows 실제 화면, 한국어 UI 소스 빌드 (배포된 v0.6.0 이후 변경) · <a href="docs/images/README.md">스크린샷과 예제 작업 공간</a></sub></p>

<details>
<summary>한국어 설정 화면 보기</summary>

<p align="center"><img src="docs/images/markion-korean-preferences-windows.png" width="760" alt="환경 설정에서 한국어를 선택한 실제 Windows 화면"></p>

</details>

<a id="highlights"></a>

## Markion을 선택하는 이유

| ⚡ Rust + GPUI 네이티브 속도 | ✍️ 진짜 시각 편집, 4가지 모드 즉시 전환 | 📁 로컬 우선, 표준 Markdown 그대로 |
| --- | --- | --- |
| Electron이나 WebView 부담 없는 GPU 가속 네이티브 앱입니다. 영역 단위 증분 갱신으로 100 KiB 문서 **편집 P50 0.64 ms**, **1 MiB** 대용량 문서에서도 쾌적하게 반응합니다. | 렌더링된 화면에서 표, 코드 블록, LaTeX 수식, Mermaid 다이어그램, 할 일 목록, `/` 명령과 블록 메뉴를 바로 편집하고, 커서·선택·실행 취소 기록을 유지한 채 소스·분할 미리보기·읽기 모드로 즉시 전환합니다. | 계정이나 종속 없이 일반 로컬 `.md` 파일로 저장됩니다. 왼쪽 파일 트리와 독립적인 크기 조절 가능 오른쪽 **개요**, 일반 텍스트·설정 파일·JSON/YAML/TOML·소스 코드 편집, 앱 내 **예제 및 템플릿** 갤러리를 제공합니다. |

| 📄 학술 Word·HTML·ODT·EPUB 가져오기 & 내장 다중 내보내기 | 🎨 집중과 편안함을 위한 세심한 구성 | 🔒 프라이버시 우선 선택 확장 |
| --- | --- | --- |
| 로컬 `.docx`의 제목 책갈피, 목록, 표, 서식과 Word 수식(LaTeX 변환)을 유지해 가져오고, `.html`·`.odt`·`.epub` 문서는 Markdown 초안으로 가져옵니다. 외부 변환기 없이 **PDF, Word(DOCX), HTML, LaTeX, PNG/JPEG**로 직접 내보내고 WeChat용 로컬 **MarkNice** 작업 공간도 지원합니다. | 내장·사용자 정의 테마, **환경 설정 → 모양**의 영역별 글꼴과 줄/문단 간격, 집중·타자기 모드, 사용자 단축키와 **8개 UI 언어**를 지원합니다. | 파일 기록과 충돌 복구를 포함한 Git 기반 **백업 및 동기화**, 사용자 API 키나 로컬 모델을 쓰는 **AI Agent**(**기본 꺼짐**)를 원할 때만 켜서 사용할 수 있습니다. |

<a id="install"></a>

## 다운로드하고 바로 시작하세요

| 플랫폼 | v0.8.3 다운로드 |
| --- | --- |
| **Windows x64** | [설치 프로그램](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x64-setup.exe) · [포터블 ZIP](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x64-portable.zip) |
| **macOS 11+** | [Apple Silicon](https://github.com/willmove/markion/releases/download/v0.8.3/Markion_0.8.3_aarch64.dmg) · [Intel](https://github.com/willmove/markion/releases/download/v0.8.3/Markion_0.8.3_x64.dmg) |
| **Linux x86_64** | [AppImage](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x86_64.AppImage) · [DEB](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_amd64.deb) · [RPM](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_x86_64.rpm) · [pacman(Arch/Omarchy)](https://github.com/willmove/markion/releases/download/v0.8.3/markion-0.8.3-1-x86_64.pkg.tar.zst) |
| **Linux ARM64** | [AppImage](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_aarch64.AppImage) · [DEB](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_arm64.deb) · [RPM](https://github.com/willmove/markion/releases/download/v0.8.3/markion_0.8.3_aarch64.rpm) |

`uname -m` 결과가 `aarch64`라면 Linux ARM64 패키지를 선택하세요.

[모든 릴리스와 검증 정보](https://github.com/willmove/markion/releases)

- **Windows:** 설치 프로그램을 실행하거나 ZIP을 풀어 주세요. 아직 Authenticode 서명이 없어 SmartScreen에서 **추가 정보 → 실행**이 필요할 수 있습니다.
- **macOS:** Mac에 맞는 Apple Silicon 또는 Intel DMG를 열고 Markion을 응용 프로그램 폴더로 옮긴 다음 두 번 클릭하세요. 두 DMG 모두 Developer ID 서명과 Apple 공증을 받았습니다. [첫 실행 안내](docs/user-guide.md#install).
- **Linux:** AppImage에 실행 권한을 부여한 뒤(`chmod +x markion*.AppImage`) 실행하거나 DEB/RPM/pacman을 설치하세요. Arch Linux와 Omarchy에서는 `sudo pacman -U markion-0.8.3-1-x86_64.pkg.tar.zst`를 실행하세요. FUSE가 없으면 `--appimage-extract-and-run`을 사용하세요.

Markdown 파일이나 폴더를 열어 바로 시작하거나 앱 안에서 **도움말 → 예제 및 템플릿**을 열어 보세요. 디스크의 내장 예제 폴더를 직접 수정할 때는 **이미지를 포함한 examples 폴더 전체를 먼저 복사하세요**. [시작 안내와 템플릿](assets/examples/README.md).

## 하나의 문서, 네 가지 작업 방식

| 모드 | 용도 |
| --- | --- |
| **시각 편집** · 기본 | 렌더링된 Markdown에서 본문, 표, 코드 블록, 수식과 다이어그램을 바로 편집합니다. |
| **소스** | Markdown 문법 전체를 정밀하게 다룹니다. |
| **분할 미리보기** | 소스와 미리보기를 나란히 표시하고 필요하면 스크롤을 동기화합니다. |
| **읽기** | 편집 없이 집중해 읽는 깔끔한 보기입니다. |

모드를 바꿔도 커서 위치, 선택 영역과 실행 취소 기록을 유지합니다. [단축키](docs/keyboard-shortcuts.md).

시각 편집에서는 텍스트를 선택하거나 복사할 때도 제목, 목록, 인용문과 인라인 서식의 문법 기호가 숨겨집니다. 커서 위치의 기호를 보려면 환경 설정에서 **편집 중 문법 기호 표시**를 켜세요. [블록 메뉴](docs/verification/visual-writing/images/grip.png) 아이콘에 마우스를 올리면 작업 이름이 나타납니다.

<p align="center"><img src="docs/images/markion-block-menu-windows.png" width="760" alt="Markion의 실제 블록 메뉴: 제목 수준, 목록, 블록 작업과 인라인 서식"></p>
<p align="center"><sub>시각 편집 블록 메뉴 · Windows 실제 화면, v0.6.0</sub></p>

| 초안에서 완성까지 | 지원 기능 |
| --- | --- |
| **기술 및 학술 문서** | 열 너비 균등 분배·행렬 붙여넣기 지원 GFM 표, 선택 접기·서식 지정 코드 강조, LaTeX 수식, Mermaid 다이어그램, 각주, 콜아웃과 이동 가능한 개요. |
| **기존 작업 가져오기** | 로컬 DOCX 가져오기(구조·서식·수식 보존), HTML/ODT/EPUB 문서를 Markdown 초안으로 가져오기 및 Word, Google Docs, 웹의 서식 있는 텍스트 붙여넣기. [Word 가져오기](docs/word-import.md) |
| **내보내기와 발행** | Markdown, 스타일 적용/일반 HTML, LaTeX, DOCX, PDF, PNG/JPEG 및 WeChat용 로컬 MarkNice 작업 공간. [발행 안내](docs/marknice-workspace.md) |
| **이미지와 리소스** | 붙여넣기, 끌어놓기, 로컬 정리/복사/다운로드 및 PicGo·사용자 명령 업로드. [이미지 안내](docs/image-handling.md) |
| **나에게 맞게 설정** | **환경 설정 → 모양**에서 테마, 영역별 글꼴, 줄/문단 간격과 코드 블록을 조절하세요. 집중·타자기 모드와 사용자 단축키도 지원합니다. |
| **필요할 때만 연결** | 파일 기록이 포함된 Git 백업·동기화와 사용자 API 키 또는 로컬 모델을 쓰는 AI Agent(**기본 꺼짐**). [동기화](docs/git-sync.md) · [AI](docs/ai-agent-guide.md) |

<a id="performance"></a>

## 근거를 확인할 수 있는 성능

**Windows release 빌드의 과거 실측 · 2026-11-11.** Intel Core Ultra 5 225U, RAM 약 31 GiB, 문서 크기별 부분 편집 100회. 아래 표는 크기에 따른 **모델 처리 시간**을 비교하며 UI 배치·paint와 GPU 화면 표시를 포함하지 않습니다.

| 혼합 Markdown | 첫 모델 생성 | 편집 P50 | 편집 P95 |
| --- | ---: | ---: | ---: |
| 100 KiB | 10.77 ms | **0.64 ms** | 1.21 ms |
| 300 KiB | 28.67 ms | **2.55 ms** | 3.69 ms |
| 600 KiB | 55.03 ms | **5.81 ms** | 6.86 ms |
| 1 MiB | 96.84 ms | **10.33 ms** | 11.24 ms |

별도의 1 MiB 문서에서 **시스템 키 입력 1080회**를 측정했을 때, 앱 입력 콜백 → 커서 paint는 **P50 26.63 ms / P95 33.14 ms**였습니다. 하드웨어·OS 입력 전달과 GPU 화면 표시는 제외합니다. 이 측정은 v0.7.2 출시 전에 수행했습니다. [측정 방법, 원시 데이터와 재현](docs/performance.md).

## 시작 전에 알아 두세요

- Markdown이 문서의 원본입니다. 지원하지 않거나 바이트 경계가 불확실한 문법은 소스 편집으로 처리합니다. GFM 병합 셀과 이미지 픽셀 자르기는 지원하지 않습니다. [지원 범위와 남은 과제](docs/visual-editing-quality.md).
- 내장 PDF/DOCX는 외부 변환기가 필요 없습니다. 선택한 Pandoc이 실패하면 내장 내보내기로 전환하며 형식별 재현도는 다릅니다. MarkNice 브라우저 작업 공간은 고정 버전의 편집기 외관을 따릅니다. Word 가져오기는 현재 세션에만 적용되고 Markion에 저장되지 않으므로 **Copy MD** 또는 명시적인 Markdown 저장으로 가져와야 합니다. 브라우저 Word와 테마 적용 인쇄 PDF는 네이티브 내보내기와 다릅니다. 해당 작업 공간에는 Markdown/PDF/이미지 가져오기 및 예제 작업이 없습니다.
- 네이티브 창 제목 표시줄은 Markion 브랜드 뒤에 현재 파일 이름을 표시합니다. Windows 설치 버전, 설치된 macOS `.app`, Linux AppImage, Linux DEB/RPM/pacman(`pkexec` 경유)은 Minisign으로 검증한 앱 내 업데이트를 지원하며, 그 외 환경에서는 브라우저 다운로드로 대체됩니다. 업데이트 검증과 OS 코드 서명은 별개입니다.
- **README와 UI 모두 8개 언어**: 영어, 중국어 간체/번체, 일본어, 한국어, 프랑스어, 독일어, 스페인어. **환경 설정 → 일반**에서 언어를 선택하세요.

<a id="recent-updates"></a><a id="new-in-v060"></a><a id="new-in-v061"></a><a id="new-in-v063"></a><a id="new-in-v064"></a><a id="new-in-v065"></a><a id="new-in-v070"></a><a id="new-in-v071"></a><a id="new-in-v072"></a>

## 최근 업데이트

최신 정식 릴리스(**v0.8.3**)의 주요 변경 사항

| 주요 내용 | 글쓰기가 더 편해지는 변화 |
| --- | --- |
| **코드 언어 메뉴** | 시각 편집에서 코드 블록 언어를 검색해 선택(일반 텍스트, Mermaid 포함)하거나 사용자 지정 태그를 입력할 수 있으며, 언어 토큰만 바뀝니다. |
| **Mermaid 소스** | 펜스를 `mmd` 또는 `mermaid-source`로 지정하면 다이어그램 대신 색상이 적용된 소스를 보여줍니다. 바깥 펜스를 백틱 4개로 쓰면 안쪽 펜스까지 포함한 예시를 복사할 수 있습니다. |
| **인라인 코드 줄바꿈** | 하이픈이 있는 인라인 코드는 줄이 바뀌어도 줄마다 배경이 이어지고 글자 간격이 자연스러워 하이픈 주변에 안쪽 여백이나 틈이 생기지 않습니다. |

[v0.8.3 릴리스 노트](docs/release-notes/release-notes-v0.8.3.md) · [모든 릴리스](https://github.com/willmove/markion/releases) · [프로젝트 현황과 검증 기록](docs/project-status.md)

## 빌드와 기여

Markion 소스는 독립 GPUI 프로젝트에서 배포하는 GPUI 0.3.0과 `gpui_platform`을 사용합니다. [GPUI](https://gpui.rs) · [zed-industries/gpui](https://github.com/zed-industries/gpui)

Rustup과 플랫폼별 네이티브 빌드 도구를 설치한 뒤 저장소 루트에서 다음 명령을 실행하세요. Rustup은 `rust-toolchain.toml`에 지정된 버전을 사용합니다. [CI 빌드 설정](.github/workflows/release.yml)

```powershell
cargo run
cargo test --workspace
pwsh ./scripts/check-quality.ps1
```

[사용 안내 / 使用指南](docs/user-guide.md) · [FAQ](docs/faq.md) · [문제 보고](https://github.com/willmove/markion/issues) · [릴리스 절차](docs/release-process.md) · [MIT 라이선스](LICENSE)
