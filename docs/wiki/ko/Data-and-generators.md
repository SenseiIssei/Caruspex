<!-- en: 01a969fb -->
# 데이터와 생성기

Caruspex의 지식은 텍스트 파일에 담겨 있어요. Python 스크립트가 이것을 Rust 표로 바꾸고, 그 표가 프로그램에 함께 빌드돼요. **`generated` 폴더의 파일은 절대 직접 고치지 마세요**: 원본을 바꾸고 생성기를 실행하세요. CI가 둘을 비교해요.

| 데이터 | 원본 | 생성기 |
|---|---|---|
| 고장 코드, 원인, 점검 방법 | `tools/dtc/` | `tools/gen_dtc.py` |
| 차량, 진단 단자 위치 | `data/vehicles/`, `data/obd_sockets.csv` | `tools/gen_vehicles.py` |
| 제어 장치 주소 | `data/ecus/` | `tools/gen_ecus.py` |
| 제조사 값 팩 | `data/pids/` | `tools/gen_pids.py` |
| OBDb와 opendbc의 값 | `data/obdb/`, `data/opendbc/` | `tools/gen_obdb.py`, `tools/gen_opendbc.py` |
| 엔진 코드 | `data/engines/` | `tools/gen_engines.py` |
| VIN의 제조사 코드 | `data/wmi/` | `tools/gen_wmi.py` |
| 치수 | `data/dimensions_manual.csv`, `data/wikidata/`, `data/rdw/` | `tools/gen_dimensions.py` |
| 3D 보기용 차체 모양 | `data/shapes/` | `tools/gen_shapes.py` |
| 리콜 | 관계 당국 | `tools/gen_recalls.py` |
| 테스트한 차량 | `data/tested.json` | `tools/readme_languages.py` |

각 파일의 열은 해당 생성기 맨 위에 설명되어 있어요.

## 데이터 규칙

- **모든 행에는 출처가 필요해요.** 출처는 자유로운 것이어야 해요: 퍼블릭 도메인, CC0, CC BY, CC BY-SA, 또는 허용적 라이선스.
- 제조사 소프트웨어, 유료 데이터베이스, 유료 표준, 포럼, 유출 문서, GPL 프로젝트에서는 아무것도 가져오지 않아요.
- 표현이 아니라 사실을 가져와요. 문구는 Caruspex가 직접 쓴 거예요.
- CC BY-SA 데이터는 라이선스와 함께 별도 폴더에 둬요.
- 틀린 공식은 없는 것보다 나빠요. 출처가 확실하지 않으면 그 값은 빼세요.

살펴본 모든 출처는 쓸 수 없었던 것까지 [docs/code-sources.md](../code-sources.md)에 있어요.

## 네트워크

생성기는 오프라인에서 작동해요. `--fetch`가 붙은 것만 출처에서 `.cache` 폴더로 내려받아요. 한 달에 한 번 워크플로가 출처의 새 소식을 확인하고 이슈를 열어요.
