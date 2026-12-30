# SLCAN (Lawicel)

SLCAN は、CAN アダプターとシリアルポートでやり取りする、シンプルなテキストプロトコルです。slcan ファームウェアの CANable、USBtin、Lawicel CANUSB、多くの自作デバイスが使っています。Windows、Linux、macOS で使えます。

## 接続

1. CAN アダプターをパソコンにつなぎ、ケーブルで OBD コネクターにもつなぎます。CAN high は 6 番ピン、CAN low は 14 番ピン、グラウンドは 4 番と 5 番ピンです。
2. **接続** ページで **CAN インターフェース**を選びます。SLCAN アダプターはポートの自動検索で見つかり、一覧に表示されます。
3. ビットレート (CAN 上の OBD なら 500 kbit/s) を選んで、接続します。アダプターは最初は受信だけを行い、バス上の通信から分かったビットレートを使います。

## できること

ほかの CAN インターフェースと同じく、OBD、UDS によるすべてのコントロールユニット、コントロールユニットの並列検索、VW TP 2.0、ブロードキャスト値の受信が使えます。SLCAN では CAN FD は使えません。

## ヒント

- candleLight ファームウェアの CANable にはシリアルポートがありません。Windows と macOS では一覧に独自の名前で表示され、ドライバーは要りません。Linux では [SocketCAN](socketcan.md) インターフェースとして表示されます。
- GVRET のボード (Macchina M2 と A0、ESP32RET) も USB で同じように使えます。Wi-Fi では **Wi-Fi 経由の CAN インターフェース** を選びます。スマートフォンでも使えます。
- candleLight と GVRET は、これまで模擬デバイスでしか試しておらず、実機では試していません。
- OBD コネクターにつなぐとき、アダプター側の終端抵抗は不要です。車の側に付いています。

## コマンドライン

```
caruspex_cli read --can slcan:COM5@500000
caruspex_cli read --can slcan:/dev/ttyACM0@500000
caruspex_cli read --can gsusb:@500000
caruspex_cli read --can net:192.168.4.1:23@500000
```
