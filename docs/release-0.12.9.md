# Tuivory 0.12.9 릴리스

**한국어 (기본)** · [English](release-0.12.9.en.md)

TVR-39는 7개 SDK의 메뉴 바를 좁은 창에 맞춥니다. 먼저 항목 사이를 한 칸으로 줄이고, 그래도 공간이 부족하면 이름을 자르지 않고 오른쪽 `>` 메뉴로 옮깁니다. 창을 넓히면 기본 간격과 순서가 복원됩니다.

- 키보드와 마우스로 `>`를 열 수 있습니다. 앱은 `@overflow` 열기 요청과 호출 대상 ID를 기존 메뉴 모델에 전달합니다.
- 일반·문맥·넘침 메뉴 팝업은 이중선이 기본입니다. 단일선도 명시적으로 선택할 수 있습니다.
- LazyOra 라벨을 사용한 Go 검증에서 영문 60열에는 `Help`가 온전히 들어갔고, 52열에서는 넘침 메뉴에서 접근할 수 있었습니다.

[메뉴 API](menus.md) · [검증 기록](evidence/tvr39-menu-overflow-results.json) · [넘침 메뉴 화면](images/menu-overflow.png)

| 언어 | 설치 |
| --- | --- |
| Go | `go get github.com/leechis7/tuivory/go@v0.12.9` |
| Rust | Cargo Git 의존성의 태그를 `rust/v0.12.9`로 지정합니다. 소스 압축은 `tuivory-0.12.9.crate`입니다. |
| Python | `python -m pip install ./tuivory-0.12.9-py3-none-any.whl` |
| TypeScript/JavaScript | `npm install ./tuivory-0.12.9.tgz` |
| C | `tuivory-c-0.12.9-sdk.tar.gz`를 풀고 `src/tuivory.c`를 `-Iinclude`와 함께 컴파일해 앱에 링크합니다. |
| C++ | `tuivory-cpp-0.12.9-sdk.tar.gz`를 풀고 빌드 경로에 `include/`를 추가해 `tuivory.hpp`를 포함합니다. |
| Java | JDK/JVM 17 이상에서 `tuivory-0.12.9.jar`를 클래스패스에 추가합니다. |

릴리스 파일을 모두 내려받은 디렉터리에서 `sha256sum -c SHA256SUMS`로 무결성을 검증할 수 있습니다. [다운로드](https://github.com/leechis7/tuivory/releases/tag/go/v0.12.9) · [설치 안내](installation.md) · [소스 예제](examples.md)
