# Tuivory TypeScript / JavaScript

**한국어 (기본)** · [English](README.en.md)

TypeScript / JavaScript SDK는 재사용할 수 있는 TUI 컴포넌트와 독립 셀 버퍼, 의미별 스타일, 입력 처리를 제공합니다. 앱은 화면 조합·전역 포커스·업무 동작을 결정합니다.

## 앱에서 사용하기

Node.js 22 이상에서 사용하는 ESM 패키지입니다. JavaScript와 TypeScript 타입 선언을 함께 배포합니다. 공개 진입점은 `import * as ui from "tuivory"`입니다.

[다운로드·설치](../docs/installation.md) · [컴포넌트 API](../docs/languages.md) · [그리드 선택·편집](../docs/language-grid.md)

## 소스 예제 실행

저장소를 체크아웃한 디렉터리에서 다음 명령을 실행합니다.

```sh
npm --prefix javascript install
npm --prefix javascript run build
node javascript/examples/catalog.mjs --demo tree --lang ko
```

TypeScript 컴파일러는 소스 빌드에만 필요합니다. 비대화형 출력은 `--snapshot`, 표현 비교는 `--ascii`·`--theme`·`--colors`로 선택합니다.

[예제](../docs/examples.md) · [TVR-16](https://leechis7.atlassian.net/browse/TVR-16)
