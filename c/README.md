# Tuivory C

**한국어 (기본)** · [English](README.en.md)

C SDK는 재사용할 수 있는 TUI 컴포넌트와 독립 셀 버퍼, 의미별 스타일, 입력 처리를 제공합니다. 앱은 화면 조합·전역 포커스·업무 동작을 결정합니다.

## 앱에서 사용하기

C11 SDK의 `src/tuivory.c`를 `-Iinclude`로 컴파일한 뒤 앱에 링크합니다. 정적 라이브러리로 묶을 때는 `ar`를 사용합니다. 공개 진입점은 `#include "tuivory.h"`입니다.

[다운로드·설치](../docs/installation.md) · [컴포넌트 API](../docs/languages.md) · [그리드 선택·편집](../docs/language-grid.md)

## 소스 예제 실행

저장소를 체크아웃한 디렉터리에서 다음 명령을 실행합니다.

```sh
make build-c
./bin/c/tuivory-linux-* --demo tree --lang ko
```

트리 예제는 `w/s/a/d`와 Enter로 탐색합니다. 비대화형 출력은 `--snapshot`, 표현 비교는 `--ascii`·`--theme`·`--colors`로 선택합니다.

[예제](../docs/examples.md) · [TVR-30](https://leechis7.atlassian.net/browse/TVR-30)
