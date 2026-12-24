<!-- en: c79a2a32 -->
# 이 위키 편집하기

이 위키는 저장소의 [docs/wiki](../wiki) 폴더에서 만들어져요. **웹 화면에서 직접 편집하지 마세요**: 다음 업데이트 때 덮어써져요. 대신 pull request를 열거나, 무엇이 틀렸는지 [저에게 알려 주세요](Reporting-a-problem.md).

## 페이지 쓰는 법

- 파일 이름이 제목이에요: `Health-check.md`는 "Health check"가 돼요. 첫 줄에 제목으로 한 번 더 써요.
- 링크는 상대 경로예요: 페이지는 `Glossary.md#adapters`, 문서는 `../ARCHITECTURE.md`, 그림은 `../screenshot-live.png`.
- 다른 곳에 있는 숫자는 직접 입력하지 않아요. 이중 중괄호 자리표시자가 원본에서 가져와요. [tools/wiki.py](../../tools/wiki.py)의 `FACTS`를 참고하세요.
- 모든 페이지는 `_Sidebar.md`에 올라 있어요.
- 공개된 버전을, 사실인 것만 설명하고, 테스트하지 않은 것은 밝혀요.

## 다른 언어

언어마다 같은 파일 이름을 가진 폴더가 있어요. 예: `docs/wiki/de/Health-check.md`. 각 페이지는 제목이 같은 순서로 있고, 링크는 앵커까지 영어 페이지와 똑같아요. 첫 줄에는 번역한 영어 페이지의 지문이 담겨요.

```bash
python tools/wiki.py --stamp de/Health-check.md
```

나중에 영어 페이지가 바뀌면, 누군가 번역을 갱신할 때까지 번역 페이지 위에 안내가 붙어요.

## 검사하기

```bash
python tools/wiki.py --check
python tools/wiki.py --out target/wiki
```

첫 번째 명령은 죽은 링크, 빠진 페이지, 잘못된 이름을 찾아요. 두 번째는 확인용으로 완성된 페이지를 써요. 병합 후에는 [wiki.yml](../../.github/workflows/wiki.yml) 워크플로가 페이지를 이곳으로 복사해요.
