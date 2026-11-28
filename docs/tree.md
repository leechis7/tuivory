# 공통 Tree 사용법

**한국어 (기본)** · [English](tree.en.md)

Go·Rust·Python·TypeScript/JavaScript·C·C++·Java에서 Tree를 제공합니다. 각 SDK는 계층을 그리고 선택과 탐색 이벤트를 관리합니다. 앱은 노드 데이터와 표시 문구, 실행할 동작을 연결합니다. Go는 기존 tview 노드용 `Styler.Tree`도 제공합니다. [독립 SDK 진입점](languages.md)

## 데이터·상태·이벤트 명세

- 노드는 안정된 고유 ID, 부모 ID(루트는 빈 문자열), 이름·보조 설명·Unicode/ASCII 아이콘·선택적 개수·미로딩 분기 여부를 가집니다. 부모는 자식보다 먼저 제공해야 합니다. 빈/중복 ID, 없는 부모·자기 참조, 깊이 128 초과는 오류입니다. 개수 0과 생략을 구분합니다.
- 노드 데이터와 선택 ID·펼침 ID 집합·세로/가로 스크롤을 분리합니다. 호스트가 상태를 소유하며 테마/프로필 변경은 팔레트만 교체합니다. 입력 포커스는 프레임워크/호스트가 소유합니다.
- `Reconcile`/`reconcile`은 데이터 교체·크기 변경 후 상태를 정리합니다. 숨겨진 선택은 가장 가까운 보이는 부모로, 삭제된 선택은 첫 행으로 이동합니다. 삭제된 펼침 ID를 제거하고 살아 있는 ID는 유지합니다.
- `select`, `expand`, `collapse`, `activate` 이벤트는 호스트가 처리합니다. `Branch`/`branch`인 빈 분기를 펼쳐도 라이브러리는 데이터를 읽지 않습니다. 앱이 자식을 제공한 새 모델로 교체하고 기존 상태를 다시 사용합니다. 클릭에서 펼침 이벤트가 생기면 선택 이벤트 대신 펼침 이벤트 하나를 반환하며 선택 ID도 함께 갱신됩니다.

## 조작과 표현

| 조작 | 결과 |
| --- | --- |
| ↑ / ↓ · Home / End | 보이는 행의 선택 이동, 끝에서 멈춤 |
| PageUp / PageDown | 현재 뷰포트 높이만큼 이동 |
| → | 접힌 분기 펼침, 이미 펼쳐졌으면 첫 자식 이동 |
| ← | 펼친 분기 접기, 아니면 부모 이동 |
| Space | 분기 펼침/접힘 |
| Enter | 선택 ID의 실행 요청; 분기도 자동 실행하지 않음 |
| Alt+← / Alt+→ | 본문 4셀 가로 이동. 선택 표식은 고정 |
| 행 클릭 / 펼침 표시 클릭 | 선택 / 선택 후 펼침·접힘. 즉시 실행하지 않음 |
| 휠 | 선택 한 행 이동, 보이도록 스크롤 |

Rust 위젯은 렌더링만 담당합니다. 예제처럼 키를 `TreeAction`, 내부 뷰포트 좌표를 `Tree::click`에 전달합니다. Go TreeView는 tview 이벤트를 변환하며 `OnEvent`로 앱에 전달합니다. Tab 영역 이동·포커스 정책은 호스트가 결정합니다.

자식은 두 셀 들여씁니다. 접힌 가지는 `▸`, 펼친 가지는 `▾`, 말단 노드는 `·`로 표시하며 ASCII에서는 각각 `>`·`v`·`.`를 사용합니다. ASCII 아이콘이 있으면 표식 뒤에 둡니다. 이름과 선택적 개수를 먼저 그리고, 개수 0도 `(0)`으로 표시합니다. 두 칸 뒤의 보조 설명에는 행 바탕 위에 `hint` 역할을 적용합니다. 선택 행은 맨 앞에 `>`를 두고 보조 설명과 빈칸까지 행 전체에 선택 스타일을 쓰며, 키보드 포커스가 있으면 밑줄을 더합니다. 표시 문자열은 글자 그대로 그리고 제어 문자는 공백으로 바꿉니다.

가로 이동해도 맨 앞 두 셀은 고정합니다. 양쪽 경계에서 한글·이모지 같은 두 칸 글자가 잘리면 걸친 자리는 비워 다음 글자의 열을 보존합니다. 드래그 미리보기도 같은 순서와 스타일로 그리며 펼침 화살표는 미리보기 상태를 따릅니다. 원본 모델에는 기존 선택과 펼침 상태가 유지됩니다. [드래그 규칙](language-drag.md)

## Go 사용

