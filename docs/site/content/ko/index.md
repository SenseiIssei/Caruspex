# Caruspex

Caruspex는 자동차와 오토바이를 위한 무료 진단 프로그램입니다. Windows, Linux, macOS, Android에서 실행되고 19개 언어를 지원하며, 사람들이 실제로 가지고 있는 어댑터로 작동합니다. 저렴한 ELM327 플러그, OBDLink, 오래된 Volkswagen 그룹 차용 KKL 케이블, BMW용 ENET 케이블, 전문가용 CAN 인터페이스를 쓸 수 있습니다.

![실시간 게이지가 있는 개요 화면](screenshot-overview.png)

{{start}}

## 할 수 있는 일

- 고장 코드를 읽고 삭제하며, 쉬운 말로 설명하고, 계속 운전해도 되는지 알려 줍니다.
- 온도, 속도, 혼합비, 부스트 압력, 배터리 전압 등 많은 실시간 데이터를 숫자와 그래프로 보여 줍니다.
- 차와 어댑터가 허용하는 한, 엔진뿐만 아니라 차의 모든 제어 장치를 조회합니다.
- 중고차를 사기 전에 VIN이 맞는지, 주행거리가 서로 일치하는지, 직전에 고장을 삭제하지 않았는지 점검합니다.
- 차를 유리 모형으로 보여 주고, 고장과 값을 해당 위치에 불빛으로 표시합니다.
- 즉시 정차할지, 빠른 시일 내 정비소로 갈지, 기다려도 될지 다음에 할 일을 알려 줍니다.

## 어디서 시작할까요?

1. 컴퓨터에 [Caruspex를 설치](install.md)하세요.
2. [첫걸음](first-steps.md)을 따라 먼저 데모 차량을 써 보고, 그다음 내 차를 연결하세요.
3. [어댑터와 인터페이스](interfaces.md)에서 내 어댑터를 찾아보세요.
4. Caruspex가 무엇을 저장하고 보내는지 [개인정보](privacy.md)에서 읽어 보세요. 요약하면, 직접 공유하지 않는 한 아무것도 컴퓨터 밖으로 나가지 않습니다.

> Caruspex는 주로 읽기만 합니다. 쓰는 작업은 먼저 물어본 뒤에만 하며, 고장 코드 삭제와 VAG KKL 케이블을 통한 액추에이터 테스트, 스로틀 기본 설정(KWP1281에서만)이 전부입니다. 제어 장치를 코딩하거나 주행거리를 바꾸지 않으며, 이모빌라이저에는 손대지 않습니다.

## 설치 없이

- [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html?lang=ko)은 USB 또는 Bluetooth LE로 연결한 ELM327 어댑터를 통해 브라우저에서 바로 고장 코드를 읽고 삭제합니다. Chrome과 Edge에서 작동합니다. 프로토타입이며 지금까지 Caruspex 에뮬레이터로만 테스트했습니다.
- [고장 코드 데이터베이스](https://senseiissei.github.io/Caruspex/ko/dtc/index.html)는 3,400개가 넘는 일반 코드의 의미, 긴급도, 흔한 원인, 직접 확인할 수 있는 것을 코드마다 별도의 페이지에서 설명합니다.

## 솔직한 현황

Caruspex는 사양서를 따라 만들었으며, 모의 제어 장치, 가짜 게이트웨이, 가짜 드라이버로 테스트합니다. {{tested-cars}} 내 차에서 Caruspex를 써 봤다면 [테스트 보고서](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml)를 보내 주세요. 보고서가 하나 올 때마다 테스트된 차 목록이 길어집니다.
