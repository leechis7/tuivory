# 검증 기록

**한국어 (기본)** · [English](README.en.md)

메뉴는 한영 UI·12개 팔레트·Unicode/ASCII를 조합해 7개 SDK에서 총 336가지 조건으로 출력과 입력을 검사했습니다. [TVR-38 검증 기록](tvr38-menu-results.json)

계산·시뮬레이션·실제 단말 확인을 구분합니다. 미확인 항목은 ‘미확인’이라고 기록하며 실제 호스트명·계정·암호·업무 데이터 대신 합성 데이터를 사용합니다.

TVR-28 폴더 정리로 이 기록은 루트 `evidence/`에서 `docs/evidence/`로 옮겼습니다. 기존 기록의 명령·해시·경로는 작성 당시 이력입니다. 로컬 `bin/validation/`, `bin/releases/`, `bin/worktrees/` 자료는 현재 같은 하위 경로의 `.cache/validation/`, `.cache/releases/`, `.cache/worktrees/`에 보관하며 Rust 빌드 출력은 `.cache/rust/`를 사용합니다. 현재 실행 방법은 [개발 안내](../development.md)와 [통합 예제](../examples.md)를 참고하세요.

```text
규칙/컴포넌트 ID:
가이드·테마·어댑터 버전 또는 커밋:
앱/위젯 버전, OS/아키텍처:
테마, 프로필, TERM/COLORTERM, 라이브러리가 보고한 색상 수:
단말 프로그램/버전, 로컬/SSH/tmux 등 경로:
ANSI 팔레트(참조/사용자 변경/미확인), 굵게 설정:
창 크기(열×행), 폰트, 언어:
전제 상태와 재현 순서:
기대 결과 / 실제 결과:
방법: 팔레트 계산 / 위젯 시뮬레이션 / 실제 단말
결과: 통과 / 실패 / 미확인, 예외:
자료 위치, 확인 날짜:
```

## 0.12.6 이후 디자인 가이드 회귀 검사

2026-11-21, Linux ARM64에서 `e2ab5ae`를 기준으로 수정한 소스를 검사했습니다. Go는 `Show()` 이후의 셀, Rust는 Ratatui 출력 버퍼, 나머지 SDK는 Canvas 또는 ANSI 출력을 읽었습니다. 표의 수치는 이 변경에 대한 로컬 검사입니다.

| 대상 | 확인한 동작과 결과 |
| --- | --- |
| 일곱 SDK의 그리드 | SDK마다 12팔레트에서 네 번의 이동·범위 변경, 흑백 8색에서 폭 한 칸의 빈 셀·수정 셀을 확인했습니다. 350개 출력이 통과했습니다. [공통 데이터](../../design/grid-work-cases.json) · [흑백 화면](../images/grid-range-blackwhite-8.png) |
| 탭과 트리 | 높이 1·2·3·5의 탭에서 제목 줄에만 드래그·놓기가 동작했습니다. 트리에서는 말단과 개수 0, 보조 설명, 선택·포커스, 한글 중간에 걸친 가로 이동과 미리보기 행을 검사했습니다. [포인터 사례](../../design/drag-cases.json) · [트리 사용법](../tree.md) |
| 비활성 글자 | 기본 표면 및 다른 배경에서 전경·배경·굵기·Dim·밑줄을 검사했습니다. C·C++·Java는 각각 12팔레트 × 4표면, 총 144개 ANSI 프레임이 통과했습니다. [표면 사례](../../design/surface-cases.json) |
| 터미널 입출력 | Python·JavaScript 예제를 소스에서 실행했습니다. 그리드·문서·문법 강조·확인창·표면·드래그·워크스페이스·트리를 한글 라이트 16색, 영어 흑백 8색 ASCII, 한글 다크 True Color에서 조작했습니다. 48개 PTY 시나리오가 통과했습니다. |

물리 단말의 사용자 팔레트·폰트에 따른 명암은 실측하지 않았습니다. 이 시점의 변경은 로컬 미커밋이며 GitHub CI·배포 전입니다.

## 출발 사례: LazyOra LORA-69

