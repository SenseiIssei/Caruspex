# 설치

모든 릴리스는 [GitHub의 릴리스 페이지](https://github.com/SenseiIssei/Caruspex/releases/latest)에 있어요. 패키지에 아직 서명이 없어서 Windows와 macOS가 처음 실행하기 전에 한 번 확인을 요청해요.

## Windows 10과 11

| 파일 | 설명 |
|---|---|
| `Caruspex-<version>-windows-x64-setup.exe` | 설치 프로그램. 관리자 권한이 필요 없고, 명령줄 도구 `caruspex_cli`를 검색 경로에 넣을 수 있으며, WebView2 런타임은 없을 때만 설치해요. |
| `Caruspex-<version>-windows-x64.zip` | 포터블 버전: 압축을 풀고 `caruspex.exe`를 실행해요. |

처음 실행할 때 Windows SmartScreen이 알 수 없는 앱이라고 할 수 있어요: "추가 정보"를 누른 다음 "실행"을 누르세요.

USB 어댑터에는 USB 칩용 드라이버가 필요해요. Windows 10과 11은 보통 알아서 찾아요. 찾지 못하면 [USB로 연결하는 ELM327](elm327-usb.md)을 참고하세요.

## macOS 13 이상 (Apple Silicon)

`Caruspex-<version>-macos.dmg`를 내려받아 열고, Caruspex를 응용 프로그램으로 끌어다 놓으세요. 앱이 아직 공증을 받지 않아 macOS가 첫 실행을 거부합니다. 그러면 시스템 설정의 개인정보 보호 및 보안을 열고 아래쪽에서 "그래도 열기"를 누르세요. 한 번만 하면 됩니다.

## Linux (x86_64)

| 파일 | 설명 |
|---|---|
| `Caruspex-<version>-linux-x86_64.AppImage` | 거의 모든 배포판에서 실행돼요: `chmod +x`로 실행 가능하게 만든 뒤 실행하세요. 스스로 업데이트도 해요. |
| `Caruspex-<version>-linux-amd64.deb` | Debian과 Ubuntu용: `sudo apt install ./Caruspex-<version>-linux-amd64.deb` |

`sudo` 없이 시리얼 어댑터를 쓰려면 한 번만 자신을 `dialout` 그룹에 추가한 다음, 로그아웃했다가 다시 로그인하세요:

```
sudo usermod -aG dialout $USER
```

## Android 7 이상

`Caruspex-<version>-android-arm64.apk`: 64비트 ARM 프로세서를 쓰는 휴대폰과 태블릿용이며, 거의 모든 기기가 해당합니다. 파일을 열고 브라우저가 알 수 없는 앱을 설치하도록 한 번 허용하세요. Play 스토어에서 받은 앱이 아니어서 Android가 묻습니다.

## iPhone 및 iPad

iPhone 앱은 TestFlight로 시험 중이며 아직 App Store에는 없습니다.

## 명령줄 도구만 쓰기

스크립트와 서버용으로 화면이 없는 `caruspex_cli`가 Windows, Linux, macOS용으로 있어요. `caruspex_cli help`로 명령 목록을 볼 수 있어요.

`caruspex_cli report`는 앱 없이 진단 보고서를 PDF 파일로 저장해요. 다른 명령이 아는 모든 연결 방식을 쓸 수 있어요(`--demo`, `--port`, `--tcp`, `--enet`, `--can`, `--replay`).

```
caruspex_cli report --demo report.pdf
caruspex_cli report --port COM5 --lang de report.pdf
```

보고서는 독일어, 영어, 스페인어, 프랑스어, 포르투갈어, 이탈리아어, 네덜란드어, 인도네시아어로 만들 수 있어요(`--lang`). 한국어를 포함한 다른 언어에서는 영어로 나와요. 모든 PDF 뷰어에 내장된 글꼴에 그 글자가 없기 때문이에요.

`caruspex_cli log`는 실시간 값을 CSV로 기록해요. 1초에 한 줄씩, 또는 `--every`로 정한 간격으로 써요. 각 줄은 바로 저장되므로 Ctrl+C로 멈춰도 잃는 것이 없어요. 파일 이름이 없으면 다른 프로그램이 쓸 수 있게 표준 출력으로 내보내요:

```
caruspex_cli log --port COM5 drive.csv
caruspex_cli log --demo --pids 0C,0D,05 --every 500 --seconds 60
```

## 업데이트

설치할 때마다 Caruspex는 한 번 업데이트를 확인해도 되는지 묻고, "예"라고 답한 뒤에야 GitHub에 새 버전이 있는지 물어요. 그 외에는 아무것도 하지 않아요. 새 버전은 서명이 앱에 내장된 두 키 중 하나와 일치할 때만 설치돼요. 확인과 자동 설치는 설정에서 언제든 바꿀 수 있어요.

## 패키지 관리자

Homebrew, Flathub, Snap용 패키지를 준비하고 있어요. 공개되기 전까지는 위의 파일로 Caruspex를 설치하세요.
