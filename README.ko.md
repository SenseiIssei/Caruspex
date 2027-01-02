# Caruspex

<!-- languages -->
[English](README.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Türkçe](README.tr.md) · [العربية](README.ar.md) · [中文](README.zh.md) · [日本語](README.ja.md) · **한국어** · [हिन्दी](README.hi.md) · [Bahasa Indonesia](README.id.md)
<!-- /languages -->

[![Build](https://github.com/SenseiIssei/Caruspex/actions/workflows/build.yml/badge.svg)](https://github.com/SenseiIssei/Caruspex/actions/workflows/build.yml)
![Rust](https://img.shields.io/badge/Rust-2024-orange)
![Tauri 2](https://img.shields.io/badge/Tauri-2-24c8db)
![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux%20%7C%20macOS%20%7C%20Android-lightgrey)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)

모든 자동차 브랜드를 위한 무료 오픈 소스 차량 진단 프로그램으로, Windows, Linux, macOS, Android에서 실행됩니다.
저렴한 ELM327이나 다른 흔한 어댑터를 꽂으면 고장 코드를 읽고 삭제하고, 실시간 데이터를 보고,
배출가스 검사 준비 상태와 배터리를 확인하고, 코드의 의미와 계속 운전해도 안전한지를 쉬운 말로 볼 수 있습니다.
Caruspex는 표준 OBD-II를 넘어 UDS로 모든 제어 장치와, ENET으로 BMW와, DoIP로 최신 차와 통신합니다. Tesla의 CAN 버스를
수신하고, 전기차 배터리의 건강 상태를 읽고, KKL K-Line 케이블로 VW/Audi 제어 장치와 바이트 단위로 통신합니다.

![실시간 게이지가 있는 개요](docs/screenshot-overview.png)

<!-- start -->
## 세 단계로 시작하기

**1. 진단 단자용 어댑터**

| 내 차 | 맞는 어댑터 |
|---|---|
| 거의 모든 차: 가솔린 2001년부터, 디젤 2004년부터, 미국은 1996년부터 | USB, Bluetooth, Wi-Fi 방식의 [ELM327 어댑터](https://senseiissei.github.io/Caruspex/ko/elm327-bluetooth.html) 또는 [OBDLink](https://senseiissei.github.io/Caruspex/ko/obdlink-stn.html) |
| 약 1990년부터 2004년까지의 VW, Audi, Seat, Skoda | [KKL 케이블](https://senseiissei.github.io/Caruspex/ko/kkl.html)(VAG 409.1), 되도록 FTDI 칩 제품: 모든 제어 장치에 접근합니다 |
| F 시리즈부터의 BMW와 Mini | ELM327 어댑터 또는 [ENET 케이블](https://senseiissei.github.io/Caruspex/ko/enet.html) |

아직 어댑터가 없나요? 내장된 데모 차량이 어댑터 없이도 모든 것을 보여 줍니다. 다른 케이블은 [어댑터와 인터페이스](https://senseiissei.github.io/Caruspex/ko/interfaces.html)에 있습니다.

**2. 다운로드, 무료이며 계정 불필요**

[Windows](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) · [macOS (Apple Silicon)](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) · [Linux AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) · [Debian, Ubuntu](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) · [Android](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) · [iPhone, iPad (TestFlight)](https://testflight.apple.com/join/R3R5avF2) · [모든 파일](https://github.com/SenseiIssei/Caruspex/releases/latest)

패키지는 아직 서명되어 있지 않아 시스템이 한 번 물어봅니다. Windows: "추가 정보", 그다음 "실행". macOS: 처음 열어 본 뒤 시스템 설정, 개인정보 보호 및 보안, "그래도 열기". Android: 파일을 열고 브라우저가 알 수 없는 앱을 설치하도록 한 번 허용하세요. Play 스토어에서 받은 앱이 아니어서 Android가 묻습니다.

**3. 꽂고, 시동 스위치를 켜고, "어댑터 찾기"**

Caruspex가 찾은 것을 보여 주고, 한 번 누르면 연결됩니다. 읽기만 하며, 고장 코드 삭제나 부품 작동은 반드시 물어본 뒤에만 합니다. iPhone 앱은 [TestFlight](https://testflight.apple.com/join/R3R5avF2)로 테스트 중이며 아직 App Store에는 없습니다. 지금까지 실제 차 몇 대에서만 테스트했으므로 [테스트 보고서](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml)가 모두에게 도움이 됩니다.
<!-- /start -->

<!-- docs -->
**문서:** [설치, 첫걸음, 모든 어댑터와 인터페이스, 개인정보, 자주 묻는 질문](https://senseiissei.github.io/Caruspex/ko/index.html), 18개 언어로 제공합니다.

**위키:** [앱의 모든 페이지, 모든 어댑터, 명령줄, Caruspex의 구조](https://github.com/SenseiIssei/Caruspex/wiki/Home-ko).

**설치 없이:** [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html?lang=ko)은 Chrome 또는 Edge에서 고장 코드를 읽고 삭제하며(프로토타입), [고장 코드 데이터베이스](https://senseiissei.github.io/Caruspex/ko/dtc/index.html)는 3,400개가 넘는 일반 코드를 각각 별도의 페이지에서 설명합니다.
<!-- /docs -->

<!-- contrib -->
**기여하기:** 코드, 번역, 테스트 보고서를 환영합니다. [CONTRIBUTING.md](CONTRIBUTING.md)(영어)를 참고하세요. 질문, 아이디어, 내 차로 써 본 경험은 [Discussions](https://github.com/SenseiIssei/Caruspex/discussions)에 남겨 주세요.
<!-- /contrib -->

<!-- ask -->
**질문이나 문제가 있나요?** [dev@senseiissei.dev](mailto:dev@senseiissei.dev)로 메일을 보내거나 [GitHub](https://github.com/SenseiIssei/Caruspex/issues/new/choose)에 글을 남겨 주세요. 둘 다 괜찮습니다. GitHub의 글은 누구나 읽을 수 있습니다. 공유하고 싶지 않다면 VIN(차대번호)이나 다른 개인 정보는 적지 마세요.
<!-- /ask -->

이름은 *haruspex*에서 왔습니다. 동물의 내장을 보고 징조를 읽던 고대 로마의 점술가입니다. Caruspex는 자동차의 내장을 읽습니다.

앱은 20개 언어를 지원합니다. 화면과 모든 고장 코드 문구가 똑같이 번역되어 있습니다. 영어, 독일어, 스페인어,
프랑스어, 포르투갈어, 이탈리아어, 네덜란드어, 폴란드어, 체코어, 러시아어, 우크라이나어, 터키어, 아랍어와 히브리어(오른쪽에서 왼쪽으로), 중국어(간체와 번체),
일본어, 한국어, 힌디어, 인도네시아어입니다. 시스템 언어를 따르고, 설정에서 바꿀 수 있으며,
`--language fr`처럼 실행할 때마다 지정할 수도 있습니다. 번역을 어떻게 만들고 검사하는지는
[translations/TRANSLATING.md](translations/TRANSLATING.md)에 있습니다.

## 기능

### 어떤 차인지 알아냅니다
- 연결하면 Caruspex가 VIN을 읽고 어떤 차인지 알려 줍니다. 제조사, 모델, 세대, 연식입니다.
- 583개 브랜드, 8,800개가 넘는 모델 세대의 카탈로그로, 1980년부터 지금까지이며 더 이상 존재하지 않는 브랜드도 포함합니다.
- 세대마다 어떤 진단 단자인지, 어디에 있는지, 어떤 프로토콜인지, 그리고 OBD-II, KKL 케이블, 제조사 전용 도구 중 무엇이 되는지 알려 줍니다.
- 아무 VIN이나 확인하는 VIN 검사기: 제조사, 국가, 연식, 체크 디지트, 모델 코드.
- 차고는 VIN으로 모든 차를 알아보고 점검 기록과 주행거리 기록을 보관합니다.
- 시간에 따른 부품 검사(모드 06) 결과: 값이 한계로 향하고 있는지를 경고등이 켜지기 훨씬 전에 차고에서 볼 수 있습니다.
- 차량별로 보관하는 모든 제어 장치의 스캔과 두 스캔의 비교: 새로 생기거나 사라진 고장 코드, 달라진 소프트웨어, 교체된 장치.

![차량](docs/screenshot-vehicles.png)

### 버튼 하나로 상태 점검
- 고장 메모리, 준비 상태 모니터, 부품 검사를 읽은 다음 30초 동안 혼합기, 온도, 산소 센서, 충전 전압을 지켜봅니다.
- 0에서 100까지의 점수이며, 깎인 점수마다 쉬운 말로 이유와 다음 할 일을 설명합니다.
- 배출가스 검사를 받을 준비가 됐을까요? 어떤 모니터가 아직 남았는지, 끝내려면 어떻게 달려야 하는지 알려 줍니다.
- PDF 점검 보고서로, 인쇄하거나 정비소에 보여 줄 수 있습니다.

![상태 점검](docs/screenshot-health.png)

### 고장 메모리
- 저장된 코드, 보류 중인 코드, 영구 코드를 보여 주며, 제어 장치가 여러 개면 각 코드를 누가 보고했는지(엔진, 변속기) 표시합니다.
- 표준 코드(P, C, B, U) 약 9,400개와 VAG, 포드, GM, 토요타, 혼다, 닛산, 현대/기아, 스바루 등의 제조사 코드. P1 코드는 감지된 브랜드에서 쓰는 의미대로 읽습니다.
- 코드마다 신호등이 있고, 누구나 가장 먼저 묻는 질문에 답합니다. 계속 운전해도 될까요?
- 흔한 원인, 직접 확인해 볼 수 있는 것, 대략적인 비용 등급.
- 투시 보기의 자동차가 해당 부품의 위치를 보여 줍니다.
- 분명한 경고 후에 삭제하고 자동으로 다시 읽습니다. CSV 내보내기.
- 수리 후에 결국 무엇이 문제였는지 묻습니다. 답은 해당 자동차에 남고, 원하면 공유할 수 있습니다.

![고장 메모리](docs/screenshot-faults.png)

### 지금 무엇을 해야 할까요?
- Caruspex가 찾은 모든 것을 세 단계로 나누어 보여 주는 한 페이지: 즉시 정차, 빠른 시일 내 정비소로, 기다려도 됨.
- 항목마다 이유를 알려 주는 쉬운 한 문장, 대략적인 비용 범위, 정비소에 보여 줄 메모(코드, 제어 장치, 위치, 흔한 원인)가 붙습니다.
- OBD는 엔진 경고등이 깜박이는지, 빨간 경고등이 켜져 있는지 알 수 없습니다. 그래서 체크 상자 두 개로 물어보고, 경고등이 깜박이면서 실화가 있으면 그 항목을 "즉시 정차"로 옮깁니다.

![지금 무엇을 해야 할까요](docs/screenshot-todo.png)

### 중고차 점검
- 구매 전 차를 보러 갈 때 쓰도록: 차의 VIN이 서류와 카탈로그에 맞는지, 주행거리가 제어 장치들 사이에서 일치하는지, 직전에 고장 코드가 삭제되지 않았는지(삭제한 뒤의 거리와 시간)를 살펴봅니다.
- 준비 상태 모니터, 저장된 고장, 상태 점검, 전기차는 배터리 상태.
- 신호등 방식의 판정, 판매자에게 물어볼 질문, 구매에 쓸 PDF.

![중고차 점검](docs/screenshot-used-car.png)

### 3D 투시 보기
- 연결한 차를 돌려 볼 수 있는 유리 모델로 보여 줍니다: 엔진 또는 모터, 변속기, 연료 탱크 또는 고전압 배터리, 배기, 라디에이터, 12 V 배터리, OBD 단자. 감지한 차의 차체 형태와 구동 방식에 맞춰 배치됩니다.
- 스캔에서 찾은 제어 장치는 보통 있는 위치에 놓이고 데이터 라인(파워트레인 CAN과 컴포트 CAN)으로 연결됩니다. Caruspex가 읽는 동안 작은 패킷이 조회 중인 장치로 이동합니다.
- 고장은 해당 부위를 밝히고 담당 제어 장치를 빨갛게 바꾸며, 실시간 데이터는 해당 부품 위에 표시되고, "차량 점검"을 누르면 카메라가 각 결과로 이동합니다. 레이어는 하나씩 끌 수 있습니다.
- 차체 형태와 시대에 맞는 일반적인 치수이며 정확한 모델의 복제는 아닙니다. 제조사의 설계 데이터와 배선도는 자유롭게 구할 수 없기 때문입니다.

![투시 보기](docs/screenshot-xray.png)

![카탈로그의 자동차와 오토바이 투시 보기](docs/xray-cars.png)

### 실시간 데이터
- SAE J1979의 모든 모드 01 값을 PID C4까지: PID 145개, 읽기 값 300개 이상을 그룹별로 묶고 검색할 수 있습니다. 전기차 배터리용 PID도 D2까지 15개 있습니다: 충전 출력, 셀 전압과 온도, 에너지, 한계, 인증 에너지와 주행 가능 거리.
- 주행거리계, 기어, 오일 온도, 연료 소비율, 토크, 부스트, 배기 온도, DPF, AdBlue, NOx, 하이브리드 배터리. 차가 보고하는 범위에서 보여 줍니다.
- 실시간 그래프와 CSV 기록.
- 각 값의 최소, 평균, 최대 측정값과 직접 정하는 경고 한계. 한계를 벗어나면 모든 페이지에 메시지가 나타나고, 원하면 소리도 납니다.
- 값을 읽는 동안 30초마다 보류 중인 고장을 조회해 새 코드를 바로 알려 주며, 엔진 경고등이 켜지기 전인 경우가 많습니다. 직접 켜기 전까지는 꺼져 있습니다.

![실시간 데이터](docs/screenshot-live.png)

### 측정
- 트립 컴퓨터: 실시간 및 평균 연비, 비용, CO2, 거리, 그리고 얼마나 부드럽게 운전하는지 보여 주는 점수. 자체 트립 컴퓨터가 없는 차에서도 쓸 수 있습니다.
- 주행 비교: 저장된 주행 두 개를 엔진 회전수, 속도 또는 부하를 기준으로 겹쳐 봅니다. 예를 들어 수리 전과 후를 비교할 수 있으며, 뚜렷한 차이가 맨 위에 나옵니다.
- 성능: 속도 신호로 0에서 100 km/h, 80에서 120, 쿼터 마일, 제동 거리를 잽니다(폐쇄된 도로에서만).
- 배터리와 발전기: 휴지 전압, 시동 시 전압 강하, 부하가 있을 때와 없을 때의 충전 전압을 네 단계로 안내합니다.

### 점검
- 준비 상태 모니터, 프리즈 프레임, VIN을 쉬운 말로.
- 이번 주행의 준비 상태(PID 41): 이번 주행에서 어떤 자가 검사가 끝났고, 어떤 것이 아직 진행 중이며, 차가 이번에 어떤 것을 껐는지(바깥이 너무 춥거나 연료가 너무 적은 경우)를 고장 삭제 이후의 상태와 나란히 보여 줍니다. 아직 끝나지 않은 검사마다 어떻게 달려야 끝나는지도 알려 주며, 냉간 시동이 필요한 검사가 먼저 나옵니다.
- 값과 한계가 있는 모드 06 부품 모니터링, 실린더별 실화 횟수.
- 모드 09의 ECU 이름, 캘리브레이션 ID, 체크섬을 제어 장치별로.
- 원시 ELM327 터미널.

### 어댑터 테스트
- 진짜 ELM327일까요, 복제품일까요? 버전마다 다른 명령을 물어보고 응답 시간을 재서, 그로부터 무엇을 알 수 있는지 솔직하게 알려 줍니다.
- OBDLink와 그 밖의 STN 어댑터를 알아봅니다.
- 어댑터에는 아무것도 쓰지 않습니다.

![어댑터 테스트](docs/screenshot-adapter.png)

### 모든 케이블, 차로 들어가는 모든 길
Caruspex는 무엇이 꽂혀 있고 차가 어떤 프로토콜로 말하는지 스스로 알아냅니다.

| 인터페이스 | 예 | 방식 |
|---|---|---|
| USB, Bluetooth, Bluetooth LE, Wi-Fi 방식의 ELM327 | 저렴한 ELM327, Vgate, vLinker, Veepeak | 시리얼 포트, 페어링 또는 BLE 직접 연결, TCP |
| STN 칩 | OBDLink SX, EX, MX+, CX | ELM327과 같고 더 빠른 타이밍 |
| SAE J2534 PassThru | Tactrix OpenPort 2.0, Mongoose, VCX Nano, Scanmatik, Godiag, J2534 모드의 VAS 5054A | 제조사의 64비트 드라이버, CAN을 쓰며 ISO-TP는 Caruspex가 처리 |
| SLCAN / Lawicel | CANable, USBtin, CANUSB | 시리얼 포트, 자동 포트 검색으로 찾음. Wi-Fi를 지원하는 보드는 Wi-Fi로도, 휴대폰에서도 |
| candleLight(Windows, macOS) | CANable, CANtact | USB로 직접, 드라이버 설치 불필요 |
| GVRET | Macchina M2와 A0, ESP32RET | 시리얼 포트 또는 Wi-Fi, Wi-Fi는 휴대폰에서도 |
| SocketCAN(Linux) | PEAK PCAN-USB, Kvaser, candleLight를 쓴 CANable, Raspberry Pi CAN HAT | can0 등 |
| KKL 케이블(VAG 409.1) | FTDI 또는 CP2102 케이블 | K-Line, KWP1281과 KWP2000 |
| ENET 케이블 또는 Wi-Fi 어댑터 | F 시리즈 이후의 BMW와 Mini | 이더넷 위의 HSFZ, 또는 어댑터의 자체 Wi-Fi로, 휴대폰에서도 |
| DoIP 케이블 | 2016년경 이후의 많은 차 | 이더넷 위의 ISO 13400 |

어느 인터페이스에서든 같은 기능이 동작합니다. OBD-II와 UDS 기반 OBD, UDS로 모든 제어 장치,
BMW 주소 지정, 브로드캐스트 값 수신(테슬라), 기록과 재생입니다.

candleLight, GVRET, 그리고 Wi-Fi를 통한 CAN과 ENET은 지금까지 모의 장치로만 테스트했고 실제 장치로는 테스트하지 않았습니다.

![연결](docs/screenshot-connect.png)

### CAN으로 모든 제어 장치(UDS)
- 평범한 ELM327로도 Caruspex는 제어 장치를 하나씩 모두 조회합니다. 엔진, 변속기, ABS, 에어백, 계기판, 공조 장치 등이며 2008년경 이후의 대부분의 차에서 됩니다.
- 장치별 고장 메모리와 고장 유형(단락, 단선, 맞지 않는 신호 ...), 부품 번호, 소프트웨어와 하드웨어 버전.
- VAG, BMW와 Mini, 포드, 마쓰다, GM, 토요타, 닛산, 현대/기아, 르노, PSA의 주소 목록. 나머지는 흔히 쓰는 주소를 훑어 찾습니다.
- F 시리즈 이후의 BMW와 Mini는 6F1을 통한 BMW 고유의 확장 주소 지정과 160개 진단 주소 전체 탐색을 지원하며, 고장 코드는 ISTA가 보여 주는 BMW 형식(예: 480A10)입니다.
- 장치별로 삭제. 경고가 표시됩니다.

![모든 제어 장치](docs/screenshot-ecus.png)

### KKL 케이블로 VW와 Audi(KWP1281과 KWP2000)
- 스로틀 바디 적응: 측정 블록 060 또는 098에서 하는 진짜 기본 설정(KWP1281에서만 가능, KWP2000과 TP 2.0에서는 문서로 확인된 안전한 방법이 없어 당분간 막아 둠).
- ABS, 에어백, 계기판, 편의 장치를 포함한 모든 제어 장치를 스캔하고 인쇄할 수 있는 보고서를 만듭니다.
- 의도적으로 읽기 전용으로 둔 적응 채널, 그리고 액추에이터 테스트(실제 부품을 작동시키며 확인한 뒤에만 시작합니다).

### 제조사 값과 사용자 지정 값
- 전기차 배터리: 건강 상태, 충전량, 셀 전압과 편차, 온도. 현대 코나와 아이오닉, 기아 e-Niro, 르노 Zoe, 닛산 Leaf, 테슬라 Model 3와 Y(CAN 버스 수신 방식)를 지원합니다. 모든 값에는 문서화된 출처가 있습니다.
- [OBDb](https://github.com/OBDb) 프로젝트의 약 640개 차량 제조사 값(배터리, 타이어 공기압, 오일, 주행거리계 등)을 감지한 차에 맞춰 자동으로 제안합니다. 모든 수식은 OBDb 자체 디코더로 검증했습니다.
- 널리 쓰이는 Torque CSV 형식으로 자신의 값을 불러올 수 있고, Torque 수식을 완전히 계산합니다.

![배터리 및 충전](docs/screenshot-battery.png)

### 기록과 재생
- 차와 주고받은 세션을 파일로 기록하고 나중에 차 없이 재생할 수 있어, 문제를 찾을 때 편리합니다.

### 차나 어댑터 없이
- 내장 데모 차량: 달리고, 예열되고, 고장이 몇 개 저장되어 있으며 진짜 ELM327처럼 CAN으로 통신합니다.
- 모든 코드의 오프라인 사전으로, 브랜드별로 걸러 볼 수 있습니다.

### 디자인과 사용감
- Odysync 스타일의 새 화면: 차분하고 어둡고 부드럽게 전환됩니다.
- 모든 포트를 자동으로 찾는 단계별 연결. 실패하면 그 연결 방식에 맞는 짧은 점검표(드라이버, 페어링, 시동 스위치, 비트레이트, 복제 어댑터)와 Caruspex가 이미 알아낸 내용을 보여 줍니다.
- 초보자 모드와 전문가 모드: 초보자는 일상적인 페이지만 보고, 정비소용 도구(KKL, 적응, 원시 명령, 주소)는 전문가 모드에서 나타납니다.
- 20개 언어. 설정은 바로 적용됩니다.
- 스스로 업데이트합니다. 시작할 때 GitHub에 최신 릴리스만 묻습니다(사용자나 차에 대한 데이터는 보내지 않습니다).
  새 버전은 GitHub 릴리스에서 내려받고, 서명이 앱에 내장된 두 키 중 하나와 일치할 때만 설치하며, 그다음 Caruspex가 다시
  시작됩니다. "업데이트 자동 설치"가 켜져 있지 않으면 먼저 묻습니다. 둘 다 설정에서 끌 수 있습니다.

## 지원하는 차량

OBD-II 또는 EOBD가 있는 모든 차량: 유럽에서는 2001년 이후의 가솔린 차와 2004년 이후의 디젤 차, 미국에서는 1996년 이후입니다. 1990년경 이후의 오래된 VW, 아우디, 세아트, 슈코다는 KKL 케이블로 됩니다. 차량 페이지에서 해당 차에 어떤 방법이 되는지 알려 줍니다.

| 시대 | 버스 | 예 |
|---|---|---|
| 1995년경까지 | 제조사 고유 | 2x2 플러그의 KKL을 쓰는 VAG, 그 외에는 정비소 도구만 |
| 1996년에서 2003년경 | K-Line(ISO 9141-2, KWP2000) | 아우디 A2, VW 골프 IV, 토요타, 르노 |
| 2004년경 이후 | CAN(ISO 15765-4) | 아우디 A4 B7, VW 골프 V, 최근의 일본 차 |
| 미국 2005년경까지 | SAE J1850 PWM과 VPW | 포드, 쉐보레 |
| 최신 차 | UDS 기반 OBD(SAE J1979-2) | 미국에서는 2027년식부터 의무, 일부 최신 차에는 이미 적용. 자동으로 감지해 변환 |
| F 시리즈 이후의 BMW와 Mini | ENET(이더넷 위의 HSFZ) 또는 6F1 주소 지정의 D-CAN | 모든 제어 장치 |
| 2016년경 이후의 많은 차 | DoIP 케이블로 DoIP(ISO 13400) | 이더넷 위의 OBD, 자동으로 찾음 |
| 테슬라 Model 3와 Y | OBD 없음: 브로드캐스트 CAN 프레임 | 배터리, 셀, 온도, 속도, 주행거리계를 수신으로 얻음(진단 단자가 아니라 센터 콘솔 뒤쪽에 연결하는 어댑터 케이블 필요) |

순수 전기차는 OBD-II 배출가스 데이터를 제공하지 않아도 됩니다. 일부는 그래도 부분적으로 응답합니다. 응답이 전혀 없지만 버스에 통신이 있는 차는 Caruspex가 수신 전용으로 연결해 내장 팩이 아는 것을 읽습니다(지금까지는 테슬라 Model 3와 Y).

## 지원하는 어댑터

- **ELM327** 호환 어댑터 전부: USB, 클래식 Bluetooth(Windows와 Linux에서는 페어링 후 RFCOMM으로 직접, 또는 COM 포트로), **Bluetooth LE**
  (Vgate iCar Pro BLE, vLinker, OBDLink CX, Veepeak BLE 등 일반적인 GATT 서비스를 가진 어댑터.
  스캔으로 찾으며 페어링은 필요 없음), 또는 TCP를 통한 Wi-Fi
- F 시리즈 이후의 BMW와 Mini용 **ENET 케이블**(OBD에서 RJ45): Caruspex가 네트워크에서 차를 찾고
  (HSFZ, 포트 6811과 6801) 어댑터 칩 없이 이더넷으로 모든 제어 장치를 읽습니다. 컴퓨터에는
  자동 주소(169.254.x.x)가 필요하며, DHCP 응답이 없으면 Windows, macOS, Linux가 알아서 배정합니다.
  여기서도 Caruspex는 읽기만 합니다. 코딩과 플래싱은 E-Sys, ISTA, 튜닝 도구에 맡깁니다.
- 모든 **KKL 케이블(VAG 409.1)**. FTDI 또는 CP2102 기반 케이블은 K-Line에서 가장 싼
  복제품보다 훨씬 믿을 만합니다. KWP1281에는 정품 FTDI FT232RL을 권장합니다.
  OTG 어댑터가 있으면 Android 휴대폰에서도 쓸 수 있지만 읽기만 됩니다(0.36에서 추가, 아직 실제 차에서 테스트하지 않음).
- 오픈소스 **OpenDIAG 어댑터**(ESP32-S3): USB와 Bluetooth LE의 ELM327, 그리고 J2534 드라이버. 펌웨어는 [opendiag-firmware](https://github.com/maximus64/opendiag-firmware), 보드는 [opendiag-hardware](https://github.com/maximus64/opendiag-hardware)에 있습니다. USB와 Bluetooth LE로는 실제 차량에서 시험했고, J2534로는 아직 시험하지 않았습니다.

Delphi DS150E, Autocom, VAS 5054A 같은 전용 인터페이스는 ELM327 방식으로 통신하지 않으므로 지원하지 않습니다.

| 기능 | ELM327 | KKL 409.1 |
|---|---|---|
| 엔진 고장 읽기와 삭제 | 예 | 예 |
| 실시간 데이터, 프리즈 프레임, 준비 상태 | 예 | 예 |
| ABS, 에어백, 계기판, 편의 장치 | CAN으로, 약 2008년부터 | 예 |
| 제조사 측정 블록 | **아니요** | 예 |
| **스로틀 바디 적응** | **아니요** | 예 |

이것은 소프트웨어가 아니라 하드웨어의 한계입니다. KWP1281은 블록 프로토콜이고 바이트 하나하나에
상대편이 확인 응답을 합니다. ELM327 펌웨어는 요청과 응답의 한 쌍 전체만 처리할 수 있습니다.
KKL 케이블은 K-Line을 그대로 통과시키므로 Caruspex가 프로토콜을 직접 처리할 수 있습니다.

### 두 가지 VAG 프로토콜, 자동 감지

| 프로토콜 | 주로 쓰이는 곳 | 기본 설정 |
|---|---|---|
| KWP1281(블록 프로토콜) | 1.4 MPI 엔진 | 전용 명령(블록 0x28) |
| KWP2000(ISO 14230) | 보쉬 MED의 1.6 FSI | 당분간 막아 둠, 문서로 확인된 안전한 방법 없음 |

적응 채널과 액추에이터 테스트는 현재 KWP1281 경로에만 구현되어 있습니다. KWP2000에서는
앱이 조용히 실패하는 대신 그렇다고 알려 줍니다.

2004년경부터 2012년경까지의 VW, Audi, Seat, Skoda는 CAN에서 VW TP 2.0을 씁니다. 앱은 원시 CAN 인터페이스(J2534, SLCAN, SocketCAN, PCAN, Kvaser)를 통해 이 차량들의 모든 제어 장치에 접근합니다. 명령줄 프로그램(`caruspex_cli tp20`)은 ELM327 또는 STN 어댑터로도 할 수 있으며 읽기 전용입니다. 지금까지는 모의 제어 장치로만 테스트했고 실제 차량에서는 테스트하지 않았습니다.

## 주요 특징

- **완전한 진단 체계 두 가지**: 모든 ELM327 어댑터로 하는 표준 OBD-II/EOBD, 그리고 신호를 그대로 통과시키는 KKL K-Line 케이블로 하는 VW/Audi
  제조사 진단(KWP1281과 KWP2000).
- **프로토콜을 처음부터 직접 구현**: KWP1281은 모든 바이트에 그 1의 보수(one's complement)로 응답합니다.
  ELM327 펌웨어는 이것을 할 수 없습니다. Caruspex는 K-Line을 직접 구동하며, 5 baud 깨우기
  주소도 시리얼 브레이크 신호를 켜고 끄는 방식으로 한 비트씩 보내고 마감 시각 기반 타이밍을 써서, OS
  스케줄링 지터가 열 비트에 걸쳐 쌓이지 않게 합니다.
- **자동 프로토콜 감지**: 깨운 뒤 ECU가 보내는 두 개의 키 바이트로
  KWP1281인지 KWP2000(ISO 14230)인지 알 수 있고, Caruspex가 그에 맞게 전환합니다.
- **모듈식 Rust 워크스페이스**: 영역마다 crate 하나(어댑터 연결, 프로토콜, 네트워크와 CAN, 차량, 데이터,
  기록, 분석, 데모 차량, 명령줄 도구)가 있고 그 위에 Tauri 앱이 올라갑니다. 코어는 화면에 대해 아무것도 모르므로
  앱과 명령줄 도구가 똑같은 코드로 동작합니다.
- **차 없이도 테스트**: 모의 ECU(`crates/caruspex-protocols/tests/common/`)가
  바이트 단위 핸드셰이크를 재현하고, 가짜 게이트웨이가 ENET과 DoIP를 대신하고, 가짜 J2534 드라이버가 PassThru 경로를 다루며,
  Python ELM327 시뮬레이터로 앱을 처음부터 끝까지 실행해 볼 수 있습니다.
- **번역은 한 벌**: 코어와 화면이 `translations/<code>/`에 있는 같은 번역 파일을 함께 씁니다.
  20개 언어입니다. 코어는 영어 문구로 문구를 찾고, 화면은
  같은 파일로 자기 카탈로그를 만듭니다.
- **모든 차를 알아봅니다**: 제조사 코드 1,280개를 갖춘 VIN 디코더와 1980년 이후
  8,800개가 넘는 모델 세대의 카탈로그가 어떤 차가 연결되어 있고 무엇이 되는지 알려 줍니다.
- **내장 데모 차량**: 프로세스 안에서 동작하는 ELM327로, CAN 위에 엔진과 변속기가 있어
  하드웨어 없이 모든 것을 써 볼 수 있습니다.
- **손으로 입력하지 않고 생성한 데이터**: 약 16,000개의 고장 코드이며, 상당수는 `tools/gen_dtc.py`가 규칙적인 코드 계열
  (실린더별, 뱅크별, 산소 센서별)로부터 계산해 만듭니다.

## 기술 스택

| 영역 | 기술 |
|---|---|
| 언어 | Rust(edition 2024) |
| 화면 | Tauri 2, React 19, TypeScript, 빌드는 Vite |
| 라이브러리 | `serialport`(시리얼 포트), `btleplug`(Bluetooth LE), `libloading`(J2534 드라이버) |
| 현지화 | `translations/`에 있는 코어와 화면 공용 JSON 파일 한 벌, 20개 언어 |
| 빌드 | Cargo 워크스페이스, 화면은 npm |
| 테스트 | 모의 ECU, 가짜 게이트웨이, 가짜 J2534 드라이버를 대상으로 한 `cargo test` |
| 도구 | Python 3(코드와 표 생성기, 번역 검사, ELM327 시뮬레이터) |
| 플랫폼 | Windows 10과 11, Linux, macOS, Android |

<!-- tested -->
## 실제 테스트 결과

지금까지 Caruspex로 실제로 테스트해 본 것을 솔직하게 적었습니다. 나머지는 모두 규격에 따라 만들어졌고 모의 제어 장치, 가짜 게이트웨이, 가짜 드라이버로 테스트했지만 아직 실제 차에서는 테스트하지 않았습니다.

| 차량 | 인터페이스 | 되는 것 | 아직 남은 것 | 버전, 보고서 |
| --- | --- | --- | --- | --- |
| Acura TL II, 2000, V6 | ELM327 v1.5, Bluetooth | OBD로 실시간 데이터, 준비 상태, 고장 (차가 VIN을 알려 주지 않음) | 0.34.1에서 변경, 차에서는 아직 확인되지 않음 | 0.34.0, [#414](https://github.com/SenseiIssei/Caruspex/issues/414) |
| Audi A4 B7, 2007, 2.0 TDI | OBDLink EX, USB | • OBD로 VIN, 준비 상태, 고장<br>• 고장 읽음: 엔진, ABS, 에어백, 에어컨, 계기판, 이모빌라이저, 컴포트 시스템 | 제보자가 직접 빌드한 버전으로 확인, 배포 버전으로는 아직 미확인 | 0.40.0, [#615](https://github.com/SenseiIssei/Caruspex/issues/615) |
| Audi A4 B8, 2010, 2.0 TDI (CAHB) | OBD-Diag AGV4000B v1.3 | OBD로 VIN, 준비 상태, 고장 | 개별 제어 장치 | 0.29.0, [#137](https://github.com/SenseiIssei/Caruspex/issues/137) |
| Audi A6 C5 Avant, 2001, 1.8T (AWT) | KKL 케이블, VAG 409.1, FTDI FT232R | • 고장 읽음: 엔진, ABS, 에어백, 계기판<br>• 응답함: 이모빌라이저<br>• 측정 블록 | • 찾지 못함: 에어컨<br>• 0.30.0에서 변경, 차에서는 아직 확인되지 않음 | 0.29.0, [#69](https://github.com/SenseiIssei/Caruspex/issues/69) |
| Audi TT 8N, 1.8T (BAM) | KKL 케이블, FTDI FT232R | • 고장 읽음: 엔진, ABS, 에어백, 계기판<br>• 응답함: 이모빌라이저<br>• 측정 블록 | • 가끔만 응답함: ABS<br>• 찾지 못함: 에어컨<br>• 0.30.0에서 변경, 차에서는 아직 확인되지 않음 | 0.29.0 ([a2aaf94d](https://github.com/SenseiIssei/Caruspex/commit/a2aaf94d)), [#72](https://github.com/SenseiIssei/Caruspex/issues/72), [#110](https://github.com/SenseiIssei/Caruspex/issues/110), [#133](https://github.com/SenseiIssei/Caruspex/issues/133), 로그 포함 |
| BMW i4 G26 | ENET 네트워크 케이블 | • 제어 장치 28개와 그 고장<br>• 고전압 배터리와 주행거리 | 이 케이블로 읽는 OBD 값 | 0.28.0 ([84e3c5b5](https://github.com/SenseiIssei/Caruspex/commit/84e3c5b5)), [#117](https://github.com/SenseiIssei/Caruspex/issues/117), [#119](https://github.com/SenseiIssei/Caruspex/issues/119), 로그 포함 |
| Fiat Doblo, 2013, 1.6 Multijet | Vgate iCar Pro 2S, Bluetooth | OBD로 실시간 데이터, 준비 상태, 고장 (차가 VIN을 알려 주지 않음) | 개별 제어 장치 | 0.34.0, [#427](https://github.com/SenseiIssei/Caruspex/issues/427) |
| Ford E-350, 1999, V10 | ELM327 v1.5, Bluetooth | OBD로 실시간 데이터, 준비 상태, 고장 (차가 VIN을 알려 주지 않음) |  | 0.34.0, [#366](https://github.com/SenseiIssei/Caruspex/issues/366) |
| Ford F-150, 2017, 2.7 EcoBoost | OBDLink MX+, Bluetooth | • OBD로 VIN, 준비 상태, 고장<br>• 제어 장치 15개와 그 고장 |  | 0.41.0, [#713](https://github.com/SenseiIssei/Caruspex/issues/713) |
| Opel Combo E, 2020 | OpenDIAG, USB and Bluetooth LE | • OBD로 VIN, 준비 상태, 고장<br>• 고장 읽음: 엔진, ABS | 가끔만 응답함: ABS | 0.41.0, [#690](https://github.com/SenseiIssei/Caruspex/issues/690), [#692](https://github.com/SenseiIssei/Caruspex/issues/692) |
| Opel Zafira B, 2012 | OpenDIAG, USB and Bluetooth LE | OBD로 VIN, 준비 상태, 고장 | 개별 제어 장치 | 0.41.0, [#687](https://github.com/SenseiIssei/Caruspex/issues/687), [#689](https://github.com/SenseiIssei/Caruspex/issues/689) |
| VW Golf IV, 2001, 1.6 (AZD) | KKL 케이블, VAG 409.1, CH340 | • 고장 읽음: 엔진, ABS, 에어백, 에어컨, 계기판, 컴포트 시스템<br>• 고장 삭제: 엔진, ABS, 에어백, 에어컨, 컴포트 시스템 | • 가끔만 응답함: 에어백, 에어컨<br>• 제보자가 직접 빌드한 버전으로 확인, 배포 버전으로는 아직 미확인 | 0.39.0, [#605](https://github.com/SenseiIssei/Caruspex/issues/605) |
| 없음, 차 없이 한 어댑터 테스트 | STN2232 칩이 든 OBDLink | 칩, 펌웨어, 명령을 제대로 인식 |  |  |
|  | 그 밖의 모든 어댑터와 인터페이스 |  | 아직 실제 차에서 테스트하지 않음 |  |

내 차에서 Caruspex를 써 보셨나요? [테스트 보고서](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml)를 보내 주세요. 모든 보고서는 브랜드와 인터페이스별로 이 목록에 들어갑니다.
<!-- /tested -->

<!-- help -->
## 도울 수 있는 방법

Caruspex는 제가 여가 시간에 만드는 취미 프로젝트입니다. 혼자서는 할 수 없는 일이 있는데, 그 하나하나가 모든 사용자에게 도움이 됩니다.

- **내 차에서 써 보기.** 데모 차량을 제외하면 지금까지 거의 모든 것이 모의 제어 장치로만 테스트되었습니다. 차, 어댑터, 무엇이 되고 무엇이 안 됐는지를 적은 짧은 [테스트 보고서](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml)가 가장 큰 도움이 됩니다. 특히 다음이 필요합니다.
  - K-Line이 있는 차: 2005년경까지의 VW 그룹 차나 BMW E 시리즈 등, KKL 또는 OBDLink 케이블로 연결하는 차
  - VW 그룹 디젤 차: 엔진 제어 장치가 공회전 중과 주행 중에 매연 값을 읽는 확장 진단 세션을 허용하는지
  - DoIP가 있는 최신 차(VW MEB, Volvo, MBUX가 있는 Mercedes): 스캔으로 찾은 제어 장치 목록
  - 전기차, 특히 Tesla Model S와 X, BYD, Xpeng, NIO
- **기록 공유하기.** 앱에서 세션을 기록한 뒤 **기록 공유**를 사용하세요. 개인 데이터를 삭제하고, 무엇이든 컴퓨터 밖으로 나가기 전에 무엇이 남는지 보여 줍니다. 기록을 보면 차가 어떻게 응답하는지 정확히 알 수 있어서, 차가 여기 없어도 지원할 수 있습니다.
- **자유로운 출처 알려 주기.** 제조사 고유 고장 코드(예: BMW, Opel, Renault, PSA, Volvo), OBD 단자의 정확한 위치, 더 많은 차의 신호는 자유롭게 쓸 수 있는 출처(CC0, CC BY, CC BY-SA, MIT 또는 퍼블릭 도메인)에서만 들어갑니다. 그런 출처를 알고 계시면 링크와 함께 issue를 열어 주세요. 내 차의 단자가 어디에 있는지 알려 주시는 것도 도움이 됩니다.
- **번역 다듬기.** Caruspex는 20개 언어를 지원하지만, 대부분은 아직 원어민이 검토하지 않았습니다. 내 언어에서 어색한 부분이 있으면 [translations/TRANSLATING.md](translations/TRANSLATING.md)에서 고치는 방법을 볼 수 있습니다.
- **코드.** 풀 리퀘스트를 환영합니다. [CONTRIBUTING.md](CONTRIBUTING.md)를 참고하세요.
- **커피 한 잔 사 주기.** Caruspex는 무료이며 앞으로도 무료입니다. 정비소에 갈 일을 덜어 주었다면 [GitHub Sponsors](https://github.com/sponsors/SenseiIssei), [PayPal](https://paypal.me/DevMercySF) 또는 [Ko-fi](https://ko-fi.com/senseiissei)에서 후원할 수 있습니다.

[![Sponsors](https://senseiissei.github.io/Caruspex/sponsors.svg)](https://github.com/sponsors/SenseiIssei)
<!-- /help -->

## 다운로드

바로 쓸 수 있는 패키지는 [릴리스 페이지](https://github.com/SenseiIssei/Caruspex/releases)에 있습니다.

| 시스템 | 파일 | 비고 |
|---|---|---|
| Windows 10과 11, 64비트 | `Caruspex-<version>-windows-x64-setup.exe` | 관리자 권한 없이 설치되고 `caruspex_cli`를 검색 경로에 넣을 수 있습니다. 설치된 0.8을 그 자리에서 업데이트하며, WebView2 런타임은 없을 때만 설치합니다 |
| Windows 10과 11, 64비트 | `Caruspex-<version>-windows-x64.zip` | 포터블 버전. 압축을 풀고 실행하면 됩니다. WebView2 런타임이 필요하지만 Windows 10과 11에는 이미 있습니다 |
| macOS 13 이상, Apple Silicon | `Caruspex-<version>-macos.dmg` | 앱을 응용 프로그램으로 끌어다 놓기 |
| Linux, x86_64 | `Caruspex-<version>-linux-x86_64.AppImage` | `chmod +x` 후 실행 |
| Debian과 Ubuntu, 64비트 | `Caruspex-<version>-linux-amd64.deb` | `sudo apt install ./Caruspex-<version>-linux-amd64.deb`로 설치 |
| Android 8 이상 (ARM, 64비트) | `Caruspex-<version>-android-arm64.apk` | 파일을 열고 브라우저가 알 수 없는 앱을 설치하도록 한 번 허용하세요. Play 스토어에서 받은 앱이 아니어서 Android가 묻습니다. |
| 명령줄 도구만 | `caruspex_cli-<version>-windows-x64.zip`, `caruspex_cli-<version>-linux-x86_64.tar.gz`, `caruspex_cli-<version>-macos.tar.gz` | 스크립트와 서버용, 화면 없음 |

패키지는 아직 서명되어 있지 않아 시스템이 한 번 물어봅니다. Windows: "추가 정보", 그다음 "실행". macOS: 처음 열어 본 뒤 시스템 설정, 개인정보 보호 및 보안, "그래도 열기".

## 빌드

필요한 것: 안정 버전 Rust 툴체인(edition 2024, Rust 1.94 이상), npm이 포함된 Node 26, 그리고 생성기와 번역 검사용
Python 3. Linux에서는 화면과 어댑터 연결에 필요한 시스템 패키지도 필요합니다
(Debian과 Ubuntu에서의 이름).

```bash
sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config
```

Windows에는 Visual Studio의 C++ 도구([Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)의 "C++를 사용한 데스크톱 개발" 워크로드)와 WebView2 런타임(Windows 10과 11에 포함)이 필요하고, macOS에는 Xcode 명령줄 도구(`xcode-select --install`)가 필요합니다.

화면의 의존성을 한 번 설치한 다음 명령줄 도구와 앱을 빌드합니다.

```bash
npm --prefix app ci
```

```bash
cargo build --release -p caruspex-cli
```

```bash
npm --prefix app run tauri -- build
```

`npm --prefix app run dev:app`는 개발하는 동안 라이브 리로드와 함께 앱을 실행합니다. Tauri 창 없이
화면만 일반 브라우저에서 내장 데모 차량과 함께 실행할 수도 있습니다.

```bash
npm --prefix app run dev
```

`http://localhost:5287/?demo`를 열면 곧바로 데모 차량에 연결됩니다. `?lang=de`는 언어를,
`?theme=light`는 밝은 테마를 고릅니다. 예를 들어 `?demo&lang=de&theme=light`입니다. Tauri 셸이 없으면 어댑터에
접근할 수 없으므로 브라우저 버전은 데모 차량만 압니다.

### Linux의 시리얼 포트 권한

`sudo` 없이 어댑터에 접근하려면:

```bash
sudo usermod -aG dialout $USER
```

그런 다음 로그아웃했다가 다시 로그인하세요.

## 빌드 결과물

| 결과물 | 설명 |
|---|---|
| `target/release/caruspex` / `caruspex.exe` | Tauri 화면이 있는 앱(`tauri build`는 설치 프로그램과 번들도 `target/release/bundle/`에 씁니다) |
| `target/release/caruspex_cli` / `caruspex_cli.exe` | 같은 코어 위에서 동작하며 스크립트로 쓸 수 있는 명령줄 도구, [명령줄 도구](#명령줄-도구) 참고 |

### 패키지와 릴리스

`bash tools/package.sh`는 현재 시스템용 패키지를 `dist/`에 만듭니다. Windows에서는 설치 프로그램과
zip 두 개(설치 프로그램에는 [Inno Setup 6](https://jrsoftware.org/isinfo.php)이 필요), macOS에서는 dmg와 명령줄 압축 파일,
Linux에서는 AppImage, `.deb`, 명령줄 압축 파일입니다. 그다음 `bash tools/smoke_test.sh`가 사용자처럼 설치하거나
열어 보고, 두 프로그램을 실행한 뒤 다시 제거합니다. CI는 매번 두 가지를 모두 실행합니다.

릴리스는 태그에서 나옵니다. `bash tools/release.sh <version>`은 아무것도 푸시하지 않고 별도 브랜치에서 준비합니다.
`Cargo.toml`과 `app/package.json`의 버전을 설정하고, `changelog/<version>.md`(독일어와 영어)를 만들고,
검사, 테스트, 패키징, 스모크 테스트를 실행하며, README 스크린샷(`tools/screenshots.sh de`와
`tools/screenshots.sh en`)을 새로 만듭니다. 풀 리퀘스트가 병합되면 `v<version>` 태그를 붙이고 태그를 푸시합니다. CI가 세 시스템
모두를 빌드하고 패키지와 변경 목록을 담아 릴리스를 게시합니다.

CI(`.github/workflows/build.yml`)는 먼저 Linux에서 포맷 검사, 생성된 표 검사, 번역 검사,
화면 빌드, clippy를 실행한 다음 Windows, Linux, macOS에서 테스트, 패키징, 스모크 테스트를 합니다.
두 번째 워크플로(`.github/workflows/data-check.yml`)는 한 달에 한 번 상위 저장소에 새 VIN 코드, 차량, DBC 파일이 있는지 살펴보고
새로운 내용을 담은 이슈를 엽니다.

## 테스트

```bash
cargo test --workspace
```

약 2,000개의 테스트가 몇 분 만에 실행되며, 모두 차 없이 돌아갑니다. ELM327 응답 파서, 고장 코드
디코딩, PID 변환, 차량 프로필과 VIN 디코더, 데모 차량을 대상으로 한 OBD-II와 UDS 서비스,
모의 제어 장치를 대상으로 한 KWP1281과 KWP2000 전체 세션, 가짜 게이트웨이를 대상으로 한 ENET(HSFZ)과 DoIP,
가짜 장치와 드라이버를 대상으로 한 SLCAN, GVRET, candleLight, J2534 경로, 기록과 재생, 그리고 분석(상태 점검, 배터리 테스트,
트립 컴퓨터, 성능 타이머)을 다룹니다. 명령줄 테스트는 빌드한 `caruspex_cli`를 실행하고 그 출력을
`crates/caruspex-cli/tests/golden/`의 골든 파일과 비교합니다. 이 파일에는 이전 C++ 버전이 같은
명령에 대해 출력한 내용이 들어 있어, 옛 도구와 달라진 점이 있으면 바로 드러납니다.

CI가 테스트 외에 실행하는 검사:

```bash
cargo fmt --all --check
```

```bash
cargo clippy --workspace --all-targets -- -D warnings
```

```bash
python tools/i18n_rust.py --strict
```

```bash
npm --prefix app run build
```

처음 두 개는 포맷과 린트입니다. `tools/i18n_rust.py --strict`는 코어의 문구가 번역 파일에 없거나
20개 언어 중 하나에 번역이 빠져 있으면 실패합니다. 화면 빌드는 `I18N_STRICT=1`을 설정하면 자기
문구를 같은 방식으로 검사합니다. 생성된 표를 새로 만들려면 `python tools/gen_dtc.py`, `gen_vehicles.py`, `gen_ecus.py`,
`gen_pids.py`를 실행하세요. 커밋된 내용과 다르면 CI가 실패합니다.

## 차 없이 써 보기

가장 빠른 방법은 내장 데모 차량입니다. 연결 페이지에서 "데모 차량"을 고르거나 다음과 같이 시작하세요.

```bash
target/release/caruspex --demo --language en
```

`caruspex --help`는 앱의 모든 옵션을 보여 줍니다: `--tcp`, `--port`, `--bluetooth`, `--enet`, `--can`,
`--replay`, `--report`, `--language`, `--theme`, `--page`, `--shot`, `--size`.

Python 시뮬레이터는 K-Line 위의 아우디 A2 엔진을 흉내 내거나, `--can`을 주면 엔진과
변속기가 있는 CAN 차를 흉내 냅니다(헤더, ISO-TP, 제어 장치별 모드 06과 09).

```bash
python tools/mock_elm327.py --can
```

그런 다음 앱을 연결합니다(Windows에서는 실행 파일이 `target/release/caruspex.exe`입니다).

```bash
target/release/caruspex --tcp 127.0.0.1:35000 --language en
```

명령줄 도구도 시뮬레이터에 대해 쓸 수 있습니다.

```bash
target/release/caruspex_cli read --tcp 127.0.0.1:35000
```

### 명령줄 도구

`caruspex_cli <command>`에 `--demo`, `--tcp HOST[:PORT]`, `--port NAME [--baud N]`, `--enet HOST|auto`,
`--can SPEC` 또는 `--replay FILE`을 함께 씁니다.

| 명령 | 하는 일 |
|---|---|
| `read` | 경고등, 준비 상태(고장 삭제 이후와 이번 주행), 고장 코드. VIN으로 브랜드를 알 수 있으면 그 브랜드에서의 의미도 함께 |
| `vin` | VIN, 그것이 말해 주는 내용(제조사, 국가, 연식, 체크 디지트), 카탈로그에서 일치하는 차 |
| `freeze` | 모든 프리즈 프레임, 저장된 고장마다 하나씩 |
| `lifetime` | 새 차였을 때부터의 주행거리, 연료, 엔진 작동 시간. EU의 새 차는 2021년부터 이 값을 제공해야 합니다. 미확인: 응답 형식은 차 한 대에서만 확인했습니다 |
| `health` | 상태 점검: 고장, 준비 상태, 모드 06, 실시간 측정 계열(`--seconds N`, 기본값 15) |
| `probe` | 어댑터 테스트: ELM327의 정체, 아는 명령, 왕복 시간 |
| `uds` | CAN 위의 UDS: 모든 제어 장치의 식별 정보와 고장 메모리(자신의 주소는 `--ids A,B,...`) |
| `custom` | 내장 팩(`--pack NAME`) 또는 Torque CSV(`--csv FILE`)의 제조사 값과 사용자 지정 값, 한 번 |
| `log` | 실시간 데이터를 CSV로 한 줄씩 파일이나 표준 출력에 기록(`--pids 0C,0D`, `--every MS`, `--seconds N`). 하루가 지나도 1분 뒤와 똑같이 적은 메모리만 씁니다 |
| `pids` | 차가 제공하는 실시간 데이터(모드 01)를 CSV로, `--json`을 쓰면 JSON으로 출력. CSV에는 VIN이 없습니다 |
| `live`, `info`, `clear`, `ecus`, `ports`, `kklcheck` | 실시간 데이터, VIN과 첫 번째 프리즈 프레임, 삭제(모두 제어 장치별), 시리얼 포트, KKL 케이블 자가 테스트 |
| `enet`, `interfaces` | 네트워크에서 BMW와 Mini 차량 및 DoIP 차량을 찾고, 이 컴퓨터의 CAN 인터페이스(J2534 드라이버, SocketCAN)를 나열 |
| `mcp` | MCP 서버: Claude Desktop, Claude Code, VS Code, Cursor 같은 AI 프로그램이 Caruspex를 통해 차를 읽습니다. [docs/mcp.md](docs/mcp.md) 참고 |
| `version`, `help` | 프로그램 버전, 전체 명령과 옵션 목록 |

`--json`은 `read`, `clear`, `live`, `vin`, `health`, `probe`, `freeze`, `info`, `ecus`, `uds`, `custom`을 스크립트용 JSON으로 출력하고, `--record FILE`은
어댑터와의 세션 전체를 `--replay`용으로 저장하며, `--fast-timing`은 어댑터를 공격적인 적응형
타이밍으로 바꾸고, `-v`는 어댑터 명령을 모두 기록합니다(`--json`과 함께 쓰면 stderr로). `caruspex_cli help`에서 전부 볼 수 있습니다.
`--no-can`은 2003년이나 2004년식 토요타 4Runner에서 CAN을 쓰지 않게 합니다(시도만 해도 차체 자세 제어가 흐트러질 수 있습니다).

```bash
target/release/caruspex_cli health --demo --json > health.json
```

이 페이지의 스크린샷은 데모 차량에서 가져온 것이며 앱이 직접 찍었습니다.
`--demo --page faults --shot shot.png --size 1440x920`은 페이지를 열고, 몇 초 뒤 창 이미지를 저장한 다음
종료합니다(`tools/screenshots.sh`는 전체 세트를 찍습니다).

## 프로젝트 구조

```
crates/caruspex-i18n/       언어: 독일어와 영어는 코드 안에, 나머지 17개는 translations/에서
crates/caruspex-vehicles/   VIN 디코더와 차량 카탈로그(브랜드, 모델, 세대, 단자, 버스)
crates/caruspex-data/       고장 코드, PID, 제어 장치 주소, 코드와 부품의 대응
crates/caruspex-link/       어댑터로 가는 길(시리얼, TCP, Bluetooth LE), ELM327 드라이버, 어댑터 테스트
crates/caruspex-protocols/  OBD-II, UDS, KWP2000, KWP1281(K-Line, 바이트 단위)
crates/caruspex-net/        BMW ENET(HSFZ), DoIP, SLCAN, GVRET, candleLight, SocketCAN, J2534 PassThru
crates/caruspex-record/     기록과 재생, 사용자 지정 값(Torque CSV, PID 팩), JSON 작성기
crates/caruspex-analysis/   상태 점검, 주행 사이클 안내, 트립 컴퓨터, 성능 타이머, 배터리 테스트
crates/caruspex-demo/       내장 데모 차량: 모의 제어 장치가 있는 ELM327
crates/caruspex-local/      앱이 자신의 연결을 caruspex_cli mcp에 빌려주는 로컬 파이프 또는 소켓
crates/caruspex-mcp/        AI 프로그램용 MCP 서버(caruspex_cli mcp)
crates/caruspex-cli/        명령줄 도구와 골든 파일 테스트
app/src/                    화면: React 20와 TypeScript(페이지, 셸, 상태, 보고서, i18n)
app/src-tauri/              Tauri 앱: 창, 명령, 업데이터, 명령줄 옵션
translations/               코어와 화면 공용 번역 파일, 20개 언어
data/                       손으로 관리하는 CSV 차량 카탈로그, 제어 장치와 PID 소스
tools/                      생성기, 번역 검사, 패키징, 릴리스와 스크린샷 스크립트, ELM327 시뮬레이터
docs/                       README의 스크린샷
packaging/                  Windows 설치 프로그램 스크립트, Linux desktop 파일, macOS Info.plist
changelog/                  버전별 릴리스 노트, 독일어와 영어
```

고장 코드 데이터베이스는 생성됩니다. `tools/gen_dtc.py`가 규칙적인 EOBD 코드 계열과
`tools/dtc/`에 있는 엄선한 목록을 `crates/caruspex-data/src/generated/*.rs`로 펼칩니다. 데이터를 바꾼 뒤에는 다시 실행하세요.

```bash
python tools/gen_dtc.py
```

차량 카탈로그도 같은 방식입니다. `data/vehicles/`의 CSV 파일을 고친 다음 다음을 실행하세요.

```bash
python tools/gen_vehicles.py
```

제어 장치 주소와 PID 팩에는 `tools/gen_ecus.py`와 `tools/gen_pids.py`가 있습니다. 번역은
[translations/TRANSLATING.md](translations/TRANSLATING.md)에 설명되어 있습니다. 코드에 문구를 추가한 뒤에는
`python tools/i18n_rust.py`가 아직 번역해야 할 것을 나열해 줍니다.

## 코드 삭제에 대한 참고

OBD 모드 04는 고장 메모리, 프리즈 프레임, 준비 상태 모니터를 삭제합니다. 삭제한 직후에는
차가 완전한 주행 사이클을 여러 번 마칠 때까지 배출가스 검사에 통과하지 못하며, 원인이 아직
남아 있는 코드는 잠깐 달리면 다시 나타납니다. 삭제하는 것은 수리가 아닙니다.

<!-- people -->
## 기여자

코드, 데이터, 번역:

<a href="https://github.com/SenseiIssei"><img src="https://github.com/SenseiIssei.png?size=96" width="48" height="48" alt="SenseiIssei" title="SenseiIssei"></a>
<a href="https://github.com/lkusinski"><img src="https://github.com/lkusinski.png?size=96" width="48" height="48" alt="lkusinski" title="lkusinski"></a>
<a href="https://github.com/davidelang"><img src="https://github.com/davidelang.png?size=96" width="48" height="48" alt="davidelang" title="davidelang"></a>
<a href="https://github.com/a0548499477"><img src="https://github.com/a0548499477.png?size=96" width="48" height="48" alt="a0548499477" title="a0548499477"></a>
<a href="https://github.com/iceyy-y"><img src="https://github.com/iceyy-y.png?size=96" width="48" height="48" alt="iceyy-y" title="iceyy-y"></a>
<a href="https://github.com/mhdwasi"><img src="https://github.com/mhdwasi.png?size=96" width="48" height="48" alt="mhdwasi" title="mhdwasi"></a>
<a href="https://github.com/matt2005"><img src="https://github.com/matt2005.png?size=96" width="48" height="48" alt="matt2005" title="matt2005"></a>
<a href="https://github.com/peter9811"><img src="https://github.com/peter9811.png?size=96" width="48" height="48" alt="peter9811" title="peter9811"></a>
<a href="https://github.com/MauroKinjuk"><img src="https://github.com/MauroKinjuk.png?size=96" width="48" height="48" alt="MauroKinjuk" title="MauroKinjuk"></a>
<a href="https://github.com/janokary"><img src="https://github.com/janokary.png?size=96" width="48" height="48" alt="janokary" title="janokary"></a>
<a href="https://github.com/pgibertini"><img src="https://github.com/pgibertini.png?size=96" width="48" height="48" alt="pgibertini" title="pgibertini"></a>

[SenseiIssei](https://github.com/SenseiIssei) · [lkusinski](https://github.com/lkusinski) · [davidelang](https://github.com/davidelang) · [a0548499477](https://github.com/a0548499477) · [iceyy-y](https://github.com/iceyy-y) · [mhdwasi](https://github.com/mhdwasi) · [matt2005](https://github.com/matt2005) · [peter9811](https://github.com/peter9811) · [MauroKinjuk](https://github.com/MauroKinjuk) · [janokary](https://github.com/janokary) · [pgibertini](https://github.com/pgibertini)

실제 차량과 컴퓨터에서 보내 주어 수정으로 이어진 제보: [harrifi](https://github.com/harrifi), [FranzBranntvino](https://github.com/FranzBranntvino), [rb9b45n62s-spec](https://github.com/rb9b45n62s-spec), [San0M](https://github.com/San0M), [tolgakurtuluss](https://github.com/tolgakurtuluss), [xiaolong100](https://github.com/xiaolong100), [Frosty-Teh-Snowman](https://github.com/Frosty-Teh-Snowman), [pgibertini](https://github.com/pgibertini)
<!-- /people -->

<!-- legal -->
## 안전과 책임

Caruspex는 무료 취미 프로젝트이며 [MIT 라이선스](LICENSE)에 적힌 대로 어떠한 보증도 없이 제공됩니다. 사용에 따른 위험은 사용자에게 있습니다.

- 주행 중에는 절대 조작하지 마세요. 설정은 차를 세운 상태에서 하고, 실시간 데이터는 동승자가 지켜볼 수 있습니다.
- 고장 삭제, 액추에이터 테스트, 기본 설정은 차를 실제로 작동시킵니다. Caruspex는 각각을 실행하기 전에 묻습니다. 차를 세우고 움직이지 않게 고정한 상태에서, 작업이 허락된 차량에서만 하세요.
- Caruspex는 정비소를 대신하지 않습니다. 고장 코드는 증상을 알려 줄 뿐 항상 원인을 알려 주지는 않습니다. 브레이크, 에어백, 조향 장치 등 안전에 중요한 모든 것은 전문가에게 맡기세요.
- 삭제는 수리가 아닙니다. 삭제한 고장과 초기화된 준비 상태 모니터 때문에 배출가스 검사나 자동차 검사에 불합격할 수 있습니다.
- Caruspex는 주행거리, 이모빌라이저, 키, 배출가스 제어 장치, 타코그래프를 바꾸지 않으며, 프로젝트는 이런 기능을 넣는 기여를 받지 않습니다. 주행거리계, 배출가스 제어 장치, 타코그래프를 조작하는 것은 많은 나라에서 불법입니다.

## 상표

자동차 제조사, 모델, 어댑터, 프로그램, 표준의 이름(예: Volkswagen, Audi, BMW, Mercedes-Benz, Tesla, OBDLink, ELM327, VCDS, ISTA)은 각 소유자의 상표입니다. Caruspex가 어떤 차, 어댑터, 인터페이스와 함께 동작하는지 알리기 위해서만 쓰입니다. Caruspex는 독립 프로젝트이며 어떤 자동차 제조사, 어댑터 제조사, 소프트웨어 공급자와도 제휴 관계가 없고 이들의 승인이나 후원도 받지 않습니다. 앱과 이 저장소는 이들 회사의 로고를 사용하지 않습니다.

## 라이선스와 출처

코드는 MIT 라이선스를 따릅니다. [LICENSE](LICENSE)를 참고하세요. 프로그램에 들어 있는 라이브러리와 그 라이선스는 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)에 있으며, 앱은 설정에서 보여 줍니다. 프로그램에 들어 있는 데이터:

- 약 640개 차량의 제조사 값. [OBDb](https://github.com/OBDb)에서 변환했으며 OBDb와 마찬가지로 CC BY-SA 4.0입니다. 코드와 분리되어 [data/obdb](data/obdb)에 라이선스와 출처 목록([ATTRIBUTION.md](data/obdb/ATTRIBUTION.md))과 함께 있습니다.
- CAN 신호 정의는 [opendbc](https://github.com/commaai/opendbc)(comma.ai)와 [model3dbc](https://github.com/joshwardell/model3dbc)에서, MIT 라이선스([data/opendbc](data/opendbc), [data/tesla](data/tesla)).
- 현대 아이오닉과 코나, 기아 e-니로, 닛산 리프, 르노 조에의 배터리 값은 OBDb(CC BY-SA 4.0, 이 데이터 팩들도 같음), [Open Vehicle Monitoring System](https://github.com/openvehicles/Open-Vehicle-Monitoring-System-3), [evDash](https://github.com/nickn17/evDash)(둘 다 MIT)를 따릅니다: [data/pids](data/pids) ([ATTRIBUTION.md](data/pids/ATTRIBUTION.md)).
- 엔진 코드는 위키백과 문서에서, CC BY-SA 4.0([data/engines](data/engines), 각 행에 문서와 버전 표시).
- VIN 제조사 코드는 [NHTSA vPIC](https://vpic.nhtsa.dot.gov)(퍼블릭 도메인)와 [Wikidata](https://www.wikidata.org)(CC0)에서 확인했습니다. 모델 코드와 여러 제조사가 함께 쓰는 코드는 [NHTSA 불만 신고 데이터](https://www.nhtsa.gov/nhtsa-datasets-and-apis)(퍼블릭 도메인)와 네덜란드 차량 등록부 RDW(CC0)의 집계로 확인했습니다. [위키책의 WMI 목록](https://en.wikibooks.org/wiki/Vehicle_Identification_Numbers_%28VIN_codes%29/World_Manufacturer_Identifier_%28WMI%29)에만 있는 코드는 CC BY-SA 4.0이며 [data/wmi](data/wmi)에 따로 둡니다. VIN으로 알아낸 모델은 뉴질랜드(NZTA Waka Kotahi), 핀란드(Traficom), 우크라이나(내무부), 스페인(DGT)의 공개 차량 등록 데이터 집계에서 가져왔습니다(CC BY). 일본용 차량의 차대번호는 일본 국토교통성 [MLIT](https://www.mlit.go.jp/jidosha/) 목록도 편집하여 사용했습니다(Public Data License 1.0).
- 차량 치수는 [Wikidata](https://www.wikidata.org) / [RDW Open Data](https://opendata.rdw.nl)에서, CC0.
- 브랜드와 모델의 중국어, 일본어, 한국어 이름은 [Wikidata](https://www.wikidata.org)에서, CC0. 번체자와 간체자는 [Unihan 데이터베이스](https://www.unicode.org/reports/tr38/)에서, Unicode License V3.
- SIL Open Font License 1.1 글꼴: JetBrains Mono ([OFL.txt](resources/fonts/OFL.txt)), Inter ([OFL-Inter.txt](resources/fonts/OFL-Inter.txt)), Plus Jakarta Sans ([OFL-PlusJakartaSans.txt](resources/fonts/OFL-PlusJakartaSans.txt)).
<!-- /legal -->
