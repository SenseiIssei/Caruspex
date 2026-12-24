<!-- en: 0dab13ce -->
# スマートフォンとタブレット

スマートフォン版はコンピューター版と同じプログラムで、小さな画面向けのレイアウトになっています。**Android 版も iPhone 版も、実車と実際のアダプターではまだ確認されていません**。そのため、どんな報告も役に立ちます。

## Android

64 ビット ARM 端末の Android 7 以降が必要です。[インストール](Installation.md#android)の説明どおりにインストールしてください。

| 使える | 使えない |
|---|---|
| Wi-Fi、クラシック Bluetooth、Bluetooth LE | KKL ケーブルと CAN インターフェース |
| OTG ケーブル経由の USB アダプター (FTDI、CH340、CP210x、PL2303) | LAN ケーブル (ENET、DoIP) |
| デモカーと記録 | バックグラウンドでの測定 |

- **権限**：Android 12 以降は *付近のデバイス* へのアクセスを求めます。これがないと Bluetooth アダプターに接続できません。拒否した場合は、Android のアプリ設定で許可してください。
- **位置情報**：Android 11 までは、アプリに位置情報の利用が許可され、位置情報がオンのときだけ、新しい Bluetooth デバイスが表示されます。Caruspex はあなたの居場所を読み取りません。ペアリング済みのアダプターは、これなしで使えます。
- **Wi-Fi アダプター** にはインターネットがありません。Android が接続を維持するか尋ねたら、「はい」を選んでください。
- **ファイル**：記録とログはアプリ専用のドキュメントフォルダーにあります。レポートは HTML ページです。
- **アップデート**：新しいバージョンがあるとアプリが知らせ、リリースページを開きます。

## iPhone と iPad

アプリは TestFlight でテスト中で、**まだ App Store にはありません**。

| 使える | 使えない |
|---|---|
| Bluetooth LE アダプター (例：Vgate iCar Pro BLE、LE 対応の vLinker、OBDLink CX、Veepeak BLE) | クラシック Bluetooth：PIN を使う安い差し込み型、**OBDLink MX+ と LX** |
| Wi-Fi アダプター | USB、KKL、LAN ケーブル、CAN インターフェース |
| デモカーと記録 | |

- iOS は **Bluetooth** と **ローカルネットワーク** の許可を一度ずつ求めます。アダプターによって、どちらも必要です。
- iOS の設定でアダプターをペアリングしないでください。Bluetooth LE アダプターはアプリの中で見つけます。ペアリングを求めるのは OBDLink CX だけです。
- ファイルは「ファイル」アプリの「このiPhone内」、「Caruspex」にあります。

## テストに協力する

[Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) と [iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes) には、5 分でできるテストシートがあります。
