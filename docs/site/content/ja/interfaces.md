# アダプターとインターフェース

Caruspex は、何がつながっているか、車がどのプロトコルを使うかを自動で見分けます。どんな方法で車につないでも、OBD-II、UDS によるすべてのコントロールユニット、ブロードキャスト値の受信、記録と再生という同じ機能が使えます。

| インターフェース | 例 | ページ |
|---|---|---|
| USB 接続の ELM327 | 安い ELM327 ケーブル、Vgate、Veepeak | [USB 接続の ELM327](elm327-usb.md) |
| Bluetooth 接続の ELM327 | クラシック Bluetooth と Bluetooth LE のアダプター、vLinker、Vgate iCar Pro | [Bluetooth 接続の ELM327](elm327-bluetooth.md) |
| Wi-Fi 接続の ELM327 | 独自の Wi-Fi を出すアダプター | [Wi-Fi 接続の ELM327](elm327-wifi.md) |
| STN チップ | OBDLink SX、EX、MX+、CX | [OBDLink と STN](obdlink-stn.md) |
| KKL ケーブル (VAG 409.1) | FTDI または CP2102 のケーブル | [KKL ケーブル](kkl.md) |
| K+DCAN ケーブル | スイッチ付きの BMW 用ケーブル | [K+DCAN ケーブル](kdcan.md) |
| ENET ケーブル | F シリーズ以降の BMW と Mini | [BMW ENET](enet.md) |
| SAE J2534 PassThru | Tactrix OpenPort 2.0、Mongoose、VCX Nano、Scanmatik | [J2534](j2534.md) |
| OpenDIAG アダプター | ESP32-S3 のオープンソース基板：USB と Bluetooth LE の ELM327、J2534 | [OpenDIAG](elm327-usb.md#opendiag) |
| SLCAN / Lawicel | CANable、USBtin、CANUSB | [SLCAN](slcan.md) |
| candleLight (Windows、macOS) | CANable、CANtact | [candleLight](slcan.md) |
| GVRET | Macchina M2、Macchina A0、ESP32RET | [GVRET](slcan.md) |
| SocketCAN (Linux) | PEAK、Kvaser、candleLight の CANable、Raspberry Pi の CAN HAT | [SocketCAN](socketcan.md) |
| PEAK PCAN (Windows) | PCAN-USB、PCAN-USB FD | [PCAN](pcan.md) |
| Kvaser (Windows) | Kvaser Leaf、U100 | [Kvaser](kvaser.md) |
| DoIP ケーブル | 2016 年ごろ以降の多くの車 | [DoIP](doip.md) |

## それぞれ何ができる？

普通の ELM327 で、エンジン、トランスミッション、そして 2008 年ごろ以降のほとんどの車では UDS によるほかのすべてのコントロールユニットまで読めます。ただし、1 バイトごとに確認応答を返す古い Volkswagen グループのプロトコル KWP1281 には対応できません。2004 年ごろより前の VW、Audi、Seat、Skoda には KKL ケーブルが必要です。

CAN インターフェース (J2534、SLCAN、SocketCAN、PCAN、Kvaser) は、CAN フレームをそのまま Caruspex に渡します。トランスポートプロトコルは Caruspex 自身が処理するので、コントロールユニットの高速な並列検索や、2004 年から 2012 年ごろの Volkswagen グループ車向けの VW TP 2.0 が使えます。

![アダプターのテスト](screenshot-adapter.png)

## 自分のアダプターは本物？

**アダプターのテスト**は、ELM327 の各バージョンのコマンドをアダプターに問い合わせ、応答時間を測り、そこから分かることをありのままに伝えます。安いアダプターの多くはバージョン 1.5 や 2.1 を名乗りますが、1.0 のコマンドにしか対応していません。Caruspex がアダプターに何かを書き込むことはありません。

{{tested}}
