# 로드맵

**한국어 (기본)** · [English](roadmap.en.md)

## 제품 목표와 경계

Tuivory는 앱이 import하는 **TUI 컴포넌트 라이브러리**입니다. 각 SDK는 공통 컨트롤·스타일·컴포넌트 내부 조작과 설정 가능한 배치 도구를 제공합니다. 앱은 화면 조합·전역 포커스·명령/키·내용·데이터·업무 동작을 결정합니다. 앱에 UI 조합 코드가 있다는 이유로 공통 라이브러리 이전을 요구하지 않습니다. [책임 범위](component-boundary.md).

루트는 언어 중립이며 공통 명세·토큰은 design/, 구현·패키지는 각 언어 디렉터리에 둡니다. 예제는 사용법을 보여주는 호스트이며 필수 화면 템플릿이 아닙니다. 제품 major와 릴리스는 사용자가 결정합니다.

## 지원 패키지와 배포 이력

Go·Rust·Python·TypeScript/JavaScript·C·C++·Java는 각각 독립적으로 가져다 쓸 수 있는 SDK를 제공합니다. Shell은 참조 예제를 제공합니다. 언어별 어댑터와 입력 범위는 컴포넌트 지원표에서 확인합니다. [언어별 지원 범위](languages.md) · [설치](installation.md)

- [0.2.0](release-0.2.0.md)에 Go·Rust의 공통 컴포넌트를 배포했습니다.
- [0.3.0](release-0.3.0.md)에 Go·Rust 계층 메뉴, 커밋 `e34b824`에서 시작한 TVR-17 그리드 옵션, TVR-7의 앱·라이브러리 책임 구분 예제를 배포했습니다.
- [0.12.0](release-0.12.0.md)에 Python·TypeScript/JavaScript·C·C++·Java 패키지를 처음 배포했습니다. [전체 변경 이력](../CHANGELOG.md)

## 후속 작업

공통 컴포넌트 변경은 각 언어의 입력·렌더링 API에 맞게 지원 언어 전체에 적용합니다. 회귀 검사에는 호스트·플랫폼·릴리스 조건을 기록합니다. LazyOra·LazyBeaver 연동, SSH·물리 단말 결과는 해당 환경에서 검증합니다. [TVR 프로젝트](https://leechis7.atlassian.net/browse/TVR) · [컴포넌트 책임 범위](component-boundary.md)
