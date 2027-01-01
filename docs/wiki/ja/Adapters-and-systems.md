<!-- en: 9e3b9051 -->
# アダプターと対応システム

## どこで何が使えるか

| アダプター | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| USB 接続の ELM327 または OBDLink | 可 | 可 | 可 | OTG ケーブルで可 | 不可 |
| Bluetooth LE | 可 | 可 | 可 | 可 | 可 |
| クラシック Bluetooth | 可 | 可 | macOS にシリアルポートが現れる場合のみ | 可 | 不可 |
| Wi-Fi | 可 | 可 | 可 | 可 | 可 |
| KKL ケーブル (K-line) | 可 | 可 | 可 | 読み取りのみ、OTG ケーブル使用 | 不可 |
| K+DCAN ケーブル (K-line) | 可 | 可 | 可 | 不可 | 不可 |
| ENET ケーブル (BMW、Mini)、DoIP | 可 | 可 | 可 | 不可 | 不可 |
| Wi-Fi 内蔵の ENET アダプター | 可 | 可 | 可 | 可 | 可 |
| USB 経由の SLCAN と GVRET | 可 | 可 | 可 | 不可 | 不可 |
| Wi-Fi 経由の SLCAN と GVRET | 可 | 可 | 可 | 可 | 可 |
| candleLight アダプター (CANable、CANtact) | 可、ドライバー不要 | SocketCAN として | 可、ドライバー不要 | 不可 | 不可 |
| SocketCAN | 不可 | 可 | 不可 | 不可 | 不可 |
| J2534 PassThru | 可 | 不可 | 不可 | 不可 | 不可 |
| OpenDIAG アダプター (USB または Bluetooth LE) | 可 | 可 | 可 | 可、OTG ケーブル使用 | Bluetooth LE のみ |
| PEAK PCAN、Kvaser (メーカーのドライバー使用) | 可 | SocketCAN として | 不可 | 不可 | 不可 |

「可」は Caruspex が対応していることを意味します。実車で実際に試した内容は[テスト済みの車](Tested-cars.md)にあります。

## それぞれにできること

| アダプター | エンジン (OBD-II) | すべてのコントロールユニット | 古い VW グループ車 | 速度 |
|---|---|---|---|---|
| ELM327 | 可 | 2008 年ごろ以降の多くの車 | 不可 | ふつう |
| OBDLink (STN チップ) | 可 | 可。一部は Ford と GM のボディ系ネットワークにも対応 | 不可 | 速い |
| KKL ケーブル | 不可 | 1990 年ごろから 2004 年の VW グループ | 可 | 遅い (車と同じ) |
| ENET、DoIP | 可 | 可 | 不可 | とても速い |
| CAN インターフェース | 可 | 可。VW TP 2.0 も | J2534 経由のみ | とても速い |

## 種類ごとの準備

ウェブサイトには種類ごとに 1 ページずつあり、ドライバー、コツ、よくある問題をまとめています。

- [USB の ELM327](https://senseiissei.github.io/Caruspex/en/elm327-usb.html)、[Bluetooth 版](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html)、[Wi-Fi 版](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink と STN チップ](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [KKL ケーブル](https://senseiissei.github.io/Caruspex/en/kkl.html)、[K+DCAN ケーブル](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html)、[DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html)、[SLCAN、GVRET、candleLight](https://senseiissei.github.io/Caruspex/en/slcan.html)、[SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html)、[PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html)、[Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## CAN アダプターは、まず受信だけ

SLCAN、GVRET、candleLight のアダプターは、最初は受信だけを行います。Caruspex はバス上の通信からビットレートを判別し、それが分かるまで何も送信しません。トラックでも同じです。

- バスに何も流れていない場合、自動検索は何も送らず、そのことを知らせます。そのあと **500 kbit/s で接続** ボタンを押すと、ほとんどすべての車が使うビットレートで車に問い合わせます。
- J2534、PCAN、Kvaser、SocketCAN では、Caruspex はこの判別を行えません。選んだビットレートでそのまま接続します。

## WiCAN と WiCAN PRO

Wi-Fi では、WiCAN PRO は買ったままの状態で使えます。そのネットワークに接続し、Caruspex のアドレスはそのままにしてください。WiCAN では、本体の設定でプロトコルを `elm327` にする必要があります。

Bluetooth LE は、どちらも新品の状態ではオフになっています。使うには、もう少し手順が必要です。

1. アダプターの設定で Bluetooth をオンにします。WiCAN PRO では、自分で決めた 6 桁のパスキーが必要です。
2. WiCAN PRO では、そこで OBD チップと Bluetooth の間の接続も追加します。
3. 接続するときに、端末で 6 桁の数字の入力を求められます。入力しないとアダプターは応答しません。WiCAN PRO が新しい端末を受け付けるのは、Bluetooth をオンにするかボタンを押してから 5 分間だけです。

iPhone とパソコンでは、Caruspex はこの数字の入力を最大 30 秒待ちます。手順は[メーカーの説明書](https://docs.meatpi.com/)に基づいています。私自身は、実物の WiCAN では試していません。

## 分かっている制限

- **iPhone の OBDLink MX+**: TestFlight 版だけで使えます。実物ではまだ試していません。[スマートフォンとタブレット](Phones-and-tablets.md#iphone-and-ipad)を参照してください。
- **iPhone の OBDLink LX**: 使えません。クラシック Bluetooth を使いますが、Apple はこれを認定アダプターにしか開放していません。
- **K+DCAN**: K-line モードのみで、D-CAN は非対応です。
- **CAN FD**: SocketCAN、J2534、candleLight 経由のみです。
- **candleLight、GVRET、Wi-Fi 経由の ENET**: 模擬デバイスでしか試しておらず、実物では試していません。
- **Android スマートフォンでの KKL ケーブル**: スマートフォンでも車でもまだ試していないため、読み取りのみです。
- **J2534**: 模擬のドライバーでテストしましたが、実機ではまだです。
- **OBDLink**: 1 台がアダプターテストに合格しました。複数の値をまとめて要求する機能と追加のネットワークは、実車ではまだ確認していません。
- **複数のプログラムの同時使用**: アダプターが対応できるのは 1 つだけです。ほかの診断プログラムやスマートフォンアプリは閉じてください。
