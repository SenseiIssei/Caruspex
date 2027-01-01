<!-- en: bbd42c89 -->
# データとジェネレーター

Caruspex の知識はテキストファイルに入っています。Python スクリプトがそれを Rust の表に変換し、プログラムに組み込みます。**`generated` フォルダー内のファイルは決して編集しないでください**。元のデータを直して、ジェネレーターを実行します。CI が両者を比較します。

| データ | 元 | ジェネレーター |
|---|---|---|
| 故障コード、原因、確認項目 | `tools/dtc/` | `tools/gen_dtc.py` |
| 車両、コネクターの位置 | `data/vehicles/`, `data/obd_sockets.csv` | `tools/gen_vehicles.py` |
| コントロールユニットのアドレス | `data/ecus/` | `tools/gen_ecus.py` |
| メーカー固有値のパック | `data/pids/` | `tools/gen_pids.py` |
| OBDb と opendbc の値 | `data/obdb/`, `data/opendbc/` | `tools/gen_obdb.py`, `tools/gen_opendbc.py` |
| エンジンコード | `data/engines/` | `tools/gen_engines.py` |
| VIN のメーカーコード | `data/wmi/` | `tools/gen_wmi.py` |
| 寸法 | `data/dimensions_manual.csv`, `data/wikidata/`, `data/rdw/` | `tools/gen_dimensions.py` |
| 車の中国語名、日本語名、韓国語名 | `data/names/` | `tools/gen_names.py` |
| 3D 表示用のボディ形状 | `data/shapes/` | `tools/gen_shapes.py` |
| リコール | 各当局 | `tools/gen_recalls.py` |
| テスト済みの車 | `data/tested.json` | `tools/readme_languages.py` |

各ファイルの列は、ジェネレーターの冒頭で説明しています。

## データのルール

- **すべての行に情報源が必要** です。情報源は、パブリックドメイン、CC0、CC BY、CC BY-SA、または寛容型 (permissive) のライセンスで、自由に使えるものに限ります。
- メーカーのソフトウェア、有料データベース、有料規格、フォーラム、流出文書、GPL プロジェクトからは何も取りません。
- 使うのは事実だけで、言い回しは写しません。文章は Caruspex 独自のものです。
- CC BY-SA のデータは、ライセンスとともに専用フォルダーに置きます。
- 間違った計算式なら、ないほうがましです。情報源が不確かな値は入れません。

調べたすべての情報源 (使えなかったものを含む) は [docs/code-sources.md](../code-sources.md) にあります。

## ネットワーク

ジェネレーターはオフラインで動きます。`--fetch` を付けたものだけが、情報源から `.cache` フォルダーにダウンロードします。月に 1 度、ワークフローが情報源の更新を確認して issue を作成します。
