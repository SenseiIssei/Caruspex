<!-- en: c79a2a32 -->
# この wiki の編集

この wiki は、リポジトリの [docs/wiki](../wiki) フォルダーから作られています。**ウェブの画面では編集しないでください**。次の更新で上書きされます。代わりに pull request を作成するか、何が間違っているかを[教えてください](Reporting-a-problem.md)。

## ページの書き方

- ファイル名がタイトルです。`Health-check.md` は「Health check」になります。1 行目には、同じタイトルを見出しとして書きます。
- リンクは相対パスです。ページは `Glossary.md#adapters`、文書は `../ARCHITECTURE.md`、画像は `../screenshot-live.png` です。
- 別の場所にある数値は手入力しません。二重の波かっこで囲んだプレースホルダーが、元の場所から値を取り込みます。[tools/wiki.py](../../tools/wiki.py) の `FACTS` を参照してください。
- すべてのページは `_Sidebar.md` に載せます。
- 公開済みのバージョンについて、事実だけを書きます。テストしていないことは、その旨を書きます。

## ほかの言語

言語ごとにフォルダーがあり、ファイル名は `docs/wiki/de/Health-check.md` のように英語と同じです。見出しの内容と順序は英語ページに合わせ、リンクはアンカーも含めて英語ページのままにします。1 行目には、翻訳元の英語ページのフィンガープリントが入ります。

```bash
python tools/wiki.py --stamp de/Health-check.md
```

あとで英語ページが変わると、誰かが更新するまで、翻訳の先頭に注記が付きます。

## 確認

```bash
python tools/wiki.py --check
python tools/wiki.py --out target/wiki
```

1 つ目のコマンドは、リンク切れ、足りないページ、間違った名前を見つけます。2 つ目は、確認用に完成したページを書き出します。マージ後、ワークフロー [wiki.yml](../../.github/workflows/wiki.yml) がここへコピーします。
