<!-- en: cfdd6d38 -->
# 명령줄

`caruspex_cli`는 앱이 창에서 하는 일을 창 없이 합니다. 스크립트와 서버에서 쓰거나 터미널을 좋아하는 분을 위한 도구입니다. Windows 설치 프로그램에 함께 들어 있고, Windows, Linux, macOS용 별도 압축 파일로도 받을 수 있습니다.

## 첫 예제

```bash
# 차 없이
caruspex_cli read --demo

# 포트를 찾고, 고장과 준비 상태 읽기
caruspex_cli ports
caruspex_cli read --port COM5

# Wi-Fi 어댑터, 그리고 네트워크 케이블로 연결한 BMW
caruspex_cli read --tcp 192.168.0.10
caruspex_cli ecus --enet auto

# 독일어 PDF 보고서
caruspex_cli report --port COM5 --lang de report.pdf
```

포트 이름은 Linux에서는 `/dev/ttyUSB0`, macOS에서는 `/dev/cu.usbserial-...` 같은 형태입니다.

## 더 많은 예제

```bash
# 실시간 데이터를 CSV로: 엔진 회전수, 차속, 냉각수를 1초에 두 번씩 1분 동안
caruspex_cli log --port COM5 --pids 0C,0D,05 --every 500 --seconds 60 drive.csv

# 다른 프로그램에서 쓰기
caruspex_cli read --port COM5 --json

# 차 없이 KKL 케이블을 테스트한 뒤, 구형 폭스바겐 스캔
caruspex_cli kklcheck --port COM3
caruspex_cli kkl --port COM3
caruspex_cli kkl --port COM3 --address 01 --groups 1,2,3

# 특정 모델의 제조사 값
caruspex_cli custom --pack "obdb:toyota prius 2018"

# 세션을 기록하고 나중에 재생
caruspex_cli read --port COM5 --record session.jsonl
caruspex_cli read --replay session.jsonl

# 기록을 데모용 차로 만들기
caruspex_cli pack-from-recording session.jsonl -o mycar.json
caruspex_cli read --demo-pack mycar.json

# 문제 보고서, 또는 보고서가 들어 있는 이슈의 본문
caruspex_cli read-report issue.txt
caruspex_cli read-report issue.txt -o case.jsonl

# 트럭
caruspex_cli j1939 --port COM5
```

## 모든 명령과 옵션

다음은 `caruspex_cli help`의 출력입니다.

```text
{{cli-usage}}
```

## 알아 두면 좋은 것

- `clear`와 `j1939 --clear`는 `y`라고 답해야만 고장 메모리를 삭제합니다. 스크립트에서는 `--yes`로 질문을 건너뜁니다. 먼저 [삭제하면 일어나는 일](Faults-and-what-to-do.md#clearing-faults)을 읽으세요. 나머지 명령은 모두 읽기만 합니다. `mcp`에서는 삭제를 먼저 허용해야 합니다.
- `caruspex_cli mcp`는 [AI 프로그램](AI-programs.md)을 위한 명령입니다. 터미널에서 실행하면 기다리기만 합니다.
- `status`와 `misfires`를 읽지 못하면 `ecus --json`은 그 값을 `null`로 내보내고 이유를 함께 알려 줍니다.
- `-v`는 VIN, 일련번호, 주소를 가리므로 출력된 줄을 그대로 공개해도 됩니다. `--include-vin`을 붙이면 전부 보여 줍니다.
- `log`는 기존 파일을 절대 덮어쓰지 않습니다.
- `--json`이나 CSV를 표준 출력으로 내보낼 때 `-v`의 줄은 표준 오류로 나갑니다.
- `--did`에는 `--ids`가, `--groups`에는 `--address`가 필요합니다.

## 종료 코드

| 코드 | 의미 |
|---|---|
| 0 | 모두 정상 |
| 1 | 잘못된 명령이나 옵션, 또는 `log`의 파일이 이미 있음 |
| 2 | 포트나 연결을 열 수 없음 |
| 3 | 어댑터나 제어 장치가 응답하지 않거나, 스캔에서 모든 장치에 물어보지 못함 |
| 4 | 차가 이 질문에 답하지 않음 |
| 5 | 연결이 끊겨 `log`가 끝났거나, 보고서를 쓸 수 없음 |

## 앱의 옵션

앱에도 옵션이 있습니다. `caruspex --help`로 목록을 볼 수 있습니다.

| 옵션 | 하는 일 |
|---|---|
| `--demo` | 데모 차량에 연결 |
| `--port <port\|auto>`, `--tcp <host:port>`, `--bluetooth <address\|auto>`, `--enet <address\|auto>`, `--can <spec>` | 시작할 때 연결 |
| `--replay <file.jsonl>` | 기록 재생 |
| `--report <file>` | 연결한 뒤 보고서를 쓰고 종료 |
| `--page <name>` | 지정한 페이지 열기, 예: `faults` 또는 `live` |
| `--mode <beginner\|pro>`, `--language <code>`, `--theme <dark\|light>` | 이번 실행에만 적용 |
| `--shot <file.png>`, `--size <WxH>` | 창의 스크린샷을 저장하고 종료 |