배포판을 설치할 때는 [설치 안내](installation.md)의 Go 모듈 태그를 사용합니다. 로컬 소스의 변경을 적용하려면 Go 모듈의 `replace`에서 해당 체크아웃의 `go/`를 지정합니다.

```go
tree, err := tuivory.NewTree([]tuivory.TreeNode{
    {ID: "root", Name: "Workspace"},
    {ID: "child", Parent: "root", Name: "Example", Secondary: "Details"},
})
if err != nil { return err }
state := &tuivory.TreeState{Expanded: map[string]bool{"root": true}}
document, err := tuivory.CandidateTokens()
if err != nil { return err }
tokens, err := document.Palette("dark", "256")
if err != nil { return err }
palette, err := tuivory.Resolve(tokens)
if err != nil { return err }
view, err := tuivory.NewTreeView(tree, state, palette)
if err != nil { return err }
view.OnEvent = func(event tuivory.TreeEvent) { /* 앱 동작 연결 */ }
```

테마 변경은 `view.SetPalette(palette)`, 데이터 교체는 `view.SetTree(tree)`, ASCII 표시는 `view.ASCII = true`입니다. 팔레트는 body/hint/surface/selection/focus.border를 요구합니다. tview Application이 단말·화면·포커스와 입력 루프를 소유합니다.

## Rust 사용

코어는 Rust 1.85 이상, Ratatui 0.30.2 어댑터는 Rust 1.88 이상입니다. `tuivory = { path = "/path/to/tuivory/rust", features = ["ratatui"] }`로 연결합니다.

```rust
use tuivory::tree::{Tree, TreeNode, TreeState, TreeAction};
use tuivory::ratatui::{Styles, TreeWidget};
use tuivory::{Theme, ColorProfile};

let tree = Tree::new(vec![TreeNode {
    id: "root".into(), name: "Workspace".into(), branch: true,
    ..Default::default()
}])?;
let mut state = TreeState::default();
let event = tree.handle(&mut state, TreeAction::Right, 10);
let styles = Styles::new(Theme::Dark, ColorProfile::Indexed256)?;
let mut widget = TreeWidget::new(&tree, &styles)?;
widget.focused = true;
// frame.render_stateful_widget(widget, inner_rect, &mut state);
```

`Tree::new`의 구조 오류는 String, 스타일 오류는 `tuivory::Error`입니다. 호스트 함수에서 `Result<_, Box<dyn std::error::Error>>` 등으로 처리할 수 있습니다. `TreeWidget::new`는 필요한 surface/hint/selection 역할을 검사합니다. 패널 테두리는 `Styles::block`으로 그리고 그 내부 좌표를 위젯과 클릭에 전달합니다.

## 실행·검증

```sh
make run-tree-go ARGS="--lang ko"
make run-tree-rust ARGS="--lang en --ascii"
make test check
make test-rust-ui check-rust-ui
python3 tools/check_go_module.py
python3 tools/check_rust_module.py --ratatui
```

두 예제 모두 F2 테마, F3 색상 프로필, F4 Unicode/ASCII 전환, Tab 포커스 비교, Ctrl+Q 종료를 지원합니다. 기본 언어는 한국어입니다. 실행 소스는 `go/examples/tree/`, `rust/examples/tree/`이며 제품 바이너리의 기본 빌드 대상을 늘리지 않습니다.

![한국어 Rust Tree 참조 화면](images/tree-dark.svg)

이미지는 실제 Rust 예제를 Ratatui TestBackend 120×28에 그린 참조 SVG이며 원격 단말 캡처가 아닙니다. `cargo run --manifest-path rust/Cargo.toml --features playground --example tree -- --lang ko --colors truecolor --snapshot docs/images/tree-dark.svg`로 재생성합니다. Go 화면 캡처로 해석하지 않습니다.

SDK 테스트는 공통 탐색 이벤트와 안정 ID를 확인합니다. 렌더러에서는 Unicode·ASCII 말단 표식, 보조 설명 앞의 개수 0, 선택 행 포커스와 두 칸 글자 중간의 가로 스크롤을 검사합니다. 프레임워크 테스트 버퍼와 독립 SDK의 캔버스에서 지정 팔레트의 출력을 확인합니다. [공통 탐색 사례](../design/tree-navigation.json) · [언어별 Tree 참조 화면과 캡처 시점](languages.md#tree-참조-화면)

0.10.0 TVR-18: [Go/Rust 탭·트리 드래그 앤 드롭](drag-drop.md)은 기본 끄기이며 앱 승인 후 불변 모델 적용, 영역 밖 캡처·취소·키보드 대안을 제공합니다. 0.10.0부터 제공합니다.
