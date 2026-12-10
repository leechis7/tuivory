# 독립 언어 메뉴·문맥 메뉴 API

**한국어 (기본)** · [English](language-menu.en.md)

TVR-15·16·30·31·32의 구현입니다. Python·TS/JS·C·C++·Java가 각 언어의 메뉴를 직접 구현합니다. 다른 Tuivory 구현·FFI/JNI·서브프로세스 엔진을 호출하지 않으며 0.12.0에서 제공합니다.

## API와 소유권

| 기능 | Python | TS/JS | C | C++ | Java |
| --- | --- | --- | --- | --- | --- |
| 항목·모델 | `MenuItem`, `Menu` | 동일 | `TuiMenuItem`, `tui_menu_new` | `MenuItem`, `Menu` | `MenuItem`, `Menu` |
| 원본 갱신 | `set_items` | `setItems` | `tui_menu_set_items` | `set_items` | `setItems` |
| 열기·닫기 | `open/close/back` | 동일 | `tui_menu_open/close/back` | 동일 | 동일 |
| 조작·클릭 | `handle/click/click_id` | `handle/click/clickId` | `tui_menu_handle/click/click_id` | Python과 동일 | TS와 동일 |
| 행·출력 | `layout/draw` | 동일 | `tui_menu_layout/draw` | 동일 | 동일 |
| 메뉴바 | `bar_layout/handle_bar/bar_click/draw_bar` | `barLayout/handleBar/barClick/drawBar` | `tui_menu_bar_layout/handle_bar/bar_click/draw_bar` | Python과 동일 | TS와 동일 |
| 팝업 출력 | `draw_popup` | `drawPopup` | `tui_menu_draw_popup` | `draw_popup` | `drawPopup` |
| 팝업 앵커(0.12.8) | `popup_anchor(bar, source)` | `popupAnchor(bar, source)` | `tui_menu_popup_anchor(menu, bar, source)` | `popup_anchor(bar, source)` | `popupAnchor(bar, source)` |
| 위치 계산 | `menu_placement` | `menuPlacement` | `tui_menu_placement` | `menu_placement` | `menuPlacement` |

`MenuItem`은 `id/parent/label/secondary/shortcut/mnemonic/icon/ascii_icon/disabled/separator`를 가집니다. Java의 ASCII 아이콘은 `asciiIcon`입니다. 원본은 복사하며 갱신은 안정 ID를 기준으로 현재 경로와 탐색 후보를 보존합니다. 열린 상위 항목이 삭제·재배치·비활성화되거나 자식을 잃으면 `close` 이벤트를 반환합니다. 잘못된 갱신은 기존 상태를 보존합니다.

ID는 비어 있지 않고 고유해야 하며 `@`로 시작할 수 없습니다. 부모 누락·순환·구분선의 자식·형제 사이 중복 단축 문자는 거부합니다. 단축 문자는 ASCII 영문/숫자 하나이며 대소문자를 구분하지 않습니다. 최대 10,000항목·32단계입니다.

C는 `tui_menu_free`로 해제합니다. `tui_menu_title`의 문자열은 `tui_string_free`로 해제합니다. 항목·행·이벤트의 문자열은 메뉴가 소유하며 관련 변경/다음 layout/해제 전에만 사용합니다. 실패는 생성 시 `NULL`, 나머지는 `TuiResult` 또는 이벤트의 `result`로 확인합니다. C++는 값과 RAII, 나머지는 해당 런타임의 소유권을 따릅니다.

## 조작과 앱의 책임

`open(id, return_id)`로 메뉴바의 가지를 열고, 빈 ID로 문맥 메뉴의 최상위를 엽니다. TS/Java의 인수 이름은 `returnId`입니다. `handle(action, text, height)`는 `next/previous/first/last/page_down/page_up`, 방향키·Home/End 별칭, `activate/right`, `back/left/cancel`, `mnemonic`을 받습니다. 비활성 항목과 구분선은 이동·클릭·실행에서 제외합니다. 하위 메뉴에는 뒤로 행을 제공합니다.

메뉴는 **선택·열림 상태**로 표현하며 영문 단축문자만 밑줄로 표시하며 별도의 포커스 장식이나 커서를 그리지 않습니다. 메뉴바 탐색과 클릭은 `open_request`를 반환하며, 앱이 실제 호출 위치를 넣어 `open`합니다. 실행은 `activate`와 항목 ID·복귀 ID를 반환하고 메뉴를 닫습니다. 앱이 업무 동작과 [Focus](language-focus.md) 범위의 열기/닫기를 연결합니다. 전역 F10·Escape 정책, 화면 전체, 메뉴 내용, 외부 클릭의 닫기 승인도 앱이 결정합니다.

팝업 그리기 함수는 클릭 판정에 사용할 내용 영역을 반환합니다. 기본 여백은 한 칸이며 좁은 창에서는 줄입니다. C와 Java는 여백을 명시합니다. 아래 다섯 SDK는 0.12.8부터 메뉴 전용 색·한글 괄호 및 영문 밑줄 단축문자·선택형 이중선을 제공합니다. 0.12.7까지의 패키지는 기존 색, 단축문자 앞 공백, 단일선을 사용합니다.

