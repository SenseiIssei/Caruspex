# iPhone과 iPad의 Caruspex

앱은 무료이며 Apple의 TestFlight로 테스트 중입니다. 아직 App Store에는 없습니다.

[TestFlight에서 참여하기](https://testflight.apple.com/join/R3R5avF2)

## 설치 방법

1. Apple의 무료 앱 [TestFlight](https://apps.apple.com/app/testflight/id899247664)를 설치하세요. Caruspex에는 iOS 15 이상이 필요합니다.
2. 같은 기기에서 [초대 링크](https://testflight.apple.com/join/R3R5avF2)를 열고 거기서 Caruspex를 설치하세요.
3. Caruspex를 시작하세요. 내장된 데모 차량은 어댑터 없이도 작동합니다.

새 버전은 TestFlight로 제공됩니다. 각 테스트 버전은 90일 동안 작동합니다.

## 사용할 수 있는 어댑터

| 되는 것 | 안 되는 것 |
|---|---|
| Bluetooth LE, 예: Vgate iCar Pro BLE, OBDLink CX, Veepeak BLE | 클래식 Bluetooth: PIN이 있는 저렴한 플러그, OBDLink LX |
| Wi-Fi 어댑터 | USB, KKL, 네트워크 케이블 |
| OBDLink MX+, 실제 제품으로는 아직 테스트하지 않음, 아래 참고 | |

iOS는 Bluetooth와 로컬 네트워크 권한을 각각 한 번씩 묻습니다. 어댑터에 따라 둘 중 하나가 필요합니다.

iOS 설정에서 어댑터를 페어링하지 마세요. Caruspex가 스스로 찾습니다. OBDLink CX와 WiCAN만 페어링을 요청합니다.

예외는 **OBDLink MX+**입니다. 먼저 iPhone 설정의 Bluetooth에서 페어링한 다음 Caruspex에서 검색하세요. TestFlight 버전에서 쓸 수 있지만, 실제 MX+로는 아직 아무도 테스트하지 않았습니다. 포크나 직접 빌드한 버전에서는 쓸 수 없습니다. 그런 버전에서 쓰려면 OBDLink에 직접 문의해야 합니다.

지금까지 iPhone에서는 Bluetooth LE로 실제 차량 한 대에 연결해 보았습니다. 문제가 있었더라도 [테스트 보고서](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml)는 모두에게 도움이 됩니다.
