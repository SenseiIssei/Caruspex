<!-- en: 93ca5945 -->
# 설치

모든 버전은 [릴리스 페이지](https://github.com/SenseiIssei/Caruspex/releases/latest)에 있습니다. 아래 링크로는 항상 최신 버전을 받습니다. Caruspex는 꼭 이곳에서만 받으세요. 다른 곳의 사본은 변조되었을 수 있습니다.

| 시스템 | 파일 | 참고 |
|---|---|---|
| Windows 10과 11 | [설치 프로그램](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) | 관리자 권한 불필요 |
| macOS 13 이상, Apple Silicon | [디스크 이미지](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) | Intel 버전 없음 |
| Linux x86_64 | [AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) | 거의 모든 배포판에서 실행 |
| Debian, Ubuntu | [.deb 패키지](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) | |
| Android 7 이상 | [APK](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) | 64비트 ARM, 거의 모든 휴대폰 |
| iPhone, iPad | [TestFlight](https://testflight.apple.com/join/R3R5avF2) | TestFlight로 테스트 중, App Store에는 없음 |

Windows와 macOS 패키지는 **유료 인증서로 서명되어 있지 않으므로** 처음 실행하기 전에 시스템이 한 번 확인을 요청합니다. 파일이 진짜인지 확인하는 방법은 [업데이트와 다운로드 검증](Updates-and-verifying-downloads.md)에 있습니다.

모든 패키지는 GitHub에서 제공되는데, 중국 본토에서는 GitHub에 접속되지 않을 때가 있습니다. 다운로드가 중간에 끊기면 나중에 또는 다른 네트워크에서 다시 시도하세요. 다른 곳에는 공식 사본이 없습니다. 다른 사람에게서 파일을 받았다면 열기 전에 먼저 검증하세요.

## Windows

1. 설치 프로그램을 실행하세요. 명령줄 도구 `caruspex_cli`를 검색 경로에 추가할 수도 있으며, Microsoft의 WebView2 런타임은 없을 때만 설치합니다.
2. SmartScreen이 알 수 없는 앱이라고 하면 **추가 정보**를 누른 뒤 **실행**을 누르세요.

릴리스 페이지에는 설치 없이 쓰는 zip 파일도 있습니다. 압축을 풀고 `caruspex.exe`를 실행하세요.

USB 어댑터에는 안에 든 칩의 드라이버가 필요합니다. 보통은 Windows가 알아서 찾습니다. COM 포트가 나타나지 않으면 [문제 해결](Troubleshooting.md#no-port-appears)을 참고하세요.

## macOS

1. 디스크 이미지를 열고 Caruspex를 **응용 프로그램**으로 끌어다 놓으세요.
2. 첫 실행은 거부됩니다. **시스템 설정**, **개인정보 보호 및 보안**을 열고 아래쪽의 **그래도 열기**를 클릭하세요. 한 번만 하면 됩니다.

## Linux

AppImage에 실행 권한을 주면 바로 실행되고, 이후에는 스스로 업데이트합니다.

```bash
chmod +x Caruspex-linux-x86_64.AppImage
./Caruspex-linux-x86_64.AppImage
```

.deb 패키지는 `apt`로 설치합니다.

```bash
sudo apt install ./Caruspex-linux-amd64.deb
```

시리얼 어댑터는 `dialout` 그룹에 속합니다. 사용자를 이 그룹에 한 번 추가한 뒤 로그아웃했다가 다시 로그인하세요.

```bash
sudo usermod -aG dialout $USER
```

## Android

APK를 열고, 브라우저가 알 수 없는 앱을 설치할 수 있도록 한 번 허용하세요. Play 스토어에서 받은 앱이 아니기 때문에 Android가 묻는 것입니다. 휴대폰에서 되는 것과 안 되는 것은 [휴대폰과 태블릿](Phones-and-tablets.md)에 있습니다.

## iPhone과 iPad

앱은 이미 있으며 Apple의 [TestFlight](https://testflight.apple.com/join/R3R5avF2)로 테스트 중입니다. **아직 App Store에는 없습니다.** 무엇이 되고 안 되는지는 [휴대폰과 태블릿](Phones-and-tablets.md#iphone-and-ipad)에 있습니다.

## 명령줄 도구만

`caruspex_cli`는 Windows 설치 프로그램에 들어 있고, 릴리스 페이지에 Windows, Linux, macOS용 별도 압축 파일로도 있습니다. [명령줄](Command-line.md)을 참고하세요.

## Caruspex 제거하기

1. 데이터도 없애고 싶다면 먼저 [설정](Settings.md)에서 **모든 데이터 삭제**를 누르세요.
2. Windows에서는 **설정**, **앱**에서 제거하세요. macOS에서는 Caruspex를 **응용 프로그램**에서 끌어내세요. Linux에서는 AppImage를 삭제하거나 `sudo apt remove caruspex`를 실행하세요. 휴대폰에서는 앱을 삭제하면 데이터도 함께 삭제됩니다.

직접 저장한 보고서와 기록은 저장한 곳에 그대로 남습니다.

## 실행 중에 쓰는 자원

대기 상태에서 모든 프로세스를 합쳐 메모리를 약 220에서 330 MB 쓰며, 대부분은 화면을 그리는 시스템 웹 뷰가 차지합니다. 프로그램 자체는 10 MB가 안 되고, 프로세서는 거의 쓰지 않습니다. 측정 방법은 [docs/performance.md](../performance.md)에 있습니다.
