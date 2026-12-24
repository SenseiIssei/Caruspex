<!-- en: 4451f4e6 -->
# 설치

모든 버전은 [릴리스 페이지](https://github.com/SenseiIssei/Caruspex/releases/latest)에 있어요. 아래 링크는 항상 최신 버전을 받아요. Caruspex는 꼭 거기서만 받으세요: 다른 곳의 사본은 변조됐을 수 있어요.

| 시스템 | 파일 | 참고 |
|---|---|---|
| Windows 10과 11 | [설치 프로그램](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) | 관리자 권한 불필요 |
| macOS 13 이상, Apple Silicon | [디스크 이미지](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) | Intel 버전 없음 |
| Linux x86_64 | [AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) | 거의 모든 배포판에서 실행 |
| Debian, Ubuntu | [.deb 패키지](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) | |
| Android 7 이상 | [APK](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) | 64비트 ARM, 거의 모든 휴대폰 |
| iPhone, iPad | 아직 없음 | TestFlight로 테스트 중, App Store에는 없음 |

Windows와 macOS 패키지는 **유료 인증서로 서명되어 있지 않아서**, 처음 실행하기 전에 시스템이 한 번 물어봐요. 파일이 진짜인지 확인하는 방법은 [업데이트와 다운로드 검증](Updates-and-verifying-downloads.md)에 있어요.

## Windows

1. 설치 프로그램을 실행해요. 명령줄 도구 `caruspex_cli`를 검색 경로에 추가할 수도 있고, Microsoft의 WebView2 런타임은 없을 때만 설치해요.
2. SmartScreen이 알 수 없는 앱이라고 하면 **추가 정보**를 누른 뒤 **실행**을 누르세요.

릴리스 페이지에는 휴대용 zip도 있어요: 압축을 풀고 `caruspex.exe`를 실행하세요.

USB 어댑터는 안에 든 칩의 드라이버가 필요해요. 보통 Windows가 알아서 찾아요. COM 포트가 나타나지 않으면 [문제 해결](Troubleshooting.md#no-port-appears)을 보세요.

## macOS

1. 디스크 이미지를 열고 Caruspex를 **응용 프로그램**으로 끌어 놓아요.
2. 첫 실행은 거부돼요. **시스템 설정**, **개인정보 보호 및 보안**을 열고 아래쪽의 **그래도 열기**를 클릭하세요. 한 번만 하면 돼요.

## Linux

AppImage는 실행 권한을 줘야 하고, 그러면 실행되며 이후에는 스스로 업데이트해요.

```bash
chmod +x Caruspex-linux-x86_64.AppImage
./Caruspex-linux-x86_64.AppImage
```

.deb 패키지는 `apt`로 설치해요.

```bash
sudo apt install ./Caruspex-linux-amd64.deb
```

시리얼 어댑터는 `dialout` 그룹 소속이에요. 한 번만 자신을 추가하고, 로그아웃했다가 다시 로그인하세요.

```bash
sudo usermod -aG dialout $USER
```

## Android

APK를 열고, 브라우저가 알 수 없는 앱을 설치할 수 있도록 한 번 허용하세요. Play 스토어에서 받은 앱이 아니라서 Android가 물어보는 거예요. 휴대폰에서 되는 것과 안 되는 것은 [휴대폰과 태블릿](Phones-and-tablets.md)에 있어요.

## iPhone과 iPad

앱은 있고 Apple의 TestFlight로 테스트 중이에요. **아직 App Store에는 없어서** 공개 다운로드는 없어요. 무엇이 되고 안 될지는 [휴대폰과 태블릿](Phones-and-tablets.md#iphone-and-ipad)에 있어요.

## 명령줄 도구만

`caruspex_cli`는 Windows 설치 프로그램에 들어 있고, 릴리스 페이지에 Windows, Linux, macOS용 별도 압축 파일로도 있어요. [명령줄](Command-line.md)을 참고하세요.

## Caruspex 제거하기

1. 데이터도 없애고 싶다면 먼저 [설정](Settings.md)에서 **모든 데이터 삭제**를 누르세요.
2. Windows: **설정**, **앱**. macOS: Caruspex를 **응용 프로그램**에서 끌어내세요. Linux: AppImage를 삭제하거나 `sudo apt remove caruspex`를 실행하세요. 휴대폰: 앱을 삭제하면 데이터도 함께 삭제돼요.

직접 저장한 보고서와 기록은 저장한 곳에 그대로 남아요.

## 실행 중에 필요한 자원

대기 상태에서 모든 프로세스를 합치면 메모리를 약 220에서 330 MB 쓰는데, 대부분은 화면을 그리는 시스템 웹 뷰예요. 프로그램 자체는 10 MB가 안 되고, 프로세서는 거의 놀고 있어요. 측정 방법은 [docs/performance.md](../performance.md)에 있어요.
