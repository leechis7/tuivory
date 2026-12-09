# Tuivory Java

**한국어 (기본)** · [English](README.en.md)

Java SDK는 재사용할 수 있는 TUI 컴포넌트와 독립 셀 버퍼, 의미별 스타일, 입력 처리를 제공합니다. 앱은 화면 조합·전역 포커스·업무 동작을 결정합니다.

## 앱에서 사용하기

JDK 17 이상으로 컴파일하고 JVM 17 이상에서 실행합니다. 릴리스 JAR을 앱의 클래스패스에 추가합니다. 공개 진입점은 `import static io.tuivory.Tuivory.*;`입니다.

[다운로드·설치](../docs/installation.md) · [컴포넌트 API](../docs/languages.md) · [그리드 선택·편집](../docs/language-grid.md)

## 소스 예제 실행

저장소를 체크아웃한 디렉터리에서 다음 명령을 실행합니다.

```sh
make build-java
java -jar .cache/packages/java/tuivory-0.12.8.jar --demo tree --lang ko
```

기본 예제는 명령어를 입력한 뒤 Enter를 누릅니다. 앱에서 선택하는 POSIX raw 세션은 OS의 `stty`와 `/dev/tty`를 사용합니다. 비대화형 출력은 `--snapshot`, 표현 비교는 `--ascii`·`--theme`·`--colors`로 선택합니다.

[예제](../docs/examples.md) · [TVR-32](https://leechis7.atlassian.net/browse/TVR-32)
