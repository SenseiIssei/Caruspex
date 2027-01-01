<!-- en: 080778ad -->
# 어댑터 고르기

어댑터는 차의 진단 단자와 컴퓨터나 휴대폰 사이를 잇는 플러그입니다. 어떤 것이 맞는지는 **차**와 사용할 **기기**에 따라 다릅니다.

## 짧은 답

| 내 차 | 맞는 것 |
|---|---|
| 거의 모든 차. 유럽은 2001년 이후 가솔린차와 2004년 이후 디젤차, 미국은 1996년 이후, [일본, 중국, 한국](Vehicles-and-coverage.md#japan-china-and-korea)은 그보다 몇 년 뒤 | USB, Bluetooth 또는 Wi-Fi 방식의 **ELM327** 어댑터, 또는 **OBDLink** |
| 1990년경부터 2004년경까지의 VW, Audi, Seat, Skoda | **KKL 케이블** (VAG 409.1). 모든 제어 장치에 접근할 수 있으며, FTDI 칩이 든 것이 가장 좋습니다 |
| F 시리즈 이후(2008년경부터)의 BMW와 Mini | ELM327 어댑터, 모든 제어 장치를 보려면 **ENET 케이블** |
| BMW E 시리즈, K-Line 쪽 제어 장치용 | K-Line 위치로 둔 **K+DCAN 케이블**, [구형 VW와 BMW 차](Older-VW-and-BMW-cars.md) 참고 |
| 트럭과 버스 | SAE J1939를 지원하는 어댑터, 또는 원시 CAN 인터페이스 |

| 내 기기 | 되는 것 |
|---|---|
| Windows | 이 페이지의 모든 것 |
| Linux, macOS | J2534를 뺀 모든 것. macOS에서는 USB, Wi-Fi, Bluetooth LE를 권합니다 |
| Android | Wi-Fi, 클래식 Bluetooth, Bluetooth LE, OTG 케이블에 연결한 USB 어댑터. KKL 케이블은 OTG 어댑터로 읽기만 됩니다(0.36에서 추가, 아직 실제 차에서 테스트하지 않음). CAN 인터페이스와 ENET은 Wi-Fi로만 됩니다 |
| iPhone, iPad | **Bluetooth LE와 Wi-Fi** 어댑터만. Wi-Fi 방식의 CAN 인터페이스와 ENET, 그리고 OBDLink MX+도 됩니다 |

전체 표는 [어댑터와 시스템](Adapters-and-systems.md)에 있습니다.

## ELM327: USB, Bluetooth, Wi-Fi 중 무엇을 고를까

- **USB**가 가장 안정적입니다. 페어링도 무선 연결도 필요 없습니다. 노트북이라면 가장 먼저 추천합니다.
- **Bluetooth LE**는 페어링이 필요 없고, iPhone이 모든 앱에 허용하는 유일한 Bluetooth입니다.
- **클래식 Bluetooth**는 저렴한 어댑터 대부분이 쓰는 방식입니다. PIN으로 한 번 페어링하며, PIN은 보통 `1234`나 `0000`입니다.
- **Wi-Fi**는 드라이버 없이 어디서나 되지만, 어댑터의 네트워크에 연결된 동안에는 기기에서 인터넷을 쓸 수 없습니다.

## 복제품 주의

저렴한 어댑터 상당수는 버전이 1.5나 2.1이라고 하지만, 실제로는 훨씬 오래된 버전의 명령만 압니다. 엔진만 볼 때는 그것으로 충분한 경우가 많습니다. 이상한 일이 생기면 전문가 모드의 **어댑터** 페이지에서 내 어댑터가 실제로 무엇을 할 수 있는지 테스트할 수 있습니다. 어댑터가 *보고하는* 내용과 실제 *동작*을 비교합니다. Caruspex는 어댑터에 아무것도 쓰지 않습니다.

<img src="../screenshot-adapter.png" alt="보고된 버전과 실제 버전을 비교하는 어댑터 테스트" width="700">

## OBDLink를 살 만한 경우

OBDLink 어댑터에는 ELM327의 기능을 모두 갖추고 그 이상도 할 수 있는 STN 칩이 들어 있습니다. 이 칩이 있으면 Caruspex가 실시간 데이터를 한 번에 6개가 아니라 최대 24개까지 요청하며, 일부 모델은 Ford(MS-CAN)와 General Motors(SW-CAN)의 추가 차체 네트워크에도 접근합니다.

> iPhone에서는 TestFlight 버전으로 **OBDLink MX+** 어댑터를 쓸 수 있지만, 실제 제품으로는 아직 테스트하지 않았습니다. **OBDLink LX는 iPhone의 Caruspex에서 작동하지 않습니다.** 클래식 Bluetooth를 쓰기 때문입니다. OBDLink CX는 Bluetooth LE를 씁니다.

## 안 되는 것

- 자체 펌웨어를 쓰는 "HEX-USB" 인터페이스. K-Line을 그대로 통과시키지 않습니다.
- K+DCAN 케이블의 D-CAN 모드. Caruspex는 이 케이블의 K-Line 모드만 씁니다.

다음: [첫 연결](First-connection.md).
