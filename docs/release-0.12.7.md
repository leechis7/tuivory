# Tuivory 0.12.7 릴리스

**한국어 (기본)** · [English](release-0.12.7.en.md)

일곱 SDK에서 그리드의 현재 셀, 탭의 입력 영역, 트리의 계층과 비활성 글자를 같은 기준으로 표현합니다. [디자인 가이드](design-guide.md)

- **그리드**는 현재 행과 선택 범위를 구분합니다. 흑백 8색처럼 현재 셀과 범위의 배경이 같으면 현재 셀에 `>`를 붙입니다. 수정된 행에는 행 번호 옆에, 수정된 셀에는 값 옆에 `*`를 표시합니다. 한 칸짜리 수정 셀은 `*`를 우선하고 복사하면 원문을 돌려줍니다. [그리드 안내](grid.md)
- **탭**은 그려진 제목 줄에서 클릭, 드래그 시작, 놓기와 가장자리 드래그 스크롤을 받습니다. 한 줄·두 줄 탭은 첫째 줄, 세 줄 이상은 둘째 줄이 제목입니다. [탭 안내](workspace.md#탭)
- **트리**는 말단을 `·` 또는 ASCII `.`로 표시합니다. 이름과 개수 다음에 보조 설명을 배치하며 드래그 미리보기에도 같은 순서를 사용합니다. 가로 스크롤이 한글 중간에 걸려도 글자와 보조 설명의 위치가 맞습니다. [트리 안내](tree.md)
- **비활성 글자**는 기본 표면의 8색에서 `Dim`을 쓰고, 16색 이상에서는 회색 전경을 씁니다. 다른 바탕에 맞춰 보정한 색이 본문이나 표면의 전경과 같아지면 `Dim`을 적용합니다. [비활성 상태](disabled-states.md)

로컬에서 그리드 출력 350개, C·C++·Java의 비활성 색상 출력 144개, Python·JavaScript의 한영 터미널 조작 48개를 확인했습니다. [검증 기록](evidence/README.md#0126-이후-디자인-가이드-회귀-검사)

| 언어 | 설치 |
| --- | --- |
| Go | `go get github.com/leechis7/tuivory/go@v0.12.7` |
| Rust | Cargo Git 의존성의 태그를 `rust/v0.12.7`로 지정합니다. 소스 압축은 `tuivory-0.12.7.crate`입니다. |
| Python | `python -m pip install ./tuivory-0.12.7-py3-none-any.whl` |
| TypeScript/JavaScript | `npm install ./tuivory-0.12.7.tgz` |
| C | `tuivory-c-0.12.7-sdk.tar.gz`를 풀고 `src/tuivory.c`를 `-Iinclude`와 함께 컴파일해 앱에 링크합니다. |
| C++ | `tuivory-cpp-0.12.7-sdk.tar.gz`를 풀고 빌드 경로에 `include/`를 추가해 `tuivory.hpp`를 포함합니다. |
| Java | JDK/JVM 17 이상에서 `tuivory-0.12.7.jar`를 클래스패스에 추가합니다. |

릴리스 파일을 모두 내려받은 디렉터리에서 `sha256sum -c SHA256SUMS`로 무결성을 검증할 수 있습니다. [다운로드](https://github.com/leechis7/tuivory/releases/tag/go/v0.12.7) · [설치 안내](installation.md) · [소스 예제](examples.md)
