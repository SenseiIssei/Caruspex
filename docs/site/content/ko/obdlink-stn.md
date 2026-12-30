# OBDLink와 STN 칩

OBDLink 어댑터(SX, EX, MX+, CX, LX)는 OBD Solutions의 STN 칩을 씁니다. 이 칩은 ELM327의 모든 명령을 이해하고 그 이상도 합니다. Caruspex는 이 칩을 스스로 알아보고 추가 기능을 사용합니다.

## Caruspex가 쓰는 기능

- **묶음 요청**: Caruspex는 실시간 데이터를 한 번에 6개가 아니라 최대 24개까지 요청합니다. Bluetooth에서는 모든 값을 한 차례 읽는 속도가 거의 두 배가 됩니다.
- **수신**: 브로드캐스트 값(예: Tesla)은 STN 고유 명령으로 기록하며, 이 명령은 정해진 개수의 메시지를 받으면 스스로 멈춥니다.
- **Ford MS-CAN과 GM Single-Wire-CAN**: Ford와 GM의 차체 제어 장치는 일반 진단 CAN에 있지 않습니다. 추가 트랜시버가 있는 어댑터라면 **모든 제어 장치** 페이지에 "Ford: MS-CAN의 차체 장치" 또는 "GM: Single-Wire-CAN의 차체 장치"가 나타납니다.

| 칩 | 어댑터 | MS-CAN | SW-CAN |
|---|---|---|---|
| STN2230부터 STN2232까지 | OBDLink EX | 예 | 아니요 |
| STN1150부터 1152까지, 1170, 2120, 2255, 2256 | OBDLink MX+ 등 | 예 | 예 |
| 그 외 | OBDLink SX, LX, CX | 아니요 | 아니요 |

## 연결하기

OBDLink 어댑터는 다른 ELM327과 똑같이 USB(EX와 SX)나 Bluetooth(MX+, LX, CX)로 연결합니다. 자세한 방법은 [USB로 연결하는 ELM327](elm327-usb.md)과 [Bluetooth로 연결하는 ELM327](elm327-bluetooth.md)에 있습니다.

## 테스트 결과

STN2232 칩이 들어간 OBDLink가 어댑터 테스트를 통과했습니다. 칩, 펌웨어, 명령이 올바르게 인식되었습니다. 아직 차에서는 써 보지 않았으므로 묶음 요청, MS-CAN, SW-CAN은 실제 하드웨어에서 확인되지 않았습니다.
