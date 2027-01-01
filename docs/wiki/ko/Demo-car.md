<!-- en: cf380211 -->
# 데모 차량

데모 차량은 Caruspex에 내장되어 있어요. 뒤에 시뮬레이션 차가 달린 시뮬레이션 어댑터라서, 차나 어댑터, 인터넷 없이도 모든 페이지를 써 볼 수 있어요.

## 시작하기

- 앱에서: **연결**, 그다음 **데모 차량**.
- 터미널에서: `caruspex --demo`, 또는 명령줄 도구로 `caruspex_cli read --demo`.

## 무엇을 흉내 내나요

- 시동을 걸고 공회전하며 예열한 뒤 가속, 정속, 제동, 정차하는 주행을 반복하는 CAN 방식의 최신 가솔린차.
- 저장된 고장과 대기 중인 고장, 프리즈 프레임, 준비 상태, 부품 검사가 있는 엔진 및 변속기 제어 장치.
- 실제 차처럼 UDS로만 응답하는 ABS, 에어백, 계기판, 공조 장치.
- 지우기: 현실과 똑같이 고장이 사라지고 준비 상태 모니터가 0부터 다시 시작해요.
- SAE J1939를 쓰는 제어 장치 5개짜리 트럭.
- KKL과 BMW 페이지용으로 포트 목록에 시뮬레이션 차가 있어요: Audi A2, BMW E46, BMW E60.

차는 지어낸 것이에요. 여기의 고장과 값은 실제 어떤 모델과도 관련이 없어요.

## 개발자용

| 스위치 | 하는 일 |
|---|---|
| `CARUSPEX_DEMO_ADAPTER=obdlink-mx` 또는 `obdlink-ex` | 데모 어댑터가 추가 네트워크를 갖춘 OBDLink처럼 응답해요 |
| `CARUSPEX_DEMO_UNPLUG=<seconds>` | 그 시간이 지나면 케이블이 뽑힌 것처럼 되어, 연결이 끊긴 모습을 볼 수 있어요 |

