<!-- en: a4cba64b -->
# 어댑터 고르기

어댑터는 차의 진단 단자와 컴퓨터나 휴대폰 사이를 잇는 플러그예요. 어떤 것이 맞는지는 **차**와 사용할 **기기**에 따라 달라요.

## 짧은 답

| 내 차 | 맞는 것 |
|---|---|
| 거의 모든 차: 유럽에서는 2001년 이후 가솔린차와 2004년 이후 디젤차, 미국에서는 1996년 이후 | USB, 블루투스, Wi-Fi용 **ELM327** 어댑터, 또는 **OBDLink** |
| 1990년경부터 2004년경의 VW, Audi, Seat, Skoda | **KKL 케이블** (VAG 409.1), FTDI 칩이면 가장 좋음: 모든 제어 장치에 닿아요 |
| F 시리즈 이후(2008년경)의 BMW와 Mini | ELM327 어댑터, 또는 모든 제어 장치를 보려면 **ENET 케이블** |
| BMW E 시리즈, K 라인 쪽 제어 장치용 | K 라인 위치의 **K+DCAN 케이블**, [구형 VW와 BMW 차](Older-VW-and-BMW-cars.md) 참고 |
| 트럭과 버스 | SAE J1939를 아는 어댑터, 또는 원시 CAN 인터페이스 |

| 내 기기 | 되는 것 |
|---|---|
| Windows | 이 페이지의 모든 것 |
| Linux, macOS | J2534를 뺀 모든 것. macOS에서는 USB, Wi-Fi, Bluetooth LE를 권해요 |
| Android | Wi-Fi, 클래식 블루투스, Bluetooth LE, OTG 케이블을 쓰는 USB 어댑터. KKL 케이블은 OTG 어댑터로 읽기만 돼요(0.36에서 추가, 아직 실제 차에서 확인 안 됨). CAN 인터페이스와 ENET은 Wi-Fi로만 돼요 |
| iPhone, iPad | **Bluetooth LE와 Wi-Fi** 어댑터만. Wi-Fi CAN 인터페이스와 ENET도 포함돼요. OBDLink MX+도 돼요 |

전체 표는 [어댑터와 시스템](Adapters-and-systems.md)에 있어요.

## ELM327: USB, 블루투스, Wi-Fi 중 무엇?

- **USB**가 가장 안정적이에요: 페어링도 무선도 없어요. 노트북이라면 첫 번째 선택이에요.
- **Bluetooth LE**는 페어링이 필요 없고, iPhone이 모든 앱에 열어 주는 유일한 블루투스예요.
- **클래식 블루투스**는 저렴한 플러그 대부분이 쓰는 방식이에요. PIN으로 한 번 페어링하는데, 보통 `1234`나 `0000`이에요.
- **Wi-Fi**는 드라이버 없이 어디서나 되지만, 어댑터 네트워크에 연결된 동안에는 기기에서 인터넷이 안 돼요.

## 복제품 주의

저렴한 어댑터 상당수는 버전 1.5나 2.1이라고 하지만, 실제로는 훨씬 오래된 버전의 명령만 알아요. 엔진만 보기에는 충분한 경우가 많아요. 이상한 일이 생기면 전문가 모드의 **어댑터** 페이지가 내 어댑터가 실제로 할 수 있는 것을 시험해 줘요: 어댑터가 *보고하는* 것과 *동작하는* 방식을 비교해요. Caruspex는 어댑터에 아무것도 쓰지 않아요.

<img src="../screenshot-adapter.png" alt="보고된 버전과 실제 버전을 비교하는 어댑터 시험" width="700">

## OBDLink를 살 만한 경우

OBDLink 어댑터에는 ELM327이 하는 모든 것과 그 이상을 아는 STN 칩이 들어 있어요. Caruspex는 이 칩으로 실시간 값을 6개 대신 최대 24개까지 한 번에 요청하고, 일부 모델은 Ford(MS-CAN)와 General Motors(SW-CAN)의 추가 차체 네트워크에도 닿아요.

> iPhone에서는 TestFlight 버전으로 **OBDLink MX+**를 쓸 수 있지만, 실제 제품으로는 아직 시험하지 않았어요. **OBDLink LX는 iPhone의 Caruspex에서 작동하지 않아요.** 클래식 블루투스를 쓰기 때문이에요. OBDLink CX는 Bluetooth LE를 써요.

## 안 되는 것

- 자체 펌웨어를 가진 "HEX-USB" 인터페이스: K 라인을 그대로 통과시키지 않아요.
- K+DCAN 케이블의 D-CAN 모드. Caruspex는 이 케이블의 K 라인 모드만 써요.

다음: [첫 연결](First-connection.md).
