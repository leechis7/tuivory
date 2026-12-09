# Tuivory 0.12.8 릴리스

**한국어 (기본)** · [English](release-0.12.8.en.md)

TVR-38에서 7개 SDK의 메뉴를 개선했습니다. 메뉴 바와 팝업이 같은 전용 바탕을 쓰며, 12개 팔레트에서 선택 항목과 비활성 항목을 구분합니다.

- 한글 메뉴는 `파일(F)`, 영문 메뉴는 <u>F</u>ile처럼 표시합니다. 그리기·클릭 범위·팝업 위치는 같은 터미널 셀 폭을 기준으로 계산합니다.
- 팝업은 단일선이 기본이며, 앱은 포커스와 독립적으로 이중선을 선택할 수 있습니다. ASCII 모드는 두 설정 모두 ASCII 테두리로 표시합니다.
- 문맥 메뉴는 하위 메뉴에서도 호출 위치를 유지합니다. 앱은 실행 동작을 연결하고 메뉴가 닫히면 포커스를 복원합니다.

로컬에서 출력과 입력을 336가지 조합으로 검사했습니다. [메뉴 API](menus.md) · [검증 기록](evidence/tvr38-menu-results.json) · [한글 메뉴 화면](images/language-python-menu.png)

| 언어 | 설치 |
| --- | --- |
| Go | `go get github.com/leechis7/tuivory/go@v0.12.8` |
| Rust | Cargo Git 의존성의 태그를 `rust/v0.12.8`로 지정합니다. 소스 압축은 `tuivory-0.12.8.crate`입니다. |
| Python | `python -m pip install ./tuivory-0.12.8-py3-none-any.whl` |
| TypeScript/JavaScript | `npm install ./tuivory-0.12.8.tgz` |
| C | `tuivory-c-0.12.8-sdk.tar.gz`를 풀고 `src/tuivory.c`를 `-Iinclude`와 함께 컴파일해 앱에 링크합니다. |
| C++ | `tuivory-cpp-0.12.8-sdk.tar.gz`를 풀고 빌드 경로에 `include/`를 추가해 `tuivory.hpp`를 포함합니다. |
| Java | JDK/JVM 17 이상에서 `tuivory-0.12.8.jar`를 클래스패스에 추가합니다. |

릴리스 파일을 모두 내려받은 디렉터리에서 `sha256sum -c SHA256SUMS`로 무결성을 검증할 수 있습니다. [다운로드](https://github.com/leechis7/tuivory/releases/tag/go/v0.12.8) · [설치 안내](installation.md) · [소스 예제](examples.md)
