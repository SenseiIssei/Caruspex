<!-- en: c79a2a32 -->
# この wiki の編集

この wiki は、リポジトリの [docs/wiki](../wiki) フォルダーから作られています。**ウェブ画面で編集しないでください**。次の更新で上書きされます。代わりに pull request を作成するか、何が間違っているかを[教えてください](Reporting-a-problem.md)。

## ページの書き方

- ファイル名がタイトルです。`Health-check.md` は "Health check" になります。1 行目は同じ見出しを繰り返します。
- リンクは相対パスです。ページは `Glossary.md#adapters`、文書は `../ARCHITECTURE.md`、画像は `../screenshot-live.png` です。
- 別の場所にある数値は手入力しません。二重波かっこのプレースホルダーが元から取得します。[tools/wiki.py](../../tools/wiki.py) の `FACTS` を参照してください。
- すべてのページは `_Sidebar.md` に載せます。
- 公開されたバージョンについて、事実だけを書き、何をテストしていないかも書きます。

## ほかの言語

各言語は、同じファイル名を持つフォルダーです。例：`docs/wiki/de/Health-check.md`。ページは同じ順序で同じ見出しを持ち、リンクはアンカーを含めて英語ページと完全に同じです。1 行目には、翻訳元の英語ページの指紋が入ります。

```bash
python tools/wiki.py --stamp de/Health-check.md
```

あとで英語ページが変わると、誰かが更新するまで、翻訳の先頭に注記が付きます。

## 確認

```bash
python tools/wiki.py --check
python tools/wiki.py --out target/wiki
```

1 つ目は、切れたリンク、欠けたページ、誤った名前を見つけます。2 つ目は、確認用に完成ページを書き出します。マージ後、ワークフロー [wiki.yml](../../.github/workflows/wiki.yml) がここへコピーします。
