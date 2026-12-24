<!-- en: 46830762 -->
# 어댑터와 시스템

## 어디서 무엇이 되나요

| 어댑터 | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| USB로 연결한 ELM327 또는 OBDLink | 예 | 예 | 예 | 예, OTG 케이블 사용 | 아니요 |
| Bluetooth LE | 예 | 예 | 예 | 예 | 예 |
| 클래식 블루투스 | 예 | 예 | macOS가 시리얼 포트를 제공하는 경우만 | 예 | 아니요 |
| Wi-Fi | 예 | 예 | 예 | 예 | 예 |
| KKL 및 K+DCAN 케이블 (K 라인) | 예 | 예 | 예 | 아니요 | 아니요 |
| ENET 케이블 (BMW, Mini), DoIP | 예 | 예 | 예 | 아니요 | 아니요 |
| SLCAN 스틱 | 예 | 예 | 예 | 아니요 | 아니요 |
| SocketCAN | 아니요 | 예 | 아니요 | 아니요 | 아니요 |
| J2534 PassThru | 예 | 아니요 | 아니요 | 아니요 | 아니요 |
| 제조사 드라이버를 쓰는 PEAK PCAN, Kvaser | 예 | SocketCAN으로 | 아니요 | 아니요 | 아니요 |

"예"는 Caruspex가 지원한다는 뜻이에요. 실제 차에서 시험해 본 것은 [테스트한 차량](Tested-cars.md)에 있어요.

## 각각 무엇을 할 수 있나요

| 어댑터 | 엔진 (OBD-II) | 모든 제어 장치 | 구형 VW 그룹 차 | 속도 |
|---|---|---|---|---|
| ELM327 | 예 | 2008년경 이후의 대부분 차 | 아니요 | 보통 |
| OBDLink (STN 칩) | 예 | 예, 일부는 Ford와 GM의 차체 네트워크까지 | 아니요 | 좋음 |
| KKL 케이블 | 아니요 | 1990년경부터 2004년경의 VW 그룹 | 예 | 느림, 차 속도만큼 |
| ENET, DoIP | 예 | 예 | 아니요 | 아주 좋음 |
| CAN 인터페이스 | 예 | 예, VW TP 2.0도 | J2534를 통해서만 | 아주 좋음 |

## 종류별 설정하기

웹사이트에 종류별 페이지가 하나씩 있고, 드라이버와 요령, 흔한 문제가 정리되어 있어요.

- [USB ELM327](https://senseiissei.github.io/Caruspex/en/elm327-usb.html), [블루투스](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html), [Wi-Fi](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink와 STN 칩](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [KKL 케이블](https://senseiissei.github.io/Caruspex/en/kkl.html), [K+DCAN 케이블](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html), [DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## 알려진 한계

- **iPhone에서 OBDLink MX+와 LX**: 불가능해요. 클래식 블루투스를 쓰는데, Apple은 승인한 제조사에만 열어 줘요.
- **K+DCAN**: K 라인 모드만 되고 D-CAN은 안 돼요.
- **CAN FD**: SocketCAN과 J2534를 통해서만 돼요.
- **J2534**: 시뮬레이션한 드라이버로 테스트했고, 실제 장치로는 아직 안 했어요.
- **OBDLink**: 한 대가 어댑터 시험을 통과했어요. 묶음 요청과 추가 네트워크는 아직 실차에서 확인되지 않았어요.
- **여러 프로그램 동시 사용**: 어댑터는 한 프로그램만 상대해요. 다른 진단 프로그램과 휴대폰 앱은 닫으세요.
