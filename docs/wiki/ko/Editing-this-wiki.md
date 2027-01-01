<!-- en: c79a2a32 -->
# 이 위키 편집하기

이 위키는 저장소의 [docs/wiki](../wiki) 폴더에서 만들어집니다. **웹 화면에서 직접 편집하지 마세요.** 다음 업데이트 때 덮어써집니다. 대신 pull request를 열거나, 무엇이 틀렸는지 [저에게 알려 주세요](Reporting-a-problem.md).

## 페이지 쓰는 법

- 파일 이름이 제목입니다. `Health-check.md`는 "Health check"가 됩니다. 첫 줄에 같은 제목을 한 번 더 씁니다.
- 링크는 상대 경로로 씁니다. 페이지는 `Glossary.md#adapters`, 문서는 `../ARCHITECTURE.md`, 그림은 `../screenshot-live.png`처럼 씁니다.
- 다른 곳에 있는 숫자는 직접 입력하지 않습니다. 이중 중괄호로 묶은 자리표시자가 원본에서 가져옵니다. [tools/wiki.py](../../tools/wiki.py)의 `FACTS`를 참고하세요.
- 모든 페이지는 `_Sidebar.md`에 있어야 합니다.
- 공개된 버전을 기준으로 사실인 것만 쓰고, 테스트하지 않은 것은 밝힙니다.

## 다른 언어

언어마다 같은 파일 이름을 쓰는 폴더가 있습니다. 예: `docs/wiki/de/Health-check.md`. 각 페이지의 제목은 영어 페이지와 순서가 같고, 링크는 앵커까지 영어 페이지와 똑같이 둡니다. 첫 줄에는 번역한 영어 페이지의 지문이 들어갑니다.

```bash
python tools/wiki.py --stamp de/Health-check.md
```

나중에 영어 페이지가 바뀌면, 누군가 번역을 갱신할 때까지 번역 페이지 위에 안내가 표시됩니다.

## 검사하기

```bash
python tools/wiki.py --check
python tools/wiki.py --out target/wiki
```

첫 번째 명령은 깨진 링크, 빠진 페이지, 잘못된 이름을 찾습니다. 두 번째 명령은 미리 볼 수 있도록 완성된 페이지를 씁니다. 병합 후에는 [wiki.yml](../../.github/workflows/wiki.yml) 워크플로가 페이지를 이곳으로 복사합니다.
