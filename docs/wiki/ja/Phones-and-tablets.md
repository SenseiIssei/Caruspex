<!-- en: bf9a6848 -->
# スマートフォンとタブレット

スマートフォン版はパソコン版と同じプログラムで、小さな画面向けのレイアウトになっています。Android 版は、これまでに数台の実車を Bluetooth で読み取りました。[テスト済みの車](Tested-cars.md)を参照してください。iPhone 版が接続した実車は、Bluetooth LE での **1 台** だけです。どんな報告でも助かります。

## Android

64 ビット ARM 端末の Android 8 以降が必要です。[インストール](Installation.md#android)の説明どおりにインストールしてください。

| 使える | 使えない |
|---|---|
| Wi-Fi、クラシック Bluetooth、Bluetooth LE | USB 端子の CAN インターフェース |
| OTG ケーブル経由の USB アダプター (FTDI、CH340、CP210x、PL2303) | LAN ケーブル (ENET、DoIP) |
| OTG アダプター経由の KKL ケーブル、読み取りのみ (0.36 の新機能、実車では未確認) | BMW 用の K+DCAN ケーブル |
| Wi-Fi 内蔵の CAN インターフェース (SLCAN、GVRET) と ENET アダプター | バックグラウンドでの測定 (例外が 2 つあります。下を参照) |
| デモカーと記録 | |

- **権限**: Android 12 以降は *付近のデバイス* へのアクセスを求めます。これがないと Bluetooth アダプターに接続できません。拒否した場合は、Android のアプリ設定で許可してください。
- **位置情報**: Android 11 までは、アプリに位置情報の利用が許可され、位置情報がオンのときだけ、新しい Bluetooth デバイスが表示されます。Caruspex が現在地を読み取ることはありません。ペアリング済みのアダプターは、位置情報なしで使えます。
- **Wi-Fi アダプター** はインターネットにつながっていません。Android が接続を維持するか尋ねたら、「はい」を選んでください。
- **バックグラウンド**: 開始した[トリップコンピューター](Live-values.md#more-measuring-pages)と[キャリブレーション](Garage-and-backup.md#calibration)は、別のアプリに切り替えたり画面を消したりしても続きます。動作中は、音の鳴らない通知が表示されます。ほかのページはすべて止まります。この機能は、設定の **バックグラウンドで動作を続ける** でオフにできます。
- **ファイル**: 記録とログはアプリ専用のドキュメントフォルダーにあります。レポートは HTML ページです。
- **アップデート**: 新しいバージョンがあるとアプリが知らせ、ブラウザーが APK をダウンロードします。開くとインストールできます。

Wi-Fi 経由の CAN インターフェースと ENET は、Android でも iPhone でも、今のところ模擬デバイスでしか試していません。

## iPhone と iPad

アプリは [TestFlight](https://testflight.apple.com/join/R3R5avF2) でテスト中で、**まだ App Store にはありません**。

| 使える | 使えない |
|---|---|
| Bluetooth LE アダプター。Vgate iCar Pro BLE、LE 対応の vLinker、OBDLink CX、Veepeak BLE、Kingbolen Ediag Elite (実車で確認済み) など | クラシック Bluetooth。PIN を使う安いアダプター、**OBDLink LX** |
| Wi-Fi アダプター | USB、KKL、LAN ケーブル、有線の CAN インターフェース |
| Wi-Fi 内蔵の CAN インターフェース (SLCAN、GVRET) と ENET アダプター | |
| デモカーと記録 | |
| OBDLink MX+ (下を参照) | |

- iOS は **Bluetooth** と **ローカルネットワーク** の許可を一度ずつ求めます。どちらが必要かはアダプターによって違います。
- **Wi-Fi 経由の ENET**: 車のアドレスを入力してください。iPhone では、アプリがネットワーク内で車のアドレスを探すことは認められていません。
- iOS の設定でアダプターをペアリングしないでください。Bluetooth LE アダプターはアプリの中で検索します。OBDLink CX と [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) は、接続時にペアリングを求めます。
- 例外は **OBDLink MX+** です。先に iPhone の設定の Bluetooth でペアリングしてから、Caruspex で検索してください。TestFlight 版で使えます。iPhone で Ford F-150 を読み取れたという報告があります。フォークや自分でビルドした版では使えません。その場合は、自分で OBDLink に許可を求める必要があります。
- ファイルは「ファイル」アプリの「この iPhone 内」、「Caruspex」にあります。

## テストに協力する

[Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) と [iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes) には、5 分でできるテストシートがあります。
