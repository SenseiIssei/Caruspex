<!-- en: dc3e4280 -->
# データとアダプターの追加

よくある変更の手順を短くまとめています。詳しい説明は [CONTRIBUTING.md](../../CONTRIBUTING.md#common-changes-step-by-step) にあります。コードが書けなくても、情報源を添えた[報告](Reporting-a-problem.md)だけで助かります。

## 車両

1. `data/vehicles/` の該当ファイルに、モデル世代ごとに 1 行を追加し、最後の列に情報源を書きます。新しいブランドは先に `brands.csv` に入れます。
2. コネクターの正確な位置を知っていれば、`data/obd_sockets.csv` に追加します。
3. ジェネレーターとテストを実行します。

```bash
python tools/gen_vehicles.py
python tools/gen_shapes.py
python app/scripts/extract-catalog.py
cargo test -p caruspex-vehicles
```

## 故障コード

1. 汎用コードは `tools/dtc/generic.py` と `extended.csv`、メーカーコードは `brand_codes.csv` と `brands.py` にあります。
2. 情報源を明記します。独立した情報源が 2 つあれば *confirmed*、そうでなければ *single* となり、アプリはその旨を表示します。
3. `python tools/gen_dtc.py` を実行します。新しい文章にはすべての言語が必要です。[翻訳](Translations.md)を参照してください。

## コントロールユニット

`data/ecus/` のブランドのファイルに、アドレス、ドイツ語と英語の名称、情報源を 1 行追加します。`python tools/gen_ecus.py` を実行します。そのユニットに問い合わせると車の警報が鳴ることがある場合は、`alarm` 列に印を付けます。

## メーカー固有値

`data/pids/` に置く CSV で、Torque アプリの形式に列をいくつか追加したものです。すべての値に情報源を書きます。`python tools/gen_pids.py` を実行してから、記録を使ってパックを試します。

```bash
cargo run -p caruspex-cli -- custom --replay session.jsonl --pack <id>
```

`data/obdb/` と `data/opendbc/` の値は別のプロジェクトのものです。そちらで修正してください。

## アダプター

1. ELM327 への新しい接続方法は `caruspex-link` で `Transport` を実装します。K-line ケーブルは `ByteStream` を実装します。ネットワークや CAN のインターフェースは `caruspex-net` に入れ、最終的に ELM327 と同じように応答する形にします。
2. 機器の動作をまねた模擬デバイスを使ってテストします。
3. ワーカーのジョブ、コマンド、接続ページの選択肢を追加します。
4. ウェブサイトとこの wiki に説明を書き、テストレポートのフォームに追加します。

## テスト済みの車

`data/tested.json` に、公開された報告の番号つきで項目を追加します。そのあと `python tools/readme_languages.py` を実行します。
