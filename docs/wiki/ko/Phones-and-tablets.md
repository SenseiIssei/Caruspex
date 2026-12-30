<!-- en: caf98ef4 -->
# 휴대폰과 태블릿

휴대폰 앱은 컴퓨터와 같은 프로그램이고, 작은 화면에 맞춘 배치예요. Android 앱은 블루투스로 실제 차 몇 대를 읽었어요. [테스트한 차](Tested-cars.md)를 보세요. iPhone 앱은 지금까지 Bluetooth LE로 **실제 차 한 대**에만 연결해 봤어요. 그래서 모든 보고가 도움이 돼요.

## Android

Android 7 이상의 64비트 ARM 기기가 필요해요. [설치](Installation.md#android)에 적힌 대로 설치하세요.

| 되는 것 | 안 되는 것 |
|---|---|
| Wi-Fi, 클래식 블루투스, Bluetooth LE | USB 단자의 CAN 인터페이스 |
| OTG 케이블의 USB 어댑터 (FTDI, CH340, CP210x, PL2303) | 랜선 (ENET, DoIP) |
| OTG 어댑터를 쓰는 KKL 케이블, 읽기만 (0.36에서 추가, 아직 실제 차에서 확인 안 됨) | BMW용 K+DCAN 케이블 |
| 자체 Wi-Fi가 있는 CAN 인터페이스(SLCAN, GVRET)와 ENET 어댑터 | 백그라운드 측정, 단 두 가지 예외가 있어요. 아래를 보세요 |
| 데모 차량과 기록 | |

- **권한**: Android 12 이상은 *근처 기기* 접근 권한을 물어요. 이 권한이 없으면 블루투스 어댑터에 연결할 수 없어요. 거부했다면 Android 설정의 앱 항목에서 허용하세요.
- **위치**: Android 11까지는 앱이 위치를 쓸 수 있고 위치가 켜져 있어야만 시스템이 새 블루투스 기기를 보여 줘요. Caruspex는 내가 어디 있는지 읽지 않아요. 이미 페어링한 어댑터는 위치 없이도 돼요.
- **Wi-Fi 어댑터**에는 인터넷이 없어요. Android가 연결을 유지할지 물으면 예라고 하세요.
- **백그라운드에서**: 시작해 둔 [트립 컴퓨터](Live-values.md#more-measuring-pages)와 [캘리브레이션](Garage-and-backup.md#calibration)은 다른 앱으로 바꾸거나 화면을 꺼도 계속돼요. 무음 알림으로 알 수 있어요. 다른 페이지는 모두 멈춰요. 설정의 **백그라운드에서 계속 실행**으로 끌 수 있어요.
- **파일**: 기록과 로그는 앱 자체의 문서 폴더에 있어요. 보고서는 HTML 페이지예요.
- **업데이트**: 앱이 새 버전이 있다고 알려 주고 릴리스 페이지를 열어요.

Wi-Fi CAN 인터페이스와 ENET은 지금까지 Android와 iPhone에서 모의 장치로만 시험했어요.

## iPhone과 iPad

앱은 [TestFlight](https://testflight.apple.com/join/R3R5avF2)로 테스트 중이며 **아직 App Store에는 없어요**.

| 되는 것 | 안 되는 것 |
|---|---|
| Bluetooth LE 어댑터, 예: Vgate iCar Pro BLE, LE 지원 vLinker, OBDLink CX, Veepeak BLE, Kingbolen Ediag Elite(이 제품은 차에서 확인됨) | 클래식 블루투스: PIN을 쓰는 저렴한 플러그, **OBDLink LX** |
| Wi-Fi 어댑터 | USB, KKL, 랜선, 유선 CAN 인터페이스 |
| 자체 Wi-Fi가 있는 CAN 인터페이스(SLCAN, GVRET)와 ENET 어댑터 | |
| 데모 차량과 기록 | |
| OBDLink MX+, 실제 제품으로는 아직 시험 전, 아래 참고 | |

- iOS가 **블루투스**와 **로컬 네트워크** 권한을 각각 한 번씩 물어요. 어댑터에 따라 둘 다 필요해요.
- **Wi-Fi ENET**: 차의 주소를 직접 입력하세요. iPhone에서는 앱이 네트워크에서 차를 검색할 수 없게 되어 있어요.
- iOS 설정에서 어댑터를 페어링하지 마세요. Bluetooth LE 어댑터는 앱 안에서 찾아요. OBDLink CX와 [WiCAN](Adapters-and-systems.md#wican-and-wican-pro)은 연결할 때 페어링을 요청해요.
- 예외는 **OBDLink MX+**예요. 먼저 iPhone 설정의 Bluetooth에서 페어링한 다음 Caruspex에서 검색하세요. TestFlight 버전에서 쓸 수 있지만, 실제 MX+로는 아직 아무도 시험하지 않았어요. 포크나 직접 빌드한 버전에서는 쓸 수 없고, 그러려면 직접 OBDLink에 문의해야 해요.
- 파일은 파일 앱의 "나의 iPhone", "Caruspex"에 있어요.

## 테스트 도와주기

[Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes)와 [iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes)용 5분짜리 테스트 시트가 있어요.
