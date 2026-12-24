<!-- en: 7be16d1a -->
# 릴리스 절차

릴리스는 관리자인 저만 해요. 이 페이지는 패키지가 어디서 오는지 알 수 있도록 그 방법을 보여 줘요.

1. `bash tools/release.sh <version>`이 브랜치를 준비해요: 버전, 독일어와 영어 변경 목록, 모든 검사, 패키지, 간단한 동작 테스트, 새 스크린샷. 아무것도 공개하지 않아요.
2. 그 브랜치는 다른 것과 똑같이 pull request가 돼요.
3. 병합한 뒤 제가 `v<version>` 태그를 올려요. 태그만이 릴리스를 시작해요.
4. CI가 Windows, Linux, macOS에서 패키지를 빌드하고, 각각 설치해서 실행해 봐요.
5. 릴리스 작업은 의존성 감사와 새니타이저를 기다려요. 버전을 확인하고, 업데이트 패키지에 서명하고, 체크섬, 빌드 출처 증명, 구성 요소 명세서와 함께 모두 공개해요.
6. Android 앱은 별도 작업에서 서명해요. iPhone 앱은 TestFlight로 가요.

pull request와 포크는 서명 키를 절대 볼 수 없어요.

## 사용자에게 좋은 점

- 업데이트 기능은 앱에 내장된 두 키 중 하나로 서명된 패키지만 받아들여요.
- 누구나 파일을 확인할 수 있어요. [업데이트와 다운로드 검증](Updates-and-verifying-downloads.md)을 참고하세요.

모든 버전의 변경 목록은 [changelog](../../changelog)에, 점검 목록은 [docs/cra/release-checklist.md](../cra/release-checklist.md)에 있어요.