SDK | 팝업 단일선 설정
--- | ---
Python | `menu.draw_popup(canvas, area, title, border="single")`
TypeScript / JavaScript | `menu.drawPopup(canvas, area, title, 1, false, "single")`
C | `tui_menu_draw_popup_with_border(menu, canvas, area, title, 1, false, TUI_MENU_BORDER_SINGLE, &content)`
C++ | `menu.draw_popup(canvas, area, title, 1, false, MenuBorder::Single)`
Java | `menu.drawPopup(canvas, area, title, 1, false, MenuBorder.SINGLE)`

0.12.9는 이중선이 기본입니다. 단일선을 지정하면 0.12.8과 같은 기본 모양을 사용할 수 있습니다. 테두리 설정은 포커스와 독립적이고 ASCII 모드에서는 두 설정 모두 ASCII 테두리가 됩니다. 메뉴가 빈칸까지 채우고 일반·선택·비활성을 공통 색으로 구분합니다. 메뉴 바 팝업은 현재 항목의 셀 범위, 문맥 팝업은 호출 위치에 맞춥니다. [메뉴 동작](menus.md) · [선택적 그림자](language-popups.md)

위치 계산은 anchor 아래를 우선하고 공간이 부족하면 위로 뒤집은 뒤 viewport 안으로 제한합니다. 크기를 다시 계산하면 최신 반환 영역으로 클릭 좌표도 갱신해야 합니다. 긴 항목은 `~`로 생략하고 단축키·하위 메뉴 표시는 오른쪽에 배치합니다. 메뉴바는 넘침 화살표와 선택 항목 가시성을 제공합니다.

창이 좁아지면 메뉴 바는 항목 사이 여백을 먼저 한 칸으로 줄입니다. 그래도 공간이 모자라면 남은 메뉴를 `>`로 열 수 있고 메뉴 바에는 온전한 라벨만 남습니다. `>` 클릭이나 메뉴 바의 `overflow` 동작은 ID가 `@overflow`인 `open_request`를 반환합니다. 앱은 이 ID와 실제 복귀 대상을 기존 `open` 호출에 넘기고 메뉴 바 앵커로 팝업을 배치합니다. 창을 다시 넓히면 원래 여백과 순서가 복원됩니다. 이미 열린 넘침 메뉴는 닫히거나 항목 원본이 갱신될 때까지 열 당시 항목을 유지합니다. 예제는 `>` 키도 같은 동작에 연결합니다. 이 변경은 0.12.9부터 사용할 수 있습니다.

넘침 팝업의 제목은 Python의 `overflow_opened`, TS/JS의 `overflowOpened`, C의 `tui_menu_overflow_opened`, C++의 `overflow_opened()`, Java의 `overflowOpened()`를 참고해 지정할 수 있습니다.

## 실행 예제와 검증

언어별 통합 예제에서 `--demo menu` 또는 `--demo context-menu`를 선택합니다. `--lang ko|en --theme dark|light|blackwhite --colors 8|16|256|truecolor --ascii`를 공통으로 제공합니다. Python·JS·C·C++ 예제는 F10 토글·Shift+F10·우클릭 위치의 문맥 메뉴·방향키·Enter·Escape를 연결합니다. Java는 일반 JVM 줄 입력으로 `down`, `activate`, `cancel`, `f10`, `context 52 14`, `insert Z`, `quit`을 Enter로 실행합니다. Java 줄 입력을 raw 마우스 지원으로 표현하지 않습니다.

메뉴와 문맥 메뉴 예제는 기본 이중선을 사용합니다. 예제의 `+`는 팝업 호출 위치입니다. 열린 동안 배경 편집기에 입력/클릭을 전달하지 않으며 닫으면 편집기의 실제 커서를 복원합니다. 팝업 아래 두 칸 문자 배경은 테두리 양쪽 클리핑을 검사하기 위한 DB 없는 데이터입니다.

[공유 메뉴 사례](../design/menu-cases.json), 잘못된 원본의 원자성, 좁은 행·메뉴바·위치, 12팔레트, C/C++ 메모리 검사·정적 외부 적용 앱·JAR·wheel/npm과 실제 PTY 출력을 검사합니다. [검증 기록](evidence/language-menu-results.json)은 로컬·CI·dev 병합·제품 게시를 구분합니다.

C·C++·Java 캡처는 비활성 항목 색상이 바뀌기 전 화면입니다. Python·JavaScript의 메뉴바·팝업 화면에서 열린 메뉴 항목의 현재 색상을 확인할 수 있습니다. [비활성 상태 가이드](disabled-states.md)

| 언어 | 메뉴바·팝업 | 문맥 메뉴 |
| --- | --- | --- |
| Python | ![Python 메뉴](images/language-python-menu.png) | ![Python 문맥 메뉴](images/language-python-context-menu.png) |
| JavaScript | ![JS 메뉴](images/language-javascript-menu.png) | ![JS 문맥 메뉴](images/language-javascript-context-menu.png) |
| C | ![C 메뉴](images/language-c-menu.png) | ![C 문맥 메뉴](images/language-c-context-menu.png) |
| C++ | ![C++ 메뉴](images/language-cpp-menu.png) | ![C++ 문맥 메뉴](images/language-cpp-context-menu.png) |
| Java | ![Java 메뉴](images/language-java-menu.png) | ![Java 문맥 메뉴](images/language-java-context-menu.png) |

[독립 언어 지원](languages.md) · [API](api/README.md) · [예제](examples.md)
