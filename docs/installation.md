# 설치·빠른 시작

**한국어 (기본)** · [English](installation.en.md)

**0.10.1 사용 금지:** [업그레이드·회수 안내](withdrawn-versions.md). 0.10.2 이상을 사용하세요.

소스의 예제 빌드는 0.9.1 TVR-27 변경으로 [언어별 통합 실행파일 하나·호스트 아키텍처 자동 감지](examples.md)를 사용합니다.

현재 버전은 **0.12.8**입니다. Go 1.24+, Rust 코어 1.85+, Rust UI/예제 1.88+가 필요합니다.

## Go

```sh
go get github.com/leechis7/tuivory/go@v0.12.8
```

```go
import "github.com/leechis7/tuivory/go"

styler, err := tuivory.New("dark", "256")
if err != nil { return err }
styler.Button(button)
```

button은 앱이 만든 tview 버튼입니다. Go 모듈은 저장소 루트가 아닌 go/에 있습니다.

## Rust

```toml
[dependencies]
tuivory = { git = "https://github.com/leechis7/tuivory", tag = "rust/v0.12.8", features = ["ratatui"] }
```

Rust는 crates.io 대신 Git 태그로 배포합니다. 모델·토큰만 사용할 때는 ratatui 기능을 생략할 수 있고, 로컬 체크아웃은 rust/를 path 의존성으로 연결합니다.

## Python·TypeScript/JavaScript·C·C++·Java

릴리스 자산에서 패키지를 내려받습니다. 각 언어 안내에서 첫 import 또는 include와 적용 앱 예제를 확인할 수 있습니다. [릴리스 자산](release-0.12.8.md)

| 언어 | 최소 환경 | 내려받은 패키지 설치·사용 |
| --- | --- | --- |
| [Python](../python/README.md) | Python 3.11 | `python -m pip install ./tuivory-0.12.8-py3-none-any.whl` |
| [TypeScript/JavaScript](../javascript/README.md) | Node.js 22 | `npm install ./tuivory-0.12.8.tgz` |
| [C](../c/README.md) | C11 | 압축 해제 `tuivory-c-0.12.8-sdk.tar.gz` · `src/tuivory.c`, `include/tuivory.h` |
| [C++](../cpp/README.md) | C++17 | 압축 해제 `tuivory-cpp-0.12.8-sdk.tar.gz` · `include/tuivory.hpp` |
| [Java](../java/README.md) | Java 17 | `javac -cp tuivory-0.12.8.jar MyApp.java` |

## 예제 실행

릴리스 태그를 체크아웃한 저장소 루트에서 실행합니다:

```sh
make run
make run-rust ARGS="--lang en"
make run-menu-go ARGS="--shadow auto"
make run-menu-rust ARGS="--shadow auto"
```

기본 UI는 한글이고 --lang en으로 영어를 선택합니다. 예제는 DB가 필요 없습니다. 앱이 단말 수명·전역 키·업무 동작을 소유합니다.

## 정적 실행파일

이번 릴리스는 라이브러리 패키지를 제공합니다. Go나 Rust 예제를 소스에서 빌드하는 방법은 [예제 안내](examples.md)를 참고하세요. CentOS 검증은 하지 않습니다.

[API](api/README.md) · [컴포넌트](components.md) · [릴리스](release-0.12.8.md) · [정적 배포](static-build.md)
