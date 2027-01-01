<!-- en: b0cf326a -->
# 업데이트와 다운로드 검증

## 앱 안의 업데이트

Caruspex는 업데이트를 확인해도 되는지 **한 번** 묻습니다. "예"라고 답한 뒤에만, 시작할 때와 실행 중 여섯 시간마다 GitHub에 최신 버전을 묻습니다. 이때 사용자나 차에 관한 정보는 보내지 않습니다. [설정](Settings.md#window-and-language)에서 언제든 바꿀 수 있습니다.

새 버전이 있으면 제목 표시줄의 버튼에 불이 들어올 뿐, 작업을 방해하지 않습니다.

| 패키지 | 업데이트 방법 |
|---|---|
| Windows, AppImage, macOS | 앱에서 클릭 한 번, 또는 켜 두면 자동으로 |
| .deb | 새 버전이 있으면 앱이 알려 주고 릴리스 페이지를 엽니다 |
| Android | 새 버전이 있으면 앱이 알려 주고 브라우저가 APK를 다운로드합니다. 파일을 열어 설치하세요 |
| iPhone 테스트 버전 | 앱이 알려 주고 TestFlight를 엽니다 |

업데이트는 서명이 **앱에 내장된 두 공개 키** 중 하나와 맞을 때만 설치됩니다. 하나는 릴리스 키이고, 다른 하나는 첫 번째 키를 잃어버릴 때를 대비해 오프라인에 보관하는 예비 키입니다. 직접 빌드한 사본은 업데이트를 확인하지 않습니다.

수정은 최신 릴리스에만 제공됩니다. 이전 버전용 수정은 따로 나오지 않습니다.

## 다운로드를 직접 확인하기

모든 릴리스에는 패키지와 함께 다음 파일이 있습니다.

| 파일 | 설명 |
|---|---|
| `SHA256SUMS` | 모든 파일의 체크섬 |
| `Caruspex-<version>-provenance.sigstore.json` | 파일이 어떻게 빌드되었는지 GitHub가 서명한 기록. APK에는 이름에 `-provenance-android`가 붙은 별도 파일이 있습니다 |
| `Caruspex-<version>-sbom-<platform>.cdx.json` | 소프트웨어 구성 요소 명세서(SBOM). 모든 라이브러리와 그 버전 |
| `*.sig` | 업데이트 기능이 확인하는 서명 |

### 체크섬

Linux에서는 파일들을 한 폴더에 두고 실행하세요.

```bash
sha256sum --ignore-missing -c SHA256SUMS
```

Windows와 macOS에서는 결과를 `SHA256SUMS`의 해당 줄과 비교하세요.

```powershell
Get-FileHash Caruspex-<version>-windows-x64-setup.exe
```

```bash
shasum -a 256 Caruspex-<version>-macos.dmg
```

### 파일이 빌드된 곳

[GitHub CLI](https://cli.github.com/)로 파일이 이 저장소의 릴리스 워크플로에서 빌드되었는지 확인할 수 있습니다.

```bash
gh attestation verify Caruspex-<version>-windows-x64-setup.exe --repo SenseiIssei/Caruspex
```

### Android 인증서

앱의 모든 버전은 같은 키로 서명됩니다. `apksigner verify --print-certs <file>.apk`를 실행하면 인증서의 SHA-256이 다음과 같이 나와야 합니다.

```
f7774789aeefa7ee8c827cbb050f4111583653a527d667c339ed7f4df0579570
```

`minisign`으로 업데이트 서명을 확인하는 방법과 오프라인에서 검증하는 방법은 [SECURITY.md](../../SECURITY.md#checking-a-download)에 있습니다.
