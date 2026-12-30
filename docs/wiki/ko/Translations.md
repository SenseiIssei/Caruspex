<!-- en: 86041b7b -->
# 번역

Caruspex는 아랍어, 히브리어, 중국어, 체코어, 네덜란드어, 영어, 프랑스어, 독일어, 힌디어, 인도네시아어, 이탈리아어, 일본어, 한국어, 폴란드어, 포르투갈어, 러시아어, 스페인어, 튀르키예어, 우크라이나어의 19개 언어를 지원합니다. 어색한 문구가 있으면 알려 주세요. 개발자가 아니어도 됩니다.

## 문구 고치기

1. `translations/<code>/`에서 문구를 찾으세요. 같은 id의 영어 원문은 `translations/source/`에 있습니다.
2. 화면의 최신 문구는 `app/src/i18n/new-texts/`에 있으며, 한 문구의 모든 언어가 함께 들어 있습니다.
3. id는 그대로 두고 문구만 바꾼 뒤 pull request를 여세요. 또는 이전 문구와 더 나은 문구를 적어 [이슈를 여세요](Reporting-a-problem.md).

## 규칙

- `%1`, `%n` 같은 자리표시자, 줄 바꿈, 고장 코드, 그리고 OBD, ELM327, UDS 같은 이름은 그대로 두세요.
- 여러분 나라의 정비사가 쓰는 말을 쉽고 친근하게 쓰세요.
- 긴 대시는 쓰지 마세요. 쉼표, 쌍점, 일반 붙임표를 쓰세요.

전체 안내는 [TRANSLATING.md](../../translations/TRANSLATING.md)에 있습니다.

## 개발자용

독일어와 영어는 Rust 코드에 `l("German", "English")`처럼 직접 씁니다. 영어 문구가 키이므로, 영어를 바꾸면 해당 번역이 없어집니다.

```bash
python tools/i18n_rust.py              # 빠진 문구 확인
python tools/i18n_rust.py --strict     # 빠진 언어가 있으면 실패
```

## 웹사이트와 위키

웹사이트는 `docs/site/content/<code>/`에, 이 위키는 `docs/wiki/<code>/`에 있습니다. [이 위키 편집하기](Editing-this-wiki.md)를 참고하세요. 새 언어를 추가하려면 여러 곳을 고쳐야 하니 먼저 이슈를 열어 주세요.
