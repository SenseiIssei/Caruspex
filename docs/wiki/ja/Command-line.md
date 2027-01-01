<!-- en: cfdd6d38 -->
# コマンドライン

`caruspex_cli` を使うと、アプリの機能をウィンドウなしで使えます。スクリプトやサーバー、ターミナルを好む方に向いています。Windows インストーラーに同梱され、Windows、Linux、macOS 向けの単体アーカイブもあります。

## 最初の例

```bash
# 車なしで
caruspex_cli read --demo

# ポートを探して、故障とレディネスを読む
caruspex_cli ports
caruspex_cli read --port COM5

# Wi-Fi アダプターと、LAN ケーブルの BMW
caruspex_cli read --tcp 192.168.0.10
caruspex_cli ecus --enet auto

# ドイツ語の PDF レポート
caruspex_cli report --port COM5 --lang de report.pdf
```

ポート名は Linux では `/dev/ttyUSB0`、macOS では `/dev/cu.usbserial-...` です。

## ほかの例

```bash
# ライブデータを CSV に: エンジン回転数、車速、冷却水温を 1 秒に 2 回、1 分間
caruspex_cli log --port COM5 --pids 0C,0D,05 --every 500 --seconds 60 drive.csv

# ほかのプログラム向け
caruspex_cli read --port COM5 --json

# KKL ケーブルを車なしでテストし、古いフォルクスワーゲンをスキャン
caruspex_cli kklcheck --port COM3
caruspex_cli kkl --port COM3
caruspex_cli kkl --port COM3 --address 01 --groups 1,2,3

# あるモデルのメーカー固有値
caruspex_cli custom --pack "obdb:toyota prius 2018"

# セッションを記録して、あとで再生
caruspex_cli read --port COM5 --record session.jsonl
caruspex_cli read --replay session.jsonl

# 記録をデモ用の車にする
caruspex_cli pack-from-recording session.jsonl -o mycar.json
caruspex_cli read --demo-pack mycar.json

# 問題報告、またはそれを含む issue の本文
caruspex_cli read-report issue.txt
caruspex_cli read-report issue.txt -o case.jsonl

# トラック
caruspex_cli j1939 --port COM5
```

## すべてのコマンドとオプション

これは `caruspex_cli help` の出力です。

```text
{{cli-usage}}
```

## 知っておくこと

- `clear` と `j1939 --clear` は、`y` と答えた場合だけ故障メモリーを消去します。スクリプトでは `--yes` でこの確認を省けます。先に[消去で何が起こるか](Faults-and-what-to-do.md#clearing-faults)を読んでください。ほかのコマンドは読み取りだけです。`mcp` では、消去は事前に許可しておく必要があります。
- `caruspex_cli mcp` は [AI プログラム](AI-programs.md)向けです。ターミナルで実行しても、待機するだけです。
- `status` と `misfires` が読み取れなかった場合、`ecus --json` はそれらに `null` と理由を返します。
- `-v` は VIN、シリアル番号、アドレスを隠すので、出力された行はそのまま投稿できます。`--include-vin` を付けるとすべて表示します。
- `log` は既存のファイルを上書きしません。
- `--json` や CSV を標準出力に出す場合、`-v` の行はエラー出力に流れます。
- `--did` には `--ids` が、`--groups` には `--address` が必要です。

## 終了コード

| コード | 意味 |
|---|---|
| 0 | すべて成功 |
| 1 | コマンドかオプションが誤っている、または `log` のファイルがすでにある |
| 2 | ポートまたは接続を開けなかった |
| 3 | アダプターまたはコントロールユニットが応答しないか、スキャンで問い合わせできなかったユニットがある |
| 4 | 車がこの問い合わせに答えなかった |
| 5 | 接続が切れて `log` が終了した、またはレポートを書けなかった |

## アプリのオプション

アプリ本体にもオプションがあります。`caruspex --help` で一覧が出ます。

| オプション | 動作 |
|---|---|
| `--demo` | デモカーに接続 |
| `--port <port\|auto>`, `--tcp <host:port>`, `--bluetooth <address\|auto>`, `--enet <address\|auto>`, `--can <spec>` | 起動時に接続 |
| `--replay <file.jsonl>` | 記録を再生 |
| `--report <file>` | 接続後にレポートを書いて終了 |
| `--page <name>` | このページを開く (例: `faults` や `live`) |
| `--mode <beginner\|pro>`, `--language <code>`, `--theme <dark\|light>` | 今回の起動だけ有効 |
| `--shot <file.png>`, `--size <WxH>` | ウィンドウの画像を保存して終了 |
