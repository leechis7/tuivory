# Tuivory만 import하는 UI 구성

**한국어 (기본)** · [English](ui-facade.en.md)

0.8.0 TVR-26은 `go/ui`, `go/terminal`, `tuivory::ui`, 공통 입력·바이트 span 변환을 제공합니다. [릴리스·설치](release-0.8.0.md) · [공통 규칙](../design/ui-facade.md) · [API 안내](api/README.md).

**0.8.0:** Go UI를 `github.com/leechis7/tuivory/go` 하나로 구성합니다. 기존 하위 경로는 호환용으로 유지합니다. [단일 import·이름 대응](ui-facade.md).

## 제공 경로

| 용도 | Go | Rust |
| --- | --- | --- |
| 공통 모델·컴포넌트 | github.com/leechis7/tuivory/go | tuivory의 forms/text/containers 등 |
| 앱·기존 위젯 | 루트 패키지 (호환: go/ui) | ui::Terminal/Frame, ui::widgets/layout/buffer/style/text 등 |
| 의미별 렌더러 | 루트 New…View | ui::components의 기존 위젯·Styles |
| 이벤트·화면 | 루트 패키지 (호환: go/terminal) | ui::terminal::{event,cursor,terminal,execute,…} |
| 공통 입력·편집 요청 | InputEvent, InputFromKey/InputFromMouse, EditingAction | input::InputEvent, from_key/from_terminal, editing_action |
| 터미널 수명 | tuivory.NewApplication의 Run/Stop/SetScreen | ui::Session, SessionOptions, finish/Drop |

Go는 루트 패키지 하나만 import합니다. 기존 /ui·/terminal 경로도 유지하며 tview/tcell을 직접 import할 필요가 없습니다. Rust 외부 프로젝트는 Cargo 의존성에 **tuivory만** 선언하고 필요한 기능을 켭니다. 기존 루트 API와 `tuivory::ratatui` 경로는 유지합니다. SDK 내부 호환 별칭은 현재 backend의 타입·메서드·trait 정체성을 보존합니다. 0.10.0의 Modal은 반응형 SDK 어댑터이며 이 별칭 규칙의 예외입니다. backend를 바꿔도 기존 코드/ABI가 무조건 유지된다는 의미는 아닙니다.

Rust 기능은 기본 core(1.85+), 그리기용 ratatui(1.88+), 터미널 I/O용 terminal(1.88+)로 나뉩니다. 기존 playground 기능은 terminal을 포함하는 호환 경로입니다. DB·전역 키·클립보드 실행 정책은 앱에 남습니다.

## 플랫폼별 터미널 API — 0.10.2 TVR-26 수정

공개 Go **0.10.1**에서 Windows에 없는 `NewStdIoTty`를 공통 파일이 참조해 루트 import만으로 컴파일이 실패하는 결함을 확인했습니다. 0.10.2에서 생성기를 수정했습니다. 0.10.1은 [사용 금지](withdrawn-versions.md)입니다. 앱 로컬 shim이나 backend 직접 import로 우회하지 않습니다.

| 루트·terminal API | 선언 조건 |
| --- | --- |
| `NewScreen`, `NewConsoleScreen` | 공통. 실제 backend의 지원·오류 의미는 유지 |
| `NewDevTty` | backend의 Unix 계열·Windows·Plan9 구현 |
| `NewStdIoTty`, `NewDevTtyFromDev` | backend의 Unix 계열·Plan9 구현. Windows에는 없음 |
| `NewTerminfoScreenFromTty`, `NewTerminfoScreenFromTtyTerminfo` | `!(js && wasm)` |

일반 앱은 `NewApplication`·`NewScreen`·`NewDevTty` 같은 공통 경로를 사용합니다. 플랫폼 장치를 직접 선택하는 앱 코드도 해당 빌드 조건으로 분리해야 합니다. 표는 backend 선언의 가용성이며 모든 플랫폼의 실행 지원을 검증했다는 뜻은 아닙니다.

생성기는 기존 Linux 심볼 목록을 유지하면서 모든 backend 구현의 `//go:build`·기존 `// +build`·파일명 OS/아키텍처 조건을 합칩니다. 루트와 terminal 모두 조건부 생성 파일을 사용합니다. [심볼 대응](../design/go-facade-symbols.json)의 `build_constraint`에서 조건을 확인할 수 있습니다. Windows 구현과 비 Windows stub처럼 서로 보완하는 선언은 공통 API로 유지합니다.

```sh
python3 tools/check_go_platforms.py          # 6개 OS/아키텍처 소비자 컴파일
python3 tools/check_go_platforms.py --native # 현재 호스트 시뮬레이션 실행
```

검사 앱은 루트 경로만 import합니다. Windows에서 없는 API를 호출할 때 소비자 오류가 나는지도 검사합니다. 산출물은 `.cache/validation/go-platforms/`에만 두며 기본 `bin/` 예제 빌드나 배포 플랫폼을 늘리지 않습니다. [검증 기록](evidence/tvr26-windows-facade-results.json)에서 로컬 교차 컴파일·Linux ARM64 시뮬레이션과 미실행 Windows/macOS 네이티브 CI를 구분합니다. 물리 콘솔·폰트 검증은 별도입니다.

