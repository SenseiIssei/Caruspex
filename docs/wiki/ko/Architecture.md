<!-- en: 07b6c315 -->
# 구조

Caruspex는 Rust로 된 하나의 Cargo 작업 공간 위에 Tauri 앱을 올린 구조예요. 화면은 시스템의 웹 뷰에서 도는 React와 TypeScript예요. 전체 지도는 [docs/ARCHITECTURE.md](../ARCHITECTURE.md)에 있고, 여기는 개요예요.

```mermaid
flowchart LR
  page["Page<br/>app/src"] -- command --> tauri["Tauri command"]
  tauri -- job --> worker["Worker thread"]
  worker --> protocol["Protocol"]
  protocol --> transport["Transport"]
  transport --> adapter["Adapter"]
  adapter --> car["Car"]
  worker -- events --> page
```

## 핵심 아이디어

- **연결은 스레드 하나가 맡아요.** 워커는 작업을 하나씩 처리해요. 화면은 차를 기다리며 멈추지 않아요.
- **모든 것이 ELM327처럼 보여요.** 랜선, CAN 인터페이스, 데모 차량, 기록 파일은 모두 ELM327처럼 응답하는 형태로 끝나요. 위의 프로토콜은 아래에 무엇이 있는지 신경 쓰지 않아요.
- **차가 필요 없어요.** 데모 차량과 기록 파일은 평범한 전송 계층이라서 모든 테스트가 하드웨어 없이 돌아가요.

## 크레이트

| 크레이트 | 담고 있는 것 |
|---|---|
| `caruspex-link` | 어댑터에 이르는 방법: 시리얼, TCP, 블루투스, K 라인, ELM327 드라이버 |
| `caruspex-net` | 자체 전송 프로토콜을 쓰는 ENET, DoIP, 원시 CAN 인터페이스 |
| `caruspex-j2534` | J2534 드라이버와 32비트 드라이버용 도우미 |
| `caruspex-protocols` | OBD-II, UDS, KWP1281, KWP2000, TP 2.0, BMW K 라인, J1939 |
| `caruspex-data` | 고장 코드, PID, 제어 장치 주소 |
| `caruspex-vehicles` | VIN, 차량 카탈로그, 진단 단자, 치수, 리콜 |
| `caruspex-record` | 기록, 재생, 제조사 값 팩, 문제 보고서 |
| `caruspex-analysis`, `caruspex-advice` | 상태 점검, 중고차 점검, 배터리 시험, 무엇을 할지 안내 |
| `caruspex-demo` | 데모 승용차와 트럭 |
| `caruspex-tune` | 차로 가는 길이 전혀 없는 튜닝 시뮬레이터 |
| `caruspex-pdf` | 작은 PDF 생성기 |
| `caruspex-i18n` | 19개 언어 |
| `caruspex-cli`, `caruspex-dtc`, `caruspex-web` | 명령줄 도구, 코드 조회, 브라우저 버전 |
| `app/src-tauri` | 앱: 창, 워커, 설정, 차고, 업데이트 |

Rust 코드의 관례는 [crates/README.md](../../crates/README.md)에 있어요.

## 클릭 한 번 따라가기

"고장 메모리 읽기"는 `FaultsPage.tsx`에서 `commands.rs`의 `read_faults` 명령을 거쳐 작업으로 워커에 가고, 거기서 `caruspex_protocols::Obd2`와 ELM327 드라이버를 지나 어댑터에 닿아요. 답은 `faults` 이벤트로 돌아와요. 모든 명령과 이벤트는 `app/src/api/contract.ts`에 선언되어 있어요. 일반 브라우저에서는 시뮬레이션한 백엔드가 Rust를 대신해요.

## 작고 빠르게

측정한 수치, 벤치마크, 보호 테스트는 [docs/performance.md](../performance.md)에 있어요.