[조사 기록](https://github.com/leechis7/lazyora/blob/a38c46ed7f5d85e1fc8f823ef4bfe6fabfdb17f7/docs/audits/lora-69.md) · [적용·검증 기록](https://github.com/leechis7/lazyora/blob/a38c46ed7f5d85e1fc8f823ef4bfe6fabfdb17f7/docs/audits/lora-69-implementation.md)

67장면×12조합×한영×초기/왕복 3,216프레임을 실제 앱 위젯의 tcell 시뮬레이션으로 비교한 사례입니다. 색상 값 치환이 테마 복원을 깨뜨리고, 폼의 입력 글자색이 읽기 전용 설명을 가리며, ANSI Bold가 선택 셀 대비를 떨어뜨린 문제에서 공통 원칙을 도출했습니다.

이 저장소에 앱의 Oracle 자료형·작업자·DB 시험 환경을 복사하지 않습니다. 앱 전용 캡처 하네스는 LazyOra에 남깁니다. Tuivory의 독립 견본·양 언어 SVG 생성은 [견본 안내](../playground.md), 실제 실행 검사는 `tools/smoke_playground.py`로 제공합니다. 위 양식은 범용 관찰 기록에 사용합니다. 위 사례는 SecureCRT/MobaXterm의 실제 사용자 팔레트 확인 기록이 아닙니다.

## 정적 배포

[Go·Rust·CentOS 7.4 검증](static-build.md): 실제 구형 게스트 커널·외부 정적 앱·한영 UI와 ARM64 로컬 검사.

## 공통 상태·포커스·팝업

[TVR-8 검증](focus.md): 공통 명세·12팔레트·한영 PTY·외부 정적 앱·CentOS 7.4·한영 참조 이미지. 게시 전 로컬 검증 근거이며 원격 게시·CI 결과는 TVR-8 댓글에 따로 기록합니다.

[TVR-9~13 전체 컴포넌트 검증](components.md): 공개 API·행 소스·요청/수명·배치 경계·한영 PTY와 정적 외부 앱.

[TVR-14 오버레이 경계 검증](overlay-drawing.md): Go 공통 API·실제 위젯·Show 이후 출력·외부 정적 import·PTY 결과와 한계.

[0.2.0 릴리스 준비 검증](release-0.2.0.md): 후보 자산·버전·체크섬·정적 빌드·외부 설치·native/구형 커널 실행.

[TVR-17 그리드 로컬 검증](../grid-validation.md) · [정적 산출물·CentOS·소스 해시](grid-options-results.json). 로컬 커밋 전 작업 소스의 검증이며 GitHub에는 미게시입니다.  실제 LazyOra 적용은 별도입니다.

[TVR-7 책임 범위 정정 검증](component-boundary.md): 현재 지원 점검표·호스트 구성 선택·한영 PTY 8개·정적 ELF·CentOS 기본 실행·기존 화면 동일성. 로컬 커밋에 포함하며 GitHub에는 미게시 작업입니다.

[TVR-7 공통 메뉴 검증](menu.md): 공유 계층 탐색·호출 문맥·12팔레트·물리 출력·한영 PTY·외부 import·정적 ELF·CentOS. 메뉴 작업은 미커밋·미게시입니다.

[TVR-7 단일선 메뉴 후속 검증](menu-single-border.md): 메뉴만 포커스 장식을 제거한 Go·Rust 출력·PTY와 한영 이미지.

[TVR-7 영역 이중선·메뉴 단일선 검증](focus-borders.md): Go/Rust 활성/비활성 테두리와 실제 출력·한영 화면.

[TVR-7 컴포넌트 배경 조사](../background-audit.md) · [결과 JSON](background-audit-results.json): Go/Rust 전수 셀 비교·16역할/12팔레트·예제 문맥·의도한 차이 분류.

[TVR-7 배경 수정 검증](background-fix.md): 전수 비교·표면/대비 API·명시적 상태 배경 보존·한영 디자인 가이드와 실제 이미지.

[비활성 상태와 12팔레트 비교](../disabled-states.md): 일반 비활성 접두사 제거, 회색/Dim 전경, 입력 차단과 한영 실행 예제.

[TVR-7 비활성 색상 후속 검증](../disabled-states.md) · [결과 JSON](disabled-colors-results.json): 일반 접두사 제거, 12팔레트 회색/Dim·입력 차단·104개 한영 참조.

[TVR-20 API 지원 상태·중복 정리](../api-lifecycle.md) · [결과 JSON](api-lifecycle-results.json): 미배포 Deprecated 10개·전환 경고/출력/입력 호환·한영 문서 일치·공개 API 영역 점검.
