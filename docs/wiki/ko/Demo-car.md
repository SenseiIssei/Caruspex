<!-- en: 26a48e48 -->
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
| `random-drive-car` | CAN, 주행 경로와 물리 계산이 무작위이며 수식으로 작성된 자동차 |
| `tank-sim-random-van` | J1850 PWM, 연료 탱크와 주유 과정이 무작위인 밴, 현실적인 잡음 포함. 연료 잔량은 2216C1로만 제공 |
| `tank-sim-random-van-low-noise` | J1850 PWM, 같은 밴, 잡음이 적음 |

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
