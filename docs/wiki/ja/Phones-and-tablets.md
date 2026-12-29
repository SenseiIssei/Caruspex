<!-- en: caf98ef4 -->
# スマートフォンとタブレット

スマートフォン版はコンピューター版と同じプログラムで、小さな画面向けのレイアウトになっています。Android 版は Bluetooth で数台の実車を読み取っています。[テスト済みの車](Tested-cars.md)を参照してください。iPhone 版がこれまでに接続したのは、Bluetooth LE での**実車1台**だけです。そのため、どんな報告も役に立ちます。

## Android

64 ビット ARM 端末の Android 7 以降が必要です。[インストール](Installation.md#android)の説明どおりにインストールしてください。

| 使える | 使えない |
|---|---|
| Wi-Fi、クラシック Bluetooth、Bluetooth LE | USB 端子の CAN インターフェース |
| OTG ケーブル経由の USB アダプター (FTDI、CH340、CP210x、PL2303) | LAN ケーブル (ENET、DoIP) |
| OTG アダプター経由の KKL ケーブル、読み取りのみ（0.36 の新機能、実車では未確認） | BMW 用の K+DCAN ケーブル |
| 自前の Wi-Fi を持つ CAN インターフェース (SLCAN, GVRET) と ENET アダプター | バックグラウンドでの測定。ただし例外が2つあります (下記参照) |
| デモカーと記録 | |

- **権限**：Android 12 以降は *付近のデバイス* へのアクセスを求めます。これがないと Bluetooth アダプターに接続できません。拒否した場合は、Android のアプリ設定で許可してください。
- **位置情報**：Android 11 までは、アプリに位置情報の利用が許可され、位置情報がオンのときだけ、新しい Bluetooth デバイスが表示されます。Caruspex はあなたの居場所を読み取りません。ペアリング済みのアダプターは、これなしで使えます。
- **Wi-Fi アダプター** にはインターネットがありません。Android が接続を維持するか尋ねたら、「はい」を選んでください。
- **バックグラウンドでは**：開始した[トリップコンピューター](Live-values.md#more-measuring-pages)と[キャリブレーション](Garage-and-backup.md#calibration)は、別のアプリに切り替えたり画面を消したりしても続きます。無音の通知でそれがわかります。ほかのページはすべて止まります。設定の「**バックグラウンドで動作を続ける**」でこれをオフにできます。
- **ファイル**：記録とログはアプリ専用のドキュメントフォルダーにあります。レポートは HTML ページです。
- **アップデート**：新しいバージョンがあるとアプリが知らせ、リリースページを開きます。

Wi-Fi 経由の CAN インターフェースと ENET は、Android でも iPhone でも、今のところ模擬デバイスでしか試していません。

## iPhone と iPad

アプリは [TestFlight](https://testflight.apple.com/join/R3R5avF2) でテスト中で、**まだ App Store にはありません**。

| 使える | 使えない |
|---|---|
| Bluetooth LE アダプター (例：Vgate iCar Pro BLE、LE 対応の vLinker、OBDLink CX、Veepeak BLE、Kingbolen Ediag Elite (これは車で確認済み)) | クラシック Bluetooth：PIN を使う安い差し込み型、**OBDLink LX** |
| Wi-Fi アダプター | USB、KKL、LAN ケーブル、有線の CAN インターフェース |
| 自前の Wi-Fi を持つ CAN インターフェース (SLCAN, GVRET) と ENET アダプター | |
| デモカーと記録 | |
| OBDLink MX+（実物では未確認、下を参照） | |

- iOS は **Bluetooth** と **ローカルネットワーク** の許可を一度ずつ求めます。アダプターによって、どちらも必要です。
- **Wi-Fi 経由の ENET**：車のアドレスを入力してください。iPhone では、アプリがネットワーク内で車を探すことは許されていません。
- iOS の設定でアダプターをペアリングしないでください。Bluetooth LE アダプターはアプリの中で見つけます。OBDLink CX と [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) は、接続時にペアリングを求めます。
- 例外は **OBDLink MX+** です。先に iPhone の設定の Bluetooth でペアリングしてから、Caruspex で検索してください。TestFlight 版で使えますが、実物の MX+ ではまだ誰も試していません。フォークや自分でビルドした版では使えません。使うには自分で OBDLink に問い合わせる必要があります。
- ファイルは「ファイル」アプリの「このiPhone内」、「Caruspex」にあります。

## テストに協力する

[Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) と [iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes) には、5 分でできるテストシートがあります。
