<!-- en: 9e3b9051 -->
# 어댑터와 시스템

## 시스템별로 되는 어댑터

| 어댑터 | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| USB로 연결한 ELM327 또는 OBDLink | 예 | 예 | 예 | 예, OTG 케이블 사용 | 아니요 |
| Bluetooth LE | 예 | 예 | 예 | 예 | 예 |
| 클래식 Bluetooth | 예 | 예 | macOS가 시리얼 포트를 제공하는 경우만 | 예 | 아니요 |
| Wi-Fi | 예 | 예 | 예 | 예 | 예 |
| KKL 케이블 (K-Line) | 예 | 예 | 예 | 읽기만, OTG 케이블 사용 | 아니요 |
| K+DCAN 케이블 (K-Line) | 예 | 예 | 예 | 아니요 | 아니요 |
| ENET 케이블 (BMW, Mini), DoIP | 예 | 예 | 예 | 아니요 | 아니요 |
| 자체 Wi-Fi가 있는 ENET 어댑터 | 예 | 예 | 예 | 예 | 예 |
| USB를 통한 SLCAN과 GVRET | 예 | 예 | 예 | 아니요 | 아니요 |
| Wi-Fi를 통한 SLCAN과 GVRET | 예 | 예 | 예 | 예 | 예 |
| candleLight 스틱 (CANable, CANtact) | 예, 드라이버 없이 | SocketCAN으로 | 예, 드라이버 없이 | 아니요 | 아니요 |
| SocketCAN | 아니요 | 예 | 아니요 | 아니요 | 아니요 |
| J2534 PassThru | 예 | 아니요 | 아니요 | 아니요 | 아니요 |
| OpenDIAG 어댑터(USB 또는 Bluetooth LE) | 예 | 예 | 예 | 예, OTG 케이블 사용 | Bluetooth LE만 |
| 제조사 드라이버를 쓰는 PEAK PCAN, Kvaser | 예 | SocketCAN으로 | 아니요 | 아니요 | 아니요 |

"예"는 Caruspex가 지원한다는 뜻입니다. 실제 차에서 테스트한 것은 [테스트한 차량](Tested-cars.md)에 있습니다.

## 어댑터별로 할 수 있는 일

| 어댑터 | 엔진 (OBD-II) | 모든 제어 장치 | 구형 VW 그룹 차 | 속도 |
|---|---|---|---|---|
| ELM327 | 예 | 2008년경 이후의 대부분의 차 | 아니요 | 보통 |
| OBDLink (STN 칩) | 예 | 예, 일부는 Ford와 GM의 차체 네트워크까지 | 아니요 | 좋음 |
| KKL 케이블 | 아니요 | 1990년경부터 2004년경까지의 VW 그룹 | 예 | 느림, 차의 속도만큼 |
| ENET, DoIP | 예 | 예 | 아니요 | 아주 좋음 |
| CAN 인터페이스 | 예 | 예, VW TP 2.0도 | J2534를 통해서만 | 아주 좋음 |

## 종류별 설정하기

웹사이트에 종류별 페이지가 하나씩 있으며, 드라이버, 요령, 흔한 문제가 정리되어 있습니다.

- [USB ELM327](https://senseiissei.github.io/Caruspex/en/elm327-usb.html), [Bluetooth ELM327](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html), [Wi-Fi ELM327](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink와 STN 칩](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [KKL 케이블](https://senseiissei.github.io/Caruspex/en/kkl.html), [K+DCAN 케이블](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html), [DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN, GVRET, candleLight](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## CAN 스틱은 먼저 듣기만 합니다

SLCAN, GVRET, candleLight 스틱은 처음에는 듣기만 합니다. Caruspex는 버스에서 들리는 비트레이트를 그대로 쓰고, 그 값을 알기 전에는 아무것도 보내지 않습니다. 트럭도 마찬가지입니다.

- 버스가 조용하면 자동 검색은 아무것도 보내지 않고 그 사실을 알려 줍니다. 이때 **500 kbit/s로 연결** 버튼을 누르면 거의 모든 차가 쓰는 속도로 차에 요청을 보냅니다.
- J2534, PCAN, Kvaser, SocketCAN에서는 이렇게 할 수 없습니다. 직접 선택한 비트레이트로 열립니다.

## WiCAN과 WiCAN PRO

WiCAN PRO는 Wi-Fi로 따로 설정하지 않아도 바로 작동합니다. 어댑터의 네트워크에 접속하고 Caruspex의 주소는 그대로 두세요. WiCAN은 어댑터 자체 설정의 프로토콜이 `elm327`이어야 합니다.

Bluetooth LE는 새 제품일 때 둘 다 꺼져 있으며, 몇 단계가 더 필요합니다.

1. 어댑터 설정에서 Bluetooth를 켜세요. WiCAN PRO에는 직접 정한 여섯 자리 암호가 필요합니다.
2. WiCAN PRO에서는 같은 설정에서 OBD 칩과 Bluetooth 사이의 연결도 추가하세요.
3. 연결할 때 기기가 여섯 자리 숫자를 묻습니다. 입력하지 않으면 어댑터가 응답하지 않습니다. WiCAN PRO는 Bluetooth를 켜거나 버튼을 누른 뒤 5분 동안만 새 기기를 받아들입니다.

iPhone과 컴퓨터에서 Caruspex는 이 숫자를 최대 30초까지 기다립니다. 이 단계는 [제조사 설명서](https://docs.meatpi.com/)에서 가져왔으며, 실제 WiCAN으로는 테스트하지 않았습니다.

## 알려진 한계

- **iPhone에서 OBDLink MX+**: TestFlight 버전에서만 되며, 실제 제품으로는 아직 테스트하지 않았습니다. [휴대폰과 태블릿](Phones-and-tablets.md#iphone-and-ipad)을 참고하세요.
- **iPhone에서 OBDLink LX**: 쓸 수 없습니다. 클래식 Bluetooth를 쓰는데, Apple은 승인한 어댑터에만 이를 허용합니다.
- **K+DCAN**: K-Line 모드만 되고 D-CAN은 안 됩니다.
- **CAN FD**: SocketCAN, J2534, candleLight로만 됩니다.
- **candleLight, GVRET, Wi-Fi ENET**: 시뮬레이션한 장치로만 테스트했고 실제 장치로는 테스트하지 않았습니다.
- **Android 휴대폰의 KKL 케이블**: 아직 휴대폰이나 차에서 테스트하지 않았으므로 읽기만 합니다.
- **J2534**: 시뮬레이션한 드라이버로 테스트했으며, 실제 장치로는 아직 하지 않았습니다.
- **OBDLink**: 한 대가 어댑터 테스트를 통과했습니다. 묶음 요청과 추가 네트워크는 아직 실제 차에서 확인되지 않았습니다.
- **여러 프로그램 동시 사용**: 어댑터는 한 번에 한 프로그램만 쓸 수 있습니다. 다른 진단 프로그램과 휴대폰 앱은 닫으세요.
