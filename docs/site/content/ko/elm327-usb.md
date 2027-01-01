# USB로 연결하는 ELM327

OBD 단자에 꽂는 플러그에 USB 포트로 가는 케이블이 달린 형태입니다. 페어링도, 무선 신호도, 방전될 배터리도 없어서 가장 믿을 만한 ELM327입니다.

## 드라이버

플러그 안의 USB 칩이 케이블을 시리얼 포트(Windows에서는 COM 포트)로 바꿔 줍니다. 어떤 드라이버가 필요한지는 이 칩에 따라 다릅니다.

| 칩 | 드라이버 |
|---|---|
| FTDI FT232 | 보통 Windows가 자동으로 설치, Linux와 macOS에는 기본 포함 |
| CH340 / CH341 | 보통 Windows가 자동으로 설치, Linux와 macOS에는 기본 포함 |
| Silicon Labs CP210x | Windows가 찾지 못하면 제조사 웹사이트에서 |
| Prolific PL2303 | 제조사 웹사이트에서, 오래된 복제품은 예전 드라이버로만 작동하는 경우가 많음 |

꽂고 나면 Windows 장치 관리자의 "포트(COM & LPT)" 아래에 어댑터가 나타납니다.

## 연결하기

1. 어댑터를 차에 꽂고 시동 스위치를 켠 다음 케이블을 컴퓨터에 꽂으세요.
2. **연결** 페이지에서 **USB 또는 COM 포트**를 고르세요.
3. 포트는 **자동 검색**으로 두거나 목록에서 고른 다음 연결하세요.

자동 검색은 모든 시리얼 포트를 흔히 쓰는 속도로 시도합니다. 내 어댑터의 속도를 알고 있다면 설정의 **어댑터 통신 속도(baud)** 항목에서 지정할 수 있습니다.

## Linux와 macOS

Linux에서는 어댑터가 `/dev/ttyUSB0` 또는 `/dev/ttyACM0`으로 나타납니다. 사용자가 `dialout` 그룹에 들어 있어야 합니다([설치](install.md) 참고). macOS에서는 `/dev/cu.usbserial-...` 또는 `/dev/cu.wchusbserial...`로 나타납니다.

## OpenDIAG 어댑터 {#opendiag}

[OpenDIAG 어댑터](https://github.com/maximus64/opendiag-firmware)는 USB로 ELM327을 사용하는 ESP32-S3 기반 오픈소스 보드입니다. Caruspex는 첫 번째 USB 포트, 즉 ELM327 데이터 연결을 사용합니다. 두 번째 포트는 어댑터의 디버그 콘솔입니다. 그 셸이 어댑터의 모드를 바꾸고 핀을 구동할 수 있으므로 Caruspex는 이 포트를 목록에 표시하거나 열지 않습니다. 보드 설계는 [opendiag-hardware](https://github.com/maximus64/opendiag-hardware)에 있습니다.

## 흔한 문제

- **포트가 나타나지 않음**: 드라이버가 없거나 충전 전용 케이블입니다.
- **어댑터는 응답하는데 차가 응답하지 않음**: 시동 스위치가 꺼져 있거나, 어댑터가 그 차의 프로토콜을 처리하지 못하는 복제품입니다. [어댑터 테스트](interfaces.md)으로 더 자세히 알 수 있습니다.
- **오래된 차에서 실시간 데이터가 아주 느림**: K-Line 자체가 느린 것이며 어댑터 탓이 아닙니다.