실제 세션도 같은 방식으로 재생할 수 있어요. [기록](Reports-and-recordings.md#recordings)을 참고하세요.

## 데모 차량의 시계

`--demo-clock`으로 시작하면 앱이 데모 차량이나 기록을 제어할 수 있는 하나의 시계 위에서 실행합니다. 이 옵션이 없으면 앱은 이전과 같이 동작합니다. 이렇게 시작한 인스턴스는 실제 어댑터나 네트워크 연결을 제공하지 않습니다.

```bash
caruspex --demo-clock
caruspex --demo-clock --demo-vehicle j1850-vpw@7 --demo-rate 2
caruspex --demo-clock --replay drive.jsonl --replay-pacing realtime
```

차량이나 기록은 `--demo-vehicle`, `--demo`, `--demo-pack` 또는 `--replay`로 고르거나, `--demo-config`로 지정한 시작 구성 파일에서 고릅니다. **연결** 페이지에는 그 하나만 제공됩니다. 연결을 끊어도 메모리에 남아 있으므로, 다시 연결하면 같은 실행을 현재 시간에서 이어 갑니다.

제목 표시줄은 실행 시간을 보여 줍니다. 이것을 누르면 시간 제어 패널이 열리며, 열려 있는 동안 시계가 일시 정지됩니다. 패널은 사전 설정과 시간 설정을 보여 주고 다음을 제공합니다.

- 속도: 숫자 입력란, 버튼 0.25, 0.5, 1, 2, 10, 그리고 **가능한 한 빠르게**;
- **일시 정지**와 **재개**;
- 초 단위로 또는 실행 시간까지 빨리 감기, 도중에 있는 모든 이벤트를 실행합니다;
- 초 단위 건너뛰기, 사이의 이벤트를 실행하지 않고 앞으로 이동하며 시뮬레이션을 왜곡합니다.

| 옵션 | 하는 일 |
|---|---|
| `--demo-rate <r>` 또는 `--demo-rate max` | 시작 속도, 또는 가능한 한 빠르게 |
| `--demo-preset <name>` | `realistic`, `measure`, `deterministic`, `detailed-instant`, `collapsed`, `sequencing-only` 중 하나 |
| `--demo-sim-latency none\|grouped\|per-item` | 시뮬레이터가 응답에 시간을 표시하는 방식 |
| `--demo-app-processing real\|encoded\|zero` | 앱 처리에 측정한 시간, 고정 시간 또는 시간 없음 |
| `--demo-idle paced\|skip` | 유휴 시간을 기다리거나 다음 이벤트로 바로 이동 |
| `--demo-start-date <date>` | 실행 시간 0의 달력 날짜 |
| `--demo-script <file>` | 지정한 실행 시간에 테스트 하네스 명령 실행 |
| `--demo-record-costs <file>` | 실제 처리 모드에서 측정한 처리 시간을 파일에 쓰기 |
| `--demo-log-scheduling` | 시뮬레이터의 스케줄링 로그 기록 |
| `--demo-debug-clock-events` | 앱 시계 디버깅 전용: 모든 시계 이벤트 전송. 출력이 매우 많고 대량의 데이터를 생성합니다. 기본적으로 꺼져 있음 |
| `--replay-pacing realtime\|fast` | 기록의 시작 재생 방식 |

명령줄 도구는 `caruspex_cli log --demo-clock --demo-script <file>`로 같은 테스트 하네스 스크립트를 실행하고 `--demo-record-costs <file>`로 비용을 기록합니다. 창이 없으므로 시간 제어 패널을 조작하는 스크립트 명령을 거부합니다. 스크립트 명령이 실패하면 명령줄 도구는 오류와 함께 중지됩니다.

앱은 일반적으로 `demo_clock` 이벤트를 보내지 않습니다. 화면은 시계의 현재 상태를 초당 5회 읽습니다. `--demo-debug-clock-events` 또는 `--demo-config` 시작
설정 파일의 `"debug_clock_events": true`는 시계가 잘못 동작하는 원인을 찾을 때만 사용하세요. 이 디버깅 모드는 출력이 매우 많고 대량의 데이터를 생성합니다. 기본적으로 꺼져
있습니다. 명령줄 도구는 같은 설정 필드를 허용하지만 시계 이벤트를 기록하지 않습니다.

기록을 재생하는 동안 같은 패널이 회차 번호를 보여 줍니다. 실시간 재생은 속도 1로, 빠른 재생은 가능한 한 빠르게 진행되며, 다른 속도도 고를 수 있습니다. 기록은 시계를 설정하지 않습니다. 기록의 응답은 실행 시간 위에 예약되며, 한 회차가 끝나면 다음 회차가 시작됩니다.

## 차량 팩

데모는 내장 차량 대신 차량 팩을 불러올 수 있어요. 차량 팩은 차 한 대를 설명하는 JSON 파일이에요. 프로토콜, 제어 장치, 값, VIN, 고장이 들어 있어요. Caruspex를 시험하거나 그 위에 무언가를 만드는 사람을 위한 거예요.

**연결** 페이지에서 데모 차량을 고른 다음, 그 아래 목록에서 팩을 고르세요. **시드** 칸에는 숫자나 `random`을 넣어요. 같은 시드를 쓰면 같은 실행이 반복돼요.

| 내장 팩 | 설명 |
|---|---|
| `j1850-pwm-no-vin` | J1850 PWM, VIN 없음, 연료량은 제조사 자체 요청으로만 읽힘 |
| `j1850-vpw` | J1850 VPW, VIN과 연료량 있음 |
| `iso9141-no-vin` | ISO 9141-2, VIN 없음, 값 몇 개만 있음 |
| `can29-two-units` | 29비트 CAN, 두 장치가 같은 요청에 응답 |
| `kwp-fast` | 고속 초기화를 쓰는 KWP2000 |
| `multi-ecu-legacy` | J1850 VPW, 두 장치의 응답이 충돌 |
| `refuel-and-disconnect` | 정해진 시각에 연료가 채워지고 연결이 끊김 |
| `intermittent-faults` | 우연히 생기는 고장과 무응답 |
| `wrong-fuel-sender` | CAN, 실제 잔량이 50 %일 때 75 %로 표시하는 연료 센서, 출렁임 포함, 연료 소비율은 015E |

### 페이지 없이 팩 시작하기

| 명령줄 | 앱 | 하는 일 |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | 내장 팩이나 파일을 불러옴 |
| `--demo-seed <number or random>` | `CARUSPEX_DEMO_SEED=<number or random>` | 시드를 정함 |
| `--accept-pack-problems` | `CARUSPEX_DEMO_PACK_ACCEPT_PROBLEMS=1` | 팩의 작은 실수를 고치고 목록으로 보여 줌 |

### 직접 만든 기록으로 팩 만들기

`caruspex_cli pack-from-recording <recording> -o <pack.json>`은 [기록](Reports-and-recordings.md#recordings)을 기록한 차처럼 응답하는 팩으로 바꿔요.

- VIN, 일련번호, 정비소 코드, 주소는 지어낸 값으로 바뀌어요. `--include-vin`을 붙이면 그대로 남아요.
- 요약에는 바뀐 값이 모두 원래 값과 나란히 표시돼요. 혼자만 보세요.
- 이미 있는 파일은 `--force`를 붙일 때만 덮어써요. 기록은 절대 바뀌지 않아요.

### 팩 작성하기

- **값**은 고정하거나, 내장된 주행을 따르게 하거나, 램프, 곡선, 계단, 시퀀스, 노이즈로 만들 수 있어요. `sequence`는 읽을 때마다 다음으로 넘어가고, `repeat`가 false이면 마지막 값에 머물러요.
- **이벤트**는 정해진 시각(`at_s`), 일정 횟수의 요청 뒤(`at_request`), 또는 우연히(`chance_per_request`, `rate_per_minute`, `cooldown_s`, `max_times`, `after_s`, `before_s`로 제한) 일어나요. 연결을 끊거나, 장치를 무응답으로 만들거나, 장치의 고장을 바꿔요.
- **충돌**: `collision`을 쓰면 응답이 `data_error`, `garbled`, `duplicate` 중 하나로 도착해요.
- 이벤트로 **끊긴 뒤에** 다시 연결하면 같은 실행이 이어져요. 직접 연결을 끊거나 다른 팩이나 시드를 고르면 처음부터 다시 시작해요.
- **실행 반복하기**: 시간에 따라 일어나는 이벤트는 느린 컴퓨터에서 다른 요청에 걸릴 수 있어요.
- **제한**: 파일은 최대 1 MB예요. 알 수 없는 필드, 서로 순환해서 참조하는 값, 16개가 넘는 값의 연쇄는 거부돼요. 모든 실수는 위치와 함께 알려 줘요. 예: `signals.fuel.then[1].clamp`.
