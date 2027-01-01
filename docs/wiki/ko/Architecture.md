<!-- en: db23fa71 -->
# 구조

Caruspex는 하나의 Rust Cargo 작업 공간 위에 Tauri 앱을 올린 구조입니다. 화면은 React와 TypeScript로 만들었고 시스템의 웹 뷰에서 실행됩니다. 전체 지도는 [docs/ARCHITECTURE.md](../ARCHITECTURE.md)에 있으며, 이 페이지는 개요입니다.

```mermaid
flowchart TD
  page["페이지<br/>app/src"] -- 명령 --> tauri["Tauri 명령"]
  tauri -- 작업 --> worker["워커 스레드"]
  worker --> protocol["프로토콜"]
  protocol --> transport["전송 계층"]
  transport --> adapter["어댑터"]
  adapter --> car["차량"]
  worker -- 이벤트 --> page
```

## 기본 개념

- **연결은 스레드 하나가 맡습니다.** 워커는 작업을 하나씩 처리합니다. 화면은 차를 기다리느라 멈추지 않습니다.
- **모든 것이 ELM327처럼 보입니다.** 네트워크 케이블, CAN 인터페이스, 데모 차량, 기록은 모두 ELM327처럼 응답하는 형태로 맞춰집니다. 상위 프로토콜은 그 아래에 무엇이 있는지 알 필요가 없습니다.
- **차가 필요 없습니다.** 데모 차량과 기록도 일반적인 전송 계층이므로 모든 테스트가 하드웨어 없이 실행됩니다.

## 크레이트

| 크레이트 | 담고 있는 것 |
|---|---|
| `caruspex-link` | 어댑터에 연결하는 방법: 시리얼, TCP, Bluetooth, K-Line, ELM327 드라이버 |
| `caruspex-net` | ENET, DoIP, 원시 CAN 인터페이스와 자체 전송 프로토콜 |
| `caruspex-j2534` | J2534 드라이버와 32비트 드라이버용 도우미 |
| `caruspex-protocols` | OBD-II, UDS, KWP1281, KWP2000, TP 2.0, BMW K-Line, J1939 |
| `caruspex-data` | 고장 코드, PID, 제어 장치 주소 |
| `caruspex-vehicles` | VIN, 차량 카탈로그, 진단 단자, 치수, 리콜 |
| `caruspex-record` | 기록, 재생, 제조사 값 팩, 문제 보고서 |
| `caruspex-analysis`, `caruspex-advice` | 상태 점검, 중고차 점검, 배터리 테스트. 무엇을 할지 안내 |
| `caruspex-demo` | 데모 승용차와 트럭 |
| `caruspex-tune` | 차에 접근하는 경로가 전혀 없는 튜닝 시뮬레이터 |
| `caruspex-pdf` | 작은 PDF 생성기 |
| `caruspex-i18n` | 20개 언어 |
| `caruspex-mcp`, `caruspex-local` | AI 프로그램용 서버, 그리고 그 서버와 열려 있는 앱 사이의 연결 |
| `caruspex-cli`, `caruspex-dtc`, `caruspex-web` | 명령줄 도구, 코드 조회, 브라우저 버전 |
| `app/src-tauri` | 앱: 창, 워커, 설정, 차고, 업데이트 기능 |

Rust 코드의 작성 규칙은 [crates/README.md](../../crates/README.md)에 있습니다.

## 클릭 한 번 따라가기

"고장 메모리 읽기"는 `FaultsPage.tsx`에서 `commands.rs`의 `read_faults` 명령을 거쳐 작업으로 워커에 전달되고, 거기서 `caruspex_protocols::Obd2`와 ELM327 드라이버를 지나 어댑터로 갑니다. 답은 `faults` 이벤트로 돌아옵니다. 모든 명령과 이벤트는 `app/src/api/contract.ts`에 선언되어 있습니다. 일반 브라우저에서는 시뮬레이션한 백엔드가 Rust를 대신합니다.

## 작고 빠르게

측정한 수치, 벤치마크, 성능 저하를 막는 테스트는 [docs/performance.md](../performance.md)에 있습니다.
