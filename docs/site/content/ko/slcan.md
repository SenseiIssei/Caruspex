# SLCAN (Lawicel)

SLCAN은 CAN 스틱에 쓰는, 시리얼 포트 기반의 간단한 텍스트 프로토콜입니다. slcan 펌웨어를 올린 CANable, USBtin, Lawicel CANUSB와 많은 자작 장치가 사용합니다. Windows, Linux, macOS에서 작동합니다.

## 연결하기

1. 스틱을 컴퓨터에 연결하고, 케이블로 OBD 단자에 연결하세요. CAN high는 6번 핀, CAN low는 14번 핀, 접지는 4번과 5번 핀입니다.
2. **연결** 페이지에서 **CAN 인터페이스**를 고르세요. SLCAN 스틱은 자동 포트 검색으로 찾아 목록에 표시됩니다.
3. 비트레이트(CAN을 통한 OBD는 500 kbit/s)를 고르고 연결하세요. 스틱은 먼저 버스를 듣고, 거기서 감지한 비트레이트를 사용합니다.

## 되는 것

다른 원시 CAN 인터페이스와 마찬가지로 OBD, UDS를 통한 모든 제어 장치, 제어 장치의 병렬 검색, VW TP 2.0, 브로드캐스트 값 수신이 됩니다. SLCAN으로는 CAN FD를 쓸 수 없습니다.

## 팁

- candleLight 펌웨어를 올린 CANable에는 시리얼 포트가 없습니다. Windows와 macOS에서는 목록에 고유한 이름으로 나오고 드라이버가 필요 없으며, Linux에서는 [SocketCAN](socketcan.md) 인터페이스로 나타납니다.
- GVRET 보드(Macchina M2와 A0, ESP32RET)도 USB로 똑같이 작동합니다. Wi-Fi로 연결할 때는 **Wi-Fi CAN 인터페이스**를 고르세요. 휴대폰에서도 됩니다.
- candleLight와 GVRET는 지금까지 모의 장치로만 테스트했으며 실제 장치로는 테스트하지 않았습니다.
- OBD 단자에 연결할 때 스틱에는 종단 저항이 필요 없습니다. 차에 이미 있습니다.

## 명령줄

```
caruspex_cli read --can slcan:COM5@500000
caruspex_cli read --can slcan:/dev/ttyACM0@500000
caruspex_cli read --can gsusb:@500000
caruspex_cli read --can net:192.168.4.1:23@500000
```
