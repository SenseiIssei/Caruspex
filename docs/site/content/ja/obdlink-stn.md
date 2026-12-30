# OBDLink と STN チップ

OBDLink のアダプター (SX、EX、MX+、CX、LX) は、OBD Solutions 製の STN チップを使っています。ELM327 の機能をすべて備え、さらに多くのことができます。Caruspex はこれを自動で見分けて、追加の機能を使います。

## Caruspex が使う機能

- **まとめて要求**: Caruspex は一度に 6 個ではなく最大 24 個のライブデータを要求します。Bluetooth では、これで値をひととおり取得する速さがほぼ 2 倍になります。
- **受信**: ブロードキャスト値 (たとえば Tesla のもの) は STN 独自のコマンドで記録します。このコマンドは、決まった数のメッセージを受け取ると自動で止まります。
- **Ford MS-CAN と GM Single-Wire-CAN**: Ford と GM のボディ系コントロールユニットは、普通の診断用 CAN にはつながっていません。追加のトランシーバーを持つアダプターなら、**すべてのコントロールユニット** ページに「Ford: MS-CAN 上のボディユニット」または「GM: Single-Wire-CAN 上のボディユニット」が表示されます。

| チップ | アダプター | MS-CAN | SW-CAN |
|---|---|---|---|
| STN2230 から STN2232 | OBDLink EX | 対応 | 非対応 |
| STN1150 から 1152、1170、2120、2255、2256 | OBDLink MX+ など | 対応 | 対応 |
| その他 | OBDLink SX、LX、CX | 非対応 | 非対応 |

## 接続

OBDLink のアダプターは、ほかの ELM327 と同じようにつなぎます。EX と SX は USB、MX+、LX、CX は Bluetooth で接続します。手順は [USB 接続の ELM327](elm327-usb.md) と [Bluetooth 接続の ELM327](elm327-bluetooth.md) にあります。

## テスト済み

STN2232 チップの OBDLink がアダプターのテストに合格し、チップ、ファームウェア、コマンドが正しく認識されました。まだ車では使っていないため、まとめて要求、MS-CAN、SW-CAN は実際の車では未確認です。
