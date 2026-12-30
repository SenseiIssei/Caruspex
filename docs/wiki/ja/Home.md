<!-- en: b14d2a6e -->
# Caruspex

**Caruspex は、車に記録されている内容を読み取り、分かりやすい言葉で説明します。** 自動車、バイク、トラック向けの無料の診断プログラムです。診断コネクターにアダプターを差して接続すると、故障とその意味、どれくらい急ぐのか、次に何をすればいいのかが分かります。Windows、Linux、macOS、Android で動き、19 言語に対応し、アカウントも広告もインターネットもなしで使えます。iPhone 版はテスト中です。

この wiki はバージョン **{{version}}** について説明しています。

<img src="../screenshot-overview.png" alt="デモカーを接続した Caruspex のスタートページ" width="800">

## こんな方に

- 整備工場に行く前に、警告灯の意味を知りたい **車のオーナー**。
- 消去されたばかりの故障メモリーに何が隠れているかを確かめたい、**中古車を買う方**。
- ライブデータやすべてのコントロールユニット、古いフォルクスワーゲングループ車の測定ブロックが必要な **DIY 整備好きの方**。
- Rust で書かれたオープンな診断コア、コマンドラインツール、自由に使える車のデータを探している **開発者**。

## どこから始めるか

| やりたいこと | ページ |
|---|---|
| インストールする | [インストール](Installation.md) |
| どのアダプターを買うか知る | [アダプターの選び方](Choosing-an-adapter.md) |
| 初めて自分の車につなぐ | [初めての接続](First-connection.md) |
| 車なしで試してみる | [デモカー](Demo-car.md) |
| 故障コードを理解する | [故障と対処](Faults-and-what-to-do.md) |
| 自分の車が対応しているか調べる | [車両と対応範囲](Vehicles-and-coverage.md) |
| うまくつながらない | [トラブルシューティング](Troubleshooting.md) |
| スクリプトで使う | [コマンドライン](Command-line.md) |
| ビルドする、手を加える | [ビルドとテスト](Building-and-testing.md) |

## この wiki のすべてのページ

{{map}}

## まず読んでください

- **実車で試されたのは、まだほんの数台です。** Caruspex の大部分は、模擬のコントロールユニットでテストしています。実際に試した結果は[テスト済みの車](Tested-cars.md)にありのまま載せています。あなたの車での報告はとても助かります。
- **Caruspex は主に読み取りを行います。** 車に対して何を変更できるのか、何を決してしないのかは[安全と限界](Safety-and-limits.md)に書いてあります。
- **運転中は絶対に操作しないでください。** 車を停めた状態で準備してください。

## その他の場所

- [最新版をダウンロード](https://github.com/SenseiIssei/Caruspex/releases/latest)
- [ドキュメントのウェブサイト](https://senseiissei.github.io/Caruspex/en/index.html) (18 言語)
- [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html): インストール不要の Chrome と Edge 向けの試作版
- [故障コードのデータベース](https://senseiissei.github.io/Caruspex/en/dtc/index.html): 汎用コードを 1 つずつページにまとめています
- 質問は[ディスカッションで質問](https://github.com/SenseiIssei/Caruspex/discussions/new?category=questions-and-help)するか、[dev@senseiissei.dev](mailto:dev@senseiissei.dev) へメールしてください
