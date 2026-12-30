<!-- en: dc3e4280 -->
# 데이터와 어댑터 추가

가장 흔한 변경 작업을 짧게 정리했습니다. 자세한 내용은 [CONTRIBUTING.md](../../CONTRIBUTING.md#common-changes-step-by-step)에 있습니다. 아직 코드를 작성하지 않았더라도, 출처를 적은 [보고](Reporting-a-problem.md)만으로 도움이 됩니다.

## 차량

1. `data/vehicles/`의 해당 파일에 모델 세대마다 한 줄씩 추가하고, 마지막 열에 출처를 적으세요. 새 브랜드는 먼저 `brands.csv`에 넣으세요.
2. 진단 단자의 정확한 위치를 안다면 `data/obd_sockets.csv`에 추가하세요.
3. 생성기와 테스트를 실행하세요.

```bash
python tools/gen_vehicles.py
python tools/gen_shapes.py
python app/scripts/extract-catalog.py
cargo test -p caruspex-vehicles
```

## 고장 코드

1. 범용 코드는 `tools/dtc/generic.py`와 `extended.csv`에, 제조사 코드는 `brand_codes.csv`와 `brands.py`에 있습니다.
2. 출처를 적으세요. 서로 독립된 출처가 두 곳이면 *confirmed*(확인됨), 아니면 *single*(단일 출처)로 분류되며, 앱에도 그렇게 표시됩니다.
3. `python tools/gen_dtc.py`를 실행하세요. 새 문구는 모든 언어로 필요합니다. [번역](Translations.md)을 참고하세요.

## 제어 장치

`data/ecus/`의 해당 브랜드 파일에 주소, 독일어와 영어 이름, 출처를 담은 줄을 추가하세요. 그다음 `python tools/gen_ecus.py`를 실행하세요. 그 장치를 조회할 때 차의 경보가 울릴 수 있다면 `alarm` 열에 표시하세요.

## 제조사 값

`data/pids/`에 있는 CSV 파일이며, Torque 앱의 형식에 열 몇 개를 더한 것입니다. 값마다 출처를 적습니다. `python tools/gen_pids.py`를 실행한 뒤, 기록으로 팩을 테스트해 보세요.

```bash
cargo run -p caruspex-cli -- custom --replay session.jsonl --pack <id>
```

`data/obdb/`와 `data/opendbc/`의 값은 다른 프로젝트에서 온 것입니다. 수정은 그 프로젝트에서 하세요.

## 어댑터

1. ELM327에 연결하는 새로운 방법은 `caruspex-link`의 `Transport`를 구현합니다. K-Line 케이블은 `ByteStream`을 구현합니다. 네트워크나 CAN 인터페이스는 `caruspex-net`에 넣으며, 최종적으로 ELM327처럼 응답하는 형태가 되어야 합니다.
2. 장치를 흉내 낸 모형으로 테스트하세요.
3. 워커의 작업, 명령, 연결 페이지의 선택 항목을 추가하세요.
4. 웹사이트와 이 위키에 문서를 쓰고, 테스트 보고서 양식에도 추가하세요.

## 테스트한 차량

`data/tested.json`에 공개 보고서 번호와 함께 항목을 추가하세요. 그다음 `python tools/readme_languages.py`를 실행하세요.
