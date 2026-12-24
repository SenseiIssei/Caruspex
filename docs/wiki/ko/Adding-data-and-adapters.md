<!-- en: dc3e4280 -->
# 데이터와 어댑터 추가

가장 자주 하는 변경을 짧게 정리했어요. 자세한 내용은 [CONTRIBUTING.md](../../CONTRIBUTING.md#common-changes-step-by-step)에 있어요. 아직 코드가 없나요? 출처를 적은 [보고](Reporting-a-problem.md)만으로도 도움이 돼요.

## 차량

1. `data/vehicles/`에서 맞는 파일에 모델 세대마다 한 줄씩 추가하고, 마지막 열에 출처를 적어요. 새 브랜드는 먼저 `brands.csv`에 넣어요.
2. 진단 단자의 정확한 위치를 안다면 `data/obd_sockets.csv`에 추가해요.
3. 생성기와 테스트를 실행해요.

```bash
python tools/gen_vehicles.py
python tools/gen_shapes.py
python app/scripts/extract-catalog.py
cargo test -p caruspex-vehicles
```

## 고장 코드

1. 범용 코드는 `tools/dtc/generic.py`와 `extended.csv`에, 제조사 코드는 `brand_codes.csv`와 `brands.py`에 있어요.
2. 출처를 적어요. 독립된 출처가 두 곳이면 *confirmed*(확인됨), 아니면 *single*(단일 출처)로 치고, 앱도 그렇게 알려 줘요.
3. `python tools/gen_dtc.py`를 실행해요. 새 문구에는 모든 언어가 필요해요. [번역](Translations.md)을 참고하세요.

## 제어 장치

`data/ecus/`의 해당 브랜드 파일에 주소, 독일어와 영어 이름, 출처를 담은 한 줄을 추가해요. `python tools/gen_ecus.py`를 실행해요. 그 장치를 조회하면 차의 경보가 울릴 수 있다면 `alarm` 열에 표시해요.

## 제조사 값

`data/pids/`의 CSV 파일이며, Torque 앱 형식에 열 몇 개가 더 붙어 있어요. 값마다 출처를 적어요. `python tools/gen_pids.py`를 실행한 뒤, 기록 파일로 팩을 시험해요.

```bash
cargo run -p caruspex-cli -- custom --replay session.jsonl --pack <id>
```

`data/obdb/`와 `data/opendbc/`의 값은 다른 프로젝트에서 온 것이에요. 수정은 그쪽에서 하세요.

## 어댑터

1. ELM327에 이르는 새로운 방식은 `caruspex-link`의 `Transport`를 구현해요. K 라인 케이블은 `ByteStream`을 구현해요. 네트워크나 CAN 인터페이스는 `caruspex-net`에 들어가고, 마지막에는 ELM327처럼 응답하는 형태가 돼요.
2. 장치를 흉내 낸 것으로 테스트해요.
3. 워커에 작업 하나, 명령 하나, 연결 페이지에 선택 항목을 추가해요.
4. 웹사이트와 이 위키에 문서를 쓰고, 테스트 보고서 양식에도 추가해요.

## 테스트한 차

`data/tested.json`에 공개 보고서 번호와 함께 항목을 추가해요. 그다음 `python tools/readme_languages.py`를 실행해요.