## 기존 Go 코드 전환

```go
import tuivory "github.com/leechis7/tuivory/go"

app := tuivory.NewApplication()
view := tuivory.NewWidgetTextView().SetText("Hello / 한글")
app.SetRoot(view, true)
app.SetInputCapture(func(key *tuivory.EventKey) *tuivory.EventKey {
    if key.Key() == tuivory.KeyCtrlQ { app.Stop(); return nil }
    return key
})
// 함수 안에서 app.Run()의 오류를 처리합니다.
```

루트의 기존 `NewForm/NewButton/NewGrid/NewList/NewTextView/NewTreeView` 의미는 바뀌지 않습니다. 호환 위젯은 아래 이름을 사용하며 반환 타입·콜백·상속 메서드 정체성을 유지합니다. 새 화면은 [공통 컴포넌트](controls.md)를 우선 사용합니다.

| /ui compatibility name | Single root import name |
| --- | --- |
| Button / NewButton | WidgetButton / NewWidgetButton |
| Form / NewForm | WidgetForm / NewWidgetForm |
| Grid / NewGrid | WidgetGrid / NewWidgetGrid |
| List / NewList | WidgetList / NewWidgetList |
| TextView / NewTextView | WidgetTextView / NewWidgetTextView |
| TreeView / NewTreeView | WidgetTreeView / NewWidgetTreeView |
| TreeNode / NewTreeNode | WidgetTreeNode / NewWidgetTreeNode |
| Theme / Styles / GetStyles / SetStyles | WidgetTheme / WidgetStyles / GetWidgetStyles / SetWidgetStyles |

그 밖의 Application·Primitive·Box·InputField·TextArea·Flex·Pages·Table·색상·이벤트·상수·화면은 같은 이름으로 루트에서 제공합니다. 기존 /ui·/terminal import도 유효합니다. 전체 [생성 심볼 대응](../design/go-facade-symbols.json)의 root 및 sdk 필드를 참고하세요.

호환 입력의 Ctrl+C 종료 등 원래 Application 동작은 유지합니다. Ctrl+C를 복사로 쓸 앱은 [controls 예제](../go/examples/controls/main.go)처럼 앱 입력 캡처에서 먼저 처리합니다. 키/마우스/붙여넣기·드래그 전달은 컨테이너가 담당하고 전역 동작은 앱이 선택합니다.

### 전역 설정

패키지 변수는 Go에서 다른 패키지 변수의 별칭으로 만들 수 없습니다. `Borders`/`WidgetStyles`는 시작 시점 값이며 직접 재할당해도 내부 전역이 바뀌지 않습니다. 아래 setter를 **이벤트 루프 시작 전** 사용합니다. 실행 중 동시 전역 변경은 지원하지 않습니다.

```go
theme := tuivory.GetWidgetStyles()
theme.PrimitiveBackgroundColor = tuivory.ColorBlack
tuivory.SetWidgetStyles(theme)
borders := tuivory.GetBorders()
borders.TopLeft = '+'
tuivory.SetBorders(borders)
```

DoubleClickInterval, NewLine, TabSize, DefaultFormFieldWidth/Height도 Get…/Set…로 제공합니다. SemigraphicJoints는 공유 map 항목을 사용할 수 있고 map 교체는 SetSemigraphicJoints로 연결합니다. terminal의 기본값/색 이름 map 등도 시작값 또는 공유 map이며 변수 재바인딩을 backend 전역 재바인딩으로 간주하지 않습니다. 모든 패키지 심볼 대응은 [고정 버전 목록](../design/go-facade-symbols.json)에 기록하며 생성 결과를 CI에서 검사합니다.

## Rust의 단일 의존성

공개 Git 태그를 단일 의존성으로 연결합니다. 로컬 개발은 rust/의 path 의존성도 사용할 수 있습니다.

```toml
[dependencies]
tuivory = { git = "https://github.com/leechis7/tuivory", tag = "rust/v0.8.0", features = ["terminal"] }
```

```rust
use tuivory::{
    input::InputEvent,
    text::TextDocument,
    ui::{Session, Terminal, backend::CrosstermBackend},
    ui::components::{Styles, TextWidget},
    ui::terminal::event::{self, Event, KeyCode, KeyModifiers},
    Theme, ColorProfile,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let session = Session::enter(Default::default())?;
    let mut terminal = Terminal::new(CrosstermBackend::new(std::io::stdout()))?;
    let styles = Styles::new(Theme::Light, ColorProfile::Indexed256)?;
    let mut text = TextDocument::editor("한글 é 😀");
    loop {
        terminal.draw(|f| f.render_widget(
            TextWidget { model: &mut text, styles: &styles, focused: true }, f.area()))?;
        if let Event::Key(key) = event::read()? {
            if key.code == KeyCode::Char('q') && key.modifiers.contains(KeyModifiers::CONTROL) { break; }
            let (action, value) = InputEvent::from_key(key).editing_action();
            text.handle(&action, &value);
        }
    }
    session.finish()?;
    Ok(())
}
```

