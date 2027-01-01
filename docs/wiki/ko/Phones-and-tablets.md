<!-- en: bf9a6848 -->
# 휴대폰과 태블릿

휴대폰 앱은 컴퓨터용과 같은 프로그램이며, 화면 배치만 작은 화면에 맞췄습니다. Android 앱은 Bluetooth로 실제 차 몇 대를 읽었습니다. [테스트한 차량](Tested-cars.md)을 참고하세요. iPhone 앱은 지금까지 Bluetooth LE로 **실제 차 한 대**에만 연결했습니다. 그래서 보고 하나하나가 도움이 됩니다.

## Android

Android 7 이상의 64비트 ARM 기기가 필요합니다. [설치](Installation.md#android)에 적힌 대로 설치하세요.

| 되는 것 | 안 되는 것 |
|---|---|
| Wi-Fi, 클래식 Bluetooth, Bluetooth LE | USB 포트에 연결한 CAN 인터페이스 |
| OTG 케이블에 연결한 USB 어댑터 (FTDI, CH340, CP210x, PL2303) | 네트워크 케이블 (ENET, DoIP) |
| OTG 어댑터에 연결한 KKL 케이블, 읽기만 (0.36에서 추가, 아직 실제 차에서 테스트하지 않음) | BMW용 K+DCAN 케이블 |
| 자체 Wi-Fi가 있는 CAN 인터페이스(SLCAN, GVRET)와 ENET 어댑터 | 백그라운드 측정. 두 가지 예외는 아래를 참고하세요 |
| 데모 차량과 기록 | |

- **권한**: Android 12 이상은 *근처 기기* 접근 권한을 묻습니다. 이 권한이 없으면 Bluetooth 어댑터에 연결할 수 없습니다. 거부했다면 Android 설정의 앱 항목에서 허용하세요.
- **위치**: Android 11까지는 앱에 위치 권한이 있고 위치가 켜져 있어야만 시스템이 새 Bluetooth 기기를 보여 줍니다. Caruspex는 현재 위치를 읽지 않습니다. 이미 페어링한 어댑터는 위치 없이도 됩니다.
- **Wi-Fi 어댑터**에는 인터넷이 없습니다. Android가 연결을 유지할지 물으면 "예"라고 답하세요.
- **백그라운드에서**: 시작해 둔 [트립 컴퓨터](Live-values.md#more-measuring-pages)와 [캘리브레이션](Garage-and-backup.md#calibration)은 다른 앱으로 전환하거나 화면을 꺼도 계속됩니다. 무음 알림에 표시됩니다. 다른 페이지는 모두 멈춥니다. 설정의 **백그라운드에서 계속 실행**에서 끌 수 있습니다.
- **파일**: 기록과 로그는 앱 자체의 문서 폴더에 있습니다. 보고서는 HTML 페이지입니다.
- **업데이트**: 새 버전이 있으면 앱이 알려 주고 브라우저가 APK를 다운로드합니다. 파일을 열어 설치하세요.

Wi-Fi 방식의 CAN 인터페이스와 ENET은 Android와 iPhone 모두 지금까지 시뮬레이션한 장치로만 테스트했습니다.

## iPhone과 iPad

앱은 [TestFlight](https://testflight.apple.com/join/R3R5avF2)로 테스트 중이며 **아직 App Store에는 없습니다**.

| 되는 것 | 안 되는 것 |
|---|---|
| Bluetooth LE 어댑터. 예: Vgate iCar Pro BLE, LE를 지원하는 vLinker, OBDLink CX, Veepeak BLE, Kingbolen Ediag Elite(이 제품은 실제 차에서 확인됨) | 클래식 Bluetooth, 즉 PIN을 쓰는 저렴한 어댑터와 **OBDLink LX** |
| Wi-Fi 어댑터 | USB 케이블, KKL 케이블, 네트워크 케이블, 유선 CAN 인터페이스 |
| 자체 Wi-Fi가 있는 CAN 인터페이스(SLCAN, GVRET)와 ENET 어댑터 | |
| 데모 차량과 기록 | |
| OBDLink MX+, 실제 제품으로는 아직 테스트하지 않음, 아래 참고 | |

- iOS는 **Bluetooth**와 **로컬 네트워크** 권한을 각각 한 번씩 묻습니다. 어댑터에 따라 필요한 권한이 다르므로 둘 다 허용하세요.
- **Wi-Fi ENET**: 차의 주소를 직접 입력하세요. iPhone에서는 앱이 네트워크에서 차를 검색할 수 없습니다.
- iOS 설정에서 어댑터를 페어링하지 마세요. Bluetooth LE 어댑터는 앱 안에서 찾습니다. OBDLink CX와 [WiCAN](Adapters-and-systems.md#wican-and-wican-pro)은 연결할 때 페어링을 요청합니다.
- **OBDLink MX+** 어댑터는 예외입니다. 먼저 iPhone 설정의 Bluetooth에서 페어링한 다음 Caruspex에서 검색하세요. TestFlight 버전에서 쓸 수 있지만, 실제 MX+로는 아직 아무도 테스트하지 않았습니다. 포크나 직접 빌드한 버전에서는 쓸 수 없으며, 쓰려면 직접 OBDLink에 문의해야 합니다.
- 파일은 파일 앱의 "나의 iPhone", "Caruspex"에 있습니다.

## 테스트 도와주기

[Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes)와 [iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes)용으로 5분짜리 테스트 안내서가 있습니다.
