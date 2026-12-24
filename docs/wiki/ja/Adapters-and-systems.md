<!-- en: 46830762 -->
# アダプターと対応システム

## どこで何が使えるか

| アダプター | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| USB 接続の ELM327 または OBDLink | 可 | 可 | 可 | OTG ケーブルで可 | 不可 |
| Bluetooth LE | 可 | 可 | 可 | 可 | 可 |
| クラシック Bluetooth | 可 | 可 | macOS がシリアルポートを出す場合のみ | 可 | 不可 |
| Wi-Fi | 可 | 可 | 可 | 可 | 可 |
| KKL と K+DCAN ケーブル (K-line) | 可 | 可 | 可 | 不可 | 不可 |
| ENET ケーブル (BMW、Mini)、DoIP | 可 | 可 | 可 | 不可 | 不可 |
| SLCAN スティック | 可 | 可 | 可 | 不可 | 不可 |
| SocketCAN | 不可 | 可 | 不可 | 不可 | 不可 |
| J2534 PassThru | 可 | 不可 | 不可 | 不可 | 不可 |
| PEAK PCAN、Kvaser（メーカーのドライバー使用） | 可 | SocketCAN として | 不可 | 不可 | 不可 |

「可」は Caruspex が対応していることを意味します。実車で実際に試した内容は[テスト済みの車](Tested-cars.md)にあります。

## それぞれにできること

| アダプター | エンジン (OBD-II) | すべてのコントロールユニット | 古い VW グループ車 | 速度 |
|---|---|---|---|---|
| ELM327 | 可 | 2008 年ごろ以降の多くの車 | 不可 | ふつう |
| OBDLink (STN チップ) | 可 | 可。一部は Ford と GM のボディネットワークにも届く | 不可 | 良い |
| KKL ケーブル | 不可 | 1990 年ごろから 2004 年の VW グループ | 可 | 遅い（車と同じ） |
| ENET、DoIP | 可 | 可 | 不可 | とても良い |
| CAN インターフェース | 可 | 可。VW TP 2.0 も | J2534 経由のみ | とても良い |

## 種類ごとの準備

ウェブサイトには種類ごとに 1 ページずつあり、ドライバー、コツ、よくある問題をまとめています。

- [USB の ELM327](https://senseiissei.github.io/Caruspex/en/elm327-usb.html)、[Bluetooth 版](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html)、[Wi-Fi 版](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink と STN チップ](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [KKL ケーブル](https://senseiissei.github.io/Caruspex/en/kkl.html)、[K+DCAN ケーブル](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html)、[DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html)、[SLCAN](https://senseiissei.github.io/Caruspex/en/slcan.html)、[SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html)、[PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html)、[Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## 分かっている制限

- **iPhone の OBDLink MX+ と LX**：使えません。クラシック Bluetooth を使いますが、Apple はこれを認定メーカーにしか開放していません。
- **K+DCAN**：K-line モードのみで、D-CAN は非対応です。
- **CAN FD**：SocketCAN と J2534 経由のみです。
- **J2534**：シミュレーションしたドライバーでテストしたもので、実機ではまだです。
- **OBDLink**：1 台がアダプターテストに合格しました。まとめての要求と追加ネットワークは、実車ではまだ確認していません。
- **複数のプログラムの同時使用**：アダプターが対応できるのは 1 つだけです。ほかの診断プログラムやスマートフォンアプリは閉じてください。
