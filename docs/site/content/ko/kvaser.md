# Kvaser (Windows)

Kvaser의 CAN 어댑터(Leaf, U100, Memorator 등)는 Windows에서 Kvaser 라이브러리 CANlib을 통해 바로 쓸 수 있습니다. Linux에서는 [SocketCAN](socketcan.md) 인터페이스로 나타납니다.

## 연결하기

1. Kvaser 드라이버를 설치하세요. 드라이버와 함께 `canlib32.dll`이 설치되며, Caruspex가 이것을 불러옵니다.
2. **연결** 페이지에서 **CAN 인터페이스**를 고르세요. 장비가 연결된 모든 Kvaser 채널이 목록에 나타나며, 드라이버의 가상 채널은 빠집니다.
3. 비트레이트(CAN을 통한 OBD는 500 kbit/s)를 고르고 연결하세요.

## 되는 것

OBD, UDS를 통한 모든 제어 장치, 제어 장치의 병렬 검색, VW TP 2.0, 브로드캐스트 값 수신. CANlib을 통한 CAN FD는 아직 지원하지 않습니다.

## 명령줄

```
caruspex_cli read --can kvaser:0@500000
```
