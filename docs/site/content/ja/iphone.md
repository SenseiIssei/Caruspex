# iPhone と iPad の Caruspex

アプリは無料で、Apple の TestFlight でテスト中です。App Store にはまだありません。

[TestFlight で参加する](https://testflight.apple.com/join/R3R5avF2)

## 入手方法

1. Apple の無料アプリ [TestFlight](https://apps.apple.com/app/testflight/id899247664) をインストールします。Caruspex には iOS 15 以降が必要です。
2. 同じ端末で[招待リンク](https://testflight.apple.com/join/R3R5avF2)を開き、そこから Caruspex をインストールします。
3. Caruspex を起動します。内蔵のデモカーはアダプターなしで使えます。

新しいバージョンは TestFlight で届きます。各テスト版は 90 日間使えます。

## 使えるアダプター

| 使える | 使えない |
|---|---|
| Bluetooth LE (Vgate iCar Pro BLE、OBDLink CX、Veepeak BLE など) | クラシック Bluetooth (PIN を使う安いアダプター、OBDLink LX) |
| Wi-Fi アダプター | USB、KKL、ネットワークの各ケーブル |
| OBDLink MX+ (下を参照) | |

iOS は Bluetooth とローカルネットワークの許可をそれぞれ一度ずつ尋ねます。アダプターに応じて、どちらか一方が必要です。

iOS の設定でアダプターをペアリングしないでください。Caruspex が自動で見つけます。ペアリングを求めるのは OBDLink CX と WiCAN だけです。

例外は **OBDLink MX+** です。先に iPhone の設定の Bluetooth でペアリングしてから、Caruspex で検索してください。TestFlight 版で使えます。iPhone で Ford F-150 を読み取れたという報告があります。フォークや自分でビルドした版では使えません。その場合は、自分で OBDLink に許可を求める必要があります。

iPhone 版がこれまでに接続できた実車は 1 台で、Bluetooth LE を使いました。[テストレポート](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml)は、うまくいかなかった場合も含めて、みんなの役に立ちます。