이 최소 예제의 종료 키는 앱이 정합니다. 실제 paste/mouse/resize/모달·테마 조합은 [Rust controls](../rust/examples/controls/main.rs)에 있습니다. Session은 중복 진입과 다른 컨트롤러가 소유한 raw 모드 진입을 거부하고 초기화 실패·정상 finish·Drop·panic unwind에서 터미널 상태를 정리합니다. 강제 종료/abort는 복원을 보장하지 않습니다. 기존 직접 터미널 수명 코드를 유지할 앱도 SDK의 호환 event/command 경로를 사용할 수 있습니다.

## LazyOra의 fork 제거 경로

Tuivory에서 LazyOra 저장소를 수정하지 않습니다. 다음은 적용 앱에서 **0.8.0 패키지로** 진행할 전환입니다.

| 기존 사용 | SDK 전환 |
| --- | --- |
| tview/tcell 패키지 타입·생성자·상수·콜백 | 루트 패키지와 위 Widget 이름 대응 |
| fork의 Borders.…Focus 여섯 필드와 Box 포커스 그리기 | 공통 PanelView/상태 기반 그리기; Rust는 Styles.panel |
| fork의 TextArea.SetTextStyleFunc 바이트별 스타일 | 공통 Editor/TextView + 호스트 span + SetByteSyntax/set_byte_syntax |
| 표준 TextArea/TextView의 기능을 당장 유지 | SDK ui 호환 위젯, upstream v0.42.0 동작 |
| third_party/tview replace | 확장 사용을 위 경로로 옮긴 뒤 제거하고 앱/테스트를 재검증 |

호환 TextArea는 upstream 타입이며 fork 전용 메서드를 추가한 것으로 주장하지 않습니다. byte 범위가 결합 문자/CJK/이모지 내부를 자르면 변환 오류이며 이전 강조를 보존합니다. 그리기 범위와 원문 UTF-8의 의미를 섞지 않습니다.

```go
err := editor.SetByteSyntax([]tuivory.ByteSyntaxSpan{
    {Start: 0, End: 6, Role: "info"}, // 앱 렉서가 반환한 원문 byte 범위
})
```

Rust는 `text_offsets::ByteSyntaxSpan`, `TextDocument::set_byte_syntax`와 `grapheme_index`를 사용합니다. 강조용 분류는 [선택적 SDK 분석기](syntax.md)도 사용할 수 있습니다. SQL 실행·Vim/Toad 전역 키맵은 앱에 남습니다. 기존 Undo/Redo·원문·마스킹·복사·포커스와 DB 데이터 의미는 적용 앱의 회귀 검사로 확인해야 합니다.

## 검증과 제공 상태

Go 모든 공개 예제와 루트 외부 API 테스트, Rust 모든 예제 및 UI 적합성 테스트에 backend 직접 import가 없는지 `tools/check_ui_facade.py`로 검사합니다. Go 고정 버전 심볼·한영 API 명세·공통 입력/바이트 경계 시나리오, 격리 Go 모듈/실제 패키징 Rust crate의 SDK 전용 외부 프로젝트를 검증합니다. Rust Session은 비TTY 초기화 실패·중복 진입·정상 종료/재진입·panic 복원을 실제 PTY로 검사합니다.

한영 Unicode/ASCII, 12팔레트, 팝업·포커스·선택·Undo/Redo·클립보드 요청·resize 회귀와 ARM64 정적 산출물 검증을 유지합니다. [구현 당시 로컬 검증](evidence/ui-facade-results.json)과 [릴리스 검증 manifest](https://github.com/leechis7/tuivory/releases/tag/go/v0.8.0)를 구분합니다. CentOS 검증은 수행하지 않습니다. Python·TypeScript/JavaScript·C·C++·Java는 독립 API를 제공합니다. [패키지와 설치](languages.md)

[LazyOra의 패키지 심볼 대응 기록](evidence/ui-facade-consumer-map.json)은 first-party Go 소스/테스트를 읽기 전용으로 점검한 결과입니다. 실제 앱 전환·빌드 결과가 아닙니다. 호환 위젯은 upstream의 진단 동작도 유지하므로 비밀값의 표시/진단 보호에는 공통 password 모델을 사용합니다.

[단일 import 후속 로컬 검증](evidence/go-single-import-results.json)은 공개 [0.8.0 릴리스 검증 manifest](https://github.com/leechis7/tuivory/releases/tag/go/v0.8.0)와 구분합니다.

0.9.0 TVR-24 후속의 [선택적 강조 분석기](syntax.md)는 공통 토큰/렌더링과 분리됩니다. 앱 자체 분석기도 연결하며 DB 실행·위험 SQL/트랜잭션 판단은 앱 책임입니다.

0.10.0 TVR-7: [Go 반응형 Modal](modals.md)은 좁은 단말 안에서 긴 버튼을 여러 행으로 배치합니다. Modal은 backend를 내장한 SDK 어댑터이며 원시 별칭 정체성의 예외입니다. 0.10.0에 포함합니다.
