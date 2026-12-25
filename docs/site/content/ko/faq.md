# 자주 묻는 질문

## Caruspex는 유료인가요?

아니요. Caruspex는 MIT 라이선스의 자유 소프트웨어이고, 광고도, 계정도, 유료 추가 기능도 없어요.

## 어떤 어댑터를 사야 하나요?

대부분의 사람에게는 FTDI나 CH340 칩이 들어간 USB ELM327, 또는 OBDLink(Bluetooth나 USB)가 가장 좋은 출발점이에요. 2004년경 이전의 VW, Audi, Seat, Skoda라면 [KKL 케이블](kkl.md)을, F 시리즈 이후의 BMW와 Mini라면 [ENET 케이블](enet.md)을 추가하세요. [인터페이스 개요](interfaces.md)에서 비교해 볼 수 있어요.

## 제 차에서도 되나요?

OBD-II나 EOBD가 있는 차라면 엔진은 다 돼요: 유럽에서는 2001년 이후 가솔린차와 2004년 이후 디젤차, 미국에서는 1996년 이후 차예요. 1990년경 이후의 오래된 VW 그룹 차는 KKL 케이블로 돼요. 어떤 차에 어떤 방법이 맞는지는 **차량** 페이지에서 알려 줘요. Euro 5 이후의 오토바이는 진단 플러그용 변환 케이블이 있으면 돼요.

## 제 차에서 테스트해 봤나요?

Caruspex는 시뮬레이션한 제어 장치로 테스트하고 있어요. {{tested-cars}} [테스트 보고서](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml)로 도와주세요.

## Caruspex 때문에 차가 고장 날 수 있나요?

Caruspex는 주로 읽기만 해요. 쓰기는 먼저 물어본 뒤에만 해요. 고장 코드 삭제, 그리고 VAG KKL 케이블에서는 액추에이터 테스트와 스로틀 기본 설정(KWP1281에서만)이에요. 코딩도, 플래싱도, 적응값 변경도 절대 하지 않아요. 운전 중에는 쓰지 마세요.

## 주행 거리나 이모빌라이저를 바꾸거나 기능을 코딩할 수 있나요?

아니요, 앞으로도 하지 않을 거예요. 키, 에어백과 사고 데이터, 브레이크, 조향, 배출가스 저감 장치, 플래싱도 마찬가지예요. 법적으로 민감하거나 위험하고, 이 도구의 목적도 아니에요. 기능 코딩도 하지 않아요.

지금까지 있는 기능: Caruspex는 내장 데모 차량의 정비 알림을 초기화할 수 있어요. 먼저 물어보고, 이전 값을 저장하고, 쓴 값을 다시 읽어 확인하고, 변경을 되돌릴 수 있어요. 실제 차량에서는 거부해요. 실제 차량에서 시험해 본 적은 한 번도 없어요.

## 어댑터는 버전 2.1이라고 하는데 왜 일부 기능이 안 되나요?

저렴한 어댑터 상당수는 실제보다 새로운 ELM327 버전이라고 보고해요. **어댑터 시험**으로 그 어댑터가 실제로 아는 명령을 알아낼 수 있어요.

## 오래된 차에서는 왜 값이 느린가요?

K-Line을 쓰는 차(유럽에서 대략 2001년부터 2007년)는 원래 응답이 느리게 설계되어 있어요. CAN 차는 훨씬 빨라요.

## Caruspex가 제 데이터를 어딘가로 보내나요?

아니요. 업데이트 확인만 GitHub에 최신 버전을 묻는데, 그것도 "예"라고 답한 뒤에만이고 언제든 바꿀 수 있어요. [개인정보](privacy.md)를 참고하세요.

## 어떻게 도울 수 있나요?

내 차의 테스트 보고서를 보내거나, 기록을 공유하거나, 버그를 보고하거나, 번역을 개선해 주세요: 안내서는 [TRANSLATING.md](https://github.com/SenseiIssei/Caruspex/blob/main/translations/TRANSLATING.md)이고, 설정의 **번역 개선** 버튼으로도 열 수 있어요.

코드도 환영합니다. [CONTRIBUTING.md](https://github.com/SenseiIssei/Caruspex/blob/main/CONTRIBUTING.md)(영어)에 Caruspex를 빌드하는 방법과 pull request에 필요한 것이 설명되어 있습니다.

## 질문이나 문제가 있나요? {#contact}

[dev@senseiissei.dev](mailto:dev@senseiissei.dev)로 메일을 보내거나 [GitHub](https://github.com/SenseiIssei/Caruspex/issues/new/choose)에 글을 남겨 주세요. 둘 다 괜찮아요. GitHub의 글은 누구나 읽을 수 있어요. 공유하고 싶지 않다면 차대번호나 다른 개인 정보는 적지 마세요.
