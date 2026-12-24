<!-- en: 939c7ee0 -->
# 업데이트와 다운로드 검증

## 앱 안의 업데이트

Caruspex는 업데이트를 확인해도 되는지 **한 번** 물어봐요. "예"라고 한 뒤에만 시작할 때와 실행 중 여섯 시간마다 GitHub에 최신 버전을 물어요. 나나 차에 관한 정보는 함께 보내지 않아요. [설정](Settings.md#window-and-language)에서 언제든 마음을 바꿀 수 있어요.

새 버전이 있으면 제목 표시줄의 버튼에 불이 들어올 뿐, 작업을 방해하지 않아요.

| 패키지 | 업데이트 방법 |
|---|---|
| Windows, AppImage, macOS | 앱에서 클릭 한 번, 또는 켜 두면 자동으로 |
| .deb, Android | 앱이 새 버전이 있다고 알려 주고 릴리스 페이지를 열어요 |
| iPhone 테스트 버전 | Apple의 TestFlight를 통해 |

업데이트는 서명이 **앱에 내장된 두 공개 키** 중 하나와 맞을 때만 설치돼요: 릴리스 키, 또는 첫 번째를 잃어버릴 때를 대비해 오프라인에 보관하는 예비 키예요. 직접 빌드한 사본은 업데이트를 확인하지 않아요.

최신 릴리스만 수정이 반영돼요. 이전 버전용 별도 수정은 없어요.

## 직접 다운로드 확인하기

모든 릴리스에는 패키지 옆에 다음 파일이 함께 있어요.

| 파일 | 설명 |
|---|---|
| `SHA256SUMS` | 모든 파일의 체크섬 |
| `Caruspex-<version>-provenance.sigstore.json` | 파일이 어떻게 빌드됐는지 GitHub가 서명한 기록. APK는 `-provenance-android`가 붙은 별도 파일이 있어요 |
| `Caruspex-<version>-sbom-<platform>.cdx.json` | 소프트웨어 구성 요소 명세서: 모든 라이브러리와 버전 |
| `*.sig` | 업데이트 기능이 확인하는 서명 |

### 체크섬

Linux에서는 파일들을 한 폴더에 두고 실행해요.

```bash
sha256sum --ignore-missing -c SHA256SUMS
```

Windows와 macOS에서는 결과를 `SHA256SUMS`의 해당 줄과 비교해요.

```powershell
Get-FileHash Caruspex-<version>-windows-x64-setup.exe
```

```bash
shasum -a 256 Caruspex-<version>-macos.dmg
```

### 파일이 어디서 빌드됐는지

[GitHub CLI](https://cli.github.com/)로 파일이 이 저장소의 릴리스 워크플로에서 빌드됐는지 확인할 수 있어요.

```bash
gh attestation verify Caruspex-<version>-windows-x64-setup.exe --repo SenseiIssei/Caruspex
```

### Android 인증서

앱의 모든 버전은 같은 키로 서명돼요. `apksigner verify --print-certs <file>.apk`의 결과에 인증서의 SHA-256이 다음과 같이 나와야 해요.

```
f7774789aeefa7ee8c827cbb050f4111583653a527d667c339ed7f4df0579570
```

`minisign`으로 업데이트 서명을 확인하는 방법과 오프라인 검증 방법은 [SECURITY.md](../../SECURITY.md#checking-a-download)에 있어요.
