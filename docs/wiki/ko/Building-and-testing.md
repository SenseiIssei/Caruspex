<!-- en: 210e3d1b -->
# 빌드와 테스트

전체 안내는 [CONTRIBUTING.md](../../CONTRIBUTING.md)에 있어요. 이 페이지는 시작을 도와줘요.

## 필요한 것

- Rust {{rust}} 이상, `rustfmt`와 `clippy` 포함
- Node 26과 npm
- 도구용 Python 3.12 (표준 라이브러리만). Windows에서는 `python` 대신 `py -I`라고 쓰세요
- Linux: `sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config`
- Windows: WebView2 런타임 (Windows 10과 11에는 이미 있어요)

## 첫 빌드

```bash
git clone https://github.com/SenseiIssei/Caruspex.git
cd Caruspex
npm --prefix app ci
npm --prefix app run build
cargo run -p caruspex-app -- --demo
```

화면은 앱 안에 함께 빌드되므로, 첫 `cargo` 명령 전과 `app/src`를 바꾼 뒤에는 화면부터 빌드하세요.

## 작업할 때

| 명령 | 결과 |
|---|---|
| `npm --prefix app run dev:app` | 실시간 새로 고침이 되는 앱 |
| `npm --prefix app run dev` | 브라우저에서 화면만, 주소는 `http://localhost:5287/?demo` |
| `cargo run -p caruspex-cli -- read --demo` | 데모 차량으로 명령줄 도구 실행 |
| `python tools/mock_elm327.py --can` | `127.0.0.1:35000`의 시뮬레이션 어댑터 |

내 차고를 깨끗하게 두려면 테스트용 차고를 따로 쓰세요: `CARUSPEX_GARAGE`에 파일을, 또는 `CARUSPEX_PROFILE_DIR`에 폴더를 지정하면 돼요.

## 테스트

어떤 테스트도 차나 어댑터가 필요하지 않아요.

```bash
cargo test --workspace
npm --prefix app test
```

pull request가 통과해야 하는 모든 검사는 명령 하나로 오프라인에서 실행돼요.

```bash
bash tools/check_all.sh
```

실패해도 계속 진행하고 마지막에 실패한 것을 모두 보여 줘요. CI는 Windows, Linux, macOS에서 같은 검사를 돌리고 패키지를 빌드해요.

## 여러분의 pull request

1. 수정 하나 또는 기능 하나를 `main`에 대해 올려요.
2. 무엇을, 왜 바꿨고 어떻게 테스트했는지 적어요: 데모 차량, 기록 파일, 또는 실차.
3. [코드 스타일과 안전 규칙](Code-style-and-safety-rules.md)을 따라요.
4. 기여한 내용은 MIT 라이선스로 공개돼요.
