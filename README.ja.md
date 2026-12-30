# Caruspex

<!-- languages -->
[English](README.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Türkçe](README.tr.md) · [العربية](README.ar.md) · [中文](README.zh.md) · **日本語** · [한국어](README.ko.md) · [हिन्दी](README.hi.md) · [Bahasa Indonesia](README.id.md)
<!-- /languages -->

[![Build](https://github.com/SenseiIssei/Caruspex/actions/workflows/build.yml/badge.svg)](https://github.com/SenseiIssei/Caruspex/actions/workflows/build.yml)
![Rust](https://img.shields.io/badge/Rust-2024-orange)
![Tauri 2](https://img.shields.io/badge/Tauri-2-24c8db)
![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux%20%7C%20macOS%20%7C%20Android-lightgrey)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)

Windows、Linux、macOS、Android で使えるオープンソースの車両診断ソフトです。Rust で書かれ、画面は Tauri 2 で作られています。
ケーブルかドングルが 1 つ、アプリも 1 つ。故障コードの読み取りと消去、センサーのライブデータの確認、
排出ガス検査の準備状況のチェックに加えて、K-Line ケーブル経由で VW/Audi のコントロールユニットとバイト単位で通信できます。

![ライブゲージ付きの概要](docs/screenshot-overview.png)

<!-- start -->
## 3 ステップで始める

**1. 診断ソケット用のアダプター**

| お使いの車 | 合うもの |
|---|---|
| ほぼすべての車：ガソリン車は 2001 年以降、ディーゼル車は 2004 年以降、米国では 1996 年以降 | USB、Bluetooth、Wi-Fi の [ELM327 アダプター](https://senseiissei.github.io/Caruspex/ja/elm327-bluetooth.html)、または [OBDLink](https://senseiissei.github.io/Caruspex/ja/obdlink-stn.html) |
| 1990 年頃から 2004 年頃の VW、Audi、Seat、Skoda | [KKL ケーブル](https://senseiissei.github.io/Caruspex/ja/kkl.html)（VAG 409.1）、できれば FTDI チップ搭載品：すべてのコントロールユニットに届きます |
| F シリーズ以降の BMW と Mini | ELM327 アダプター、または [ENET ケーブル](https://senseiissei.github.io/Caruspex/ja/enet.html) |

アダプターがまだない場合は、内蔵のデモカーですべてを試せます。その他のケーブルは[アダプターとインターフェース](https://senseiissei.github.io/Caruspex/ja/interfaces.html)にあります。

**2. ダウンロード、無料でアカウント不要**

[Windows](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) · [macOS (Apple Silicon)](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) · [Linux AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) · [Debian, Ubuntu](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) · [Android](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) · [iPhone, iPad (TestFlight)](https://testflight.apple.com/join/R3R5avF2) · [すべてのファイル](https://github.com/SenseiIssei/Caruspex/releases/latest)

パッケージにはまだ署名がないため、システムが一度だけ確認してきます。Windows："詳細情報"、次に"実行"。macOS：一度開こうとした後、システム設定、プライバシーとセキュリティ、"このまま開く"。Android：ファイルを開き、ブラウザーに不明なアプリのインストールを一度許可します。Play ストアのアプリではないため、Android が確認してきます。

**3. 差し込み、イグニッションをオン、"アダプターを探す"**

見つかったものが一覧に出て、クリックするだけで接続します。Caruspex は読み取るだけで、故障コードの消去や部品の作動は必ず確認してから行います。iPhone アプリは [TestFlight](https://testflight.apple.com/join/R3R5avF2) でテスト中で、App Store にはまだありません。実車で試したのはまだ数台だけなので、[テスト報告](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml)は皆の助けになります。
<!-- /start -->

<!-- docs -->
**ドキュメント：** [インストール、はじめに、各アダプターとインターフェース、プライバシー、よくある質問](https://senseiissei.github.io/Caruspex/ja/index.html)、18 言語すべてで。

**Wiki：** [アプリの全ページ、すべてのアダプター、コマンドライン、Caruspex の仕組み](https://github.com/SenseiIssei/Caruspex/wiki/Home-ja)。

**インストール不要：** [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html?lang=ja) は Chrome または Edge で故障コードを読み取り、消去します（試作版）。[故障コードデータベース](https://senseiissei.github.io/Caruspex/ja/dtc/index.html) は 3400 以上の汎用コードをそれぞれ専用のページで説明します。
<!-- /docs -->

<!-- contrib -->
**貢献：** コード、翻訳、テストレポートを歓迎します。[CONTRIBUTING.md](CONTRIBUTING.md)（英語）をご覧ください。質問、アイデア、ご自分の車での体験は [Discussions](https://github.com/SenseiIssei/Caruspex/discussions) へどうぞ。
<!-- /contrib -->

<!-- ask -->
**質問や問題がありますか？** [dev@senseiissei.dev](mailto:dev@senseiissei.dev) にメールを送るか、[GitHub](https://github.com/SenseiIssei/Caruspex/issues/new/choose) に書き込んでください。どちらでもかまいません。GitHub の内容は誰でも読めます。共有したくない場合は、車台番号やその他の個人情報を書かないでください。
<!-- /ask -->

名前は *haruspex* に由来します。内臓から前兆を読み取った古代ローマの占い師です。Caruspex は車の内臓を読みます。

アプリは 19 の言語に対応しています。画面も、すべての故障コードの文章も同じです。英語、ドイツ語、スペイン語、
フランス語、ポルトガル語、イタリア語、オランダ語、ポーランド語、チェコ語、ロシア語、ウクライナ語、トルコ語、アラビア語（右から左）、ヘブライ語、中国語、
日本語、韓国語、ヒンディー語、インドネシア語。システムの言語に合わせて表示され、設定で切り替えられます。
`--language fr` のように、起動のたびに指定することもできます。翻訳の作り方と確認の方法は
[translations/TRANSLATING.md](translations/TRANSLATING.md) にあります。

## 機能

### 車を知っている
- 接続すると、Caruspex は VIN を読み取り、どの車かを教えます。メーカー、モデル、世代、年式です。
- 583 ブランド、8,800 を超えるモデル世代のカタログで、1980 年から現在まで、すでに存在しないブランドも含みます。
- 世代ごとに、どの診断コネクターか、どこにあるか、どのプロトコルか、そして OBD-II、KKL ケーブル、メーカー専用ツールのどれで使えるかが分かります。
- 任意の VIN を確認する VIN チェッカー：メーカー、国、年式、チェックディジット、モデルコード。
- ガレージは VIN でどの車も見分け、点検の履歴とオドメーターの読み取り値を保存します。

![車両](docs/screenshot-vehicles.png)

### ワンボタンの状態チェック
- 故障メモリー、レディネスモニター、コンポーネントテストを読み取り、そのあと 30 秒間、混合気、温度、酸素センサー、充電電圧を監視します。
- 0 から 100 のスコアで、減点のひとつひとつを分かりやすい言葉で説明し、次の一手を示します。
- 排出ガス検査の準備はできていますか。どのモニターがまだ未完了か、完了させるにはどう走ればよいか。
- PDF の診断レポート。印刷用にも整備工場に渡す用にも使えます。

![状態チェック](docs/screenshot-health.png)

### 故障メモリー
- 記憶済み、保留中、永続のコード。コントロールユニットが複数ある場合は、各コードをどのユニットが報告したか（エンジン、ギアボックス）が表示されます。
- 約 9,400 の標準コード（P、C、B、U）に加えて、VAG、フォード、GM、トヨタ、ホンダ、日産、ヒュンダイ/起亜、スバルなどのメーカーコード。P1 コードは、検出したブランドでの意味で読まれます。
- コードごとの信号機と、誰もが最初に知りたい疑問：このまま走り続けられますか。
- よくある原因、自分で確認できること、おおよその費用の目安。
- 透視ビューの車が、該当する部品の位置を示します。
- 明確な警告つきの消去と、自動の再読み取り。CSV エクスポート。
- 修理のあとに、結局何が原因だったかをたずねます。答えは車ごとに残り、希望すれば共有できます。

![故障メモリー](docs/screenshot-faults.png)

### いま何をすればいい？
- Caruspex が見つけたものをすべて、3 つの段階に分けて見せる 1 ページです：すぐ停車、近いうちに整備工場へ、待てる。
- どの項目にも、理由を一言で説明する分かりやすい 1 文、おおよその費用の目安、整備工場で見せるメモ（コード、制御ユニット、場所、よくある原因）が付きます。
- OBD では、エンジン警告灯が点滅しているか、赤い警告灯が点いているかは分かりません。そこで 2 つのチェックボックスで尋ね、点滅していて失火もある場合は、その項目を「すぐ停車」に移します。

![いま何をすればいい](docs/screenshot-todo.png)

### 中古車をチェック
- 購入前の下見用：車の VIN が書類やカタログと合っているか、走行距離が制御ユニット間で一致しているか、直前に故障が消去されていないか（消去からの距離と時間）を調べます。
- レディネスモニター、保存された故障、ヘルスチェック、電気自動車ではバッテリーの状態。
- 信号機のような判定、販売店に聞くべき質問、購入時に使える PDF。

![中古車をチェック](docs/screenshot-used-car.png)

### 透視ビュー（3D）
- つないだ車を、回して見られるガラスのモデルで表示します：エンジンまたはモーター、変速機、燃料タンクまたは高電圧バッテリー、排気、ラジエーター、12 V バッテリー、OBD コネクター。検出した車のボディタイプと駆動方式に合わせて配置されます。
- スキャンで見つかった制御ユニットは、通常ある場所に置かれ、データライン（パワートレイン系とコンフォート系の CAN）でつながります。Caruspex が読み取っている間は、問い合わせ中のユニットに小さなパケットが流れます。
- 故障はその部位を光らせ、担当の制御ユニットを赤くします。ライブの値は該当する部品の上に表示され、「車をチェック」を押すとカメラが各結果へ移動します。レイヤーは 1 つずつ切り替えられます。
- ボディタイプと年代に応じた標準的な寸法で、その車種そのものの再現ではありません。メーカーの設計データや配線図は自由に入手できないためです。

![透視ビュー](docs/screenshot-xray.png)

![カタログの車とバイクの透視ビュー](docs/xray-cars.png)

### ライブデータ
- SAE J1979 のモード 01 のすべての値を PID C4 まで：145 の PID と 300 を超える読み取り値を、グループ分けと検索つきで。
- オドメーター、ギア、オイル温度、燃料流量、トルク、ブースト、排気温度、粒子フィルター、AdBlue、NOx、ハイブリッドバッテリー。車が報告する範囲で。
- 流れるグラフと CSV 記録。

![ライブデータ](docs/screenshot-live.png)

### 測定
- トリップコンピューター：燃費をリアルタイムと平均で、費用、CO2、距離、そして穏やかな運転スタイルのスコア。トリップコンピューターのない車でも使えます。
- パフォーマンス：速度信号から 0 から 100 km/h、80 から 120、クォーターマイル、制動距離を計測（閉鎖された道路のみ）。
- バッテリーとオルタネーター：静止電圧、始動時の電圧降下、負荷あり・なしの充電電圧を、4 つのステップで案内します。

### 点検
- レディネスモニター、フリーズフレーム、VIN を分かりやすい言葉で。
- モード 06 のコンポーネント監視：値と限界値、シリンダーごとの失火カウント。
- モード 09 からの ECU 名、キャリブレーション ID、チェックサムを、コントロールユニットごとに。
- ELM327 の生のターミナル。

### アダプターのテスト
- 本物の ELM327 か、互換品か。各バージョンのコマンドを問い合わせ、応答時間を測り、そこから何が言えるかを正直に伝えます。
- OBDLink などの STN アダプターを認識します。
- アダプターには何も書き込みません。

![アダプターのテスト](docs/screenshot-adapter.png)

### あらゆるケーブル、車へのあらゆる入口
Caruspex は、何がつながっていて、車がどのプロトコルで話すかを自分で調べます。

| インターフェース | 例 | 方式 |
|---|---|---|
| USB、Bluetooth、Bluetooth LE、Wi-Fi 経由の ELM327 | 安価な ELM327、Vgate、vLinker、Veepeak | シリアルポート、ペアリング済みまたは直接の BLE、TCP |
| STN チップ | OBDLink SX、EX、MX+、CX | ELM327 と同じ。より速いタイミング |
| SAE J2534 PassThru | Tactrix OpenPort 2.0、Mongoose、VCX Nano、Scanmatik、Godiag、J2534 モードの VAS 5054A | メーカーの 64 ビットドライバー。ISO-TP による CAN は Caruspex が処理 |
| SLCAN / Lawicel | CANable、USBtin、CANUSB | シリアルポート。自動ポート検索で見つかる |
| candleLight（Windows、macOS） | CANable、CANtact | USB で直接、ドライバーのインストール不要 |
| GVRET | Macchina M2 と A0、ESP32RET | シリアルポートまたは Wi-Fi。Wi-Fi はスマートフォンでも使える |
| SocketCAN（Linux） | PEAK PCAN-USB、Kvaser、candleLight 搭載の CANable、Raspberry Pi の CAN HAT | can0 など |
| KKL ケーブル（VAG 409.1） | FTDI または CP2102 のケーブル | K-Line、KWP1281 と KWP2000 |
| ENET ケーブル | F シリーズ以降の BMW と Mini | イーサネット上の HSFZ |
| DoIP ケーブル | 2016 年頃以降の多くの車 | イーサネット上の ISO 13400 |

どのインターフェースでも同じ機能が使えます。OBD-II と UDS 上の OBD、UDS による全コントロールユニット、BMW の
アドレッシング、ブロードキャスト値の受信（テスラ）、記録と再生です。

candleLight、GVRET、Wi-Fi 経由の CAN は、これまで模擬の機器でしか試しておらず、実機では試していません。

![接続](docs/screenshot-connect.png)

### CAN 経由の全コントロールユニット（UDS）
- 普通の ELM327 でも、Caruspex は全コントロールユニットを 1 つずつ問い合わせます。エンジン、ギアボックス、ABS、エアバッグ、メーターパネル、エアコンなど。2008 年頃以降のほとんどの車で使えます。
- ユニットごとの故障メモリーに、故障の種類（ショート、断線、信頼性なし ...）、部品番号、ソフトウェアとハードウェアのバージョンが付きます。
- VAG、BMW と Mini、フォード、マツダ、GM、トヨタ、日産、ヒュンダイ/起亜、ルノー、PSA のアドレス一覧。それ以外は、よく使われるアドレスを順に探索します。
- F シリーズ以降の BMW と Mini では、6F1 による BMW 独自の拡張アドレッシングと、128 個すべての診断アドレスの探索に対応。故障コードは ISTA が表示する BMW 形式（例：480A10）です。
- ユニットごとの消去。警告つき。

![全コントロールユニット](docs/screenshot-ecus.png)

### KKL ケーブルでの VW と Audi（KWP1281 と KWP2000）
- スロットルボディの適応：測定ブロック 060 または 098 での本物の基本設定（KWP1281 のみ。KWP2000 と TP 2.0 では、安全な方法が文書で確認できないため、当面は使えません）。
- ABS、エアバッグ、メーターパネル、コンフォートを含む全コントロールユニットのスキャンと、印刷できるレポート。
- 適応チャンネルと出力テスト。意図的に読み取り専用です。

### メーカー値とカスタム値
- 電気自動車のバッテリー：健全性、充電量、ばらつきつきのセル電圧、温度。ヒュンダイ Kona と Ioniq、起亜 e-Niro、ルノー Zoe、日産 Leaf、テスラ Model 3 と Y（CAN バスの受信による）に対応。すべての値に文書化された出典があります。
- [OBDb](https://github.com/OBDb) プロジェクトによる、さらに約 640 車種のメーカー値（バッテリー、タイヤ空気圧、オイル、走行距離計など）を、検出した車に合わせて自動で提案します。すべての計算式は OBDb 自身のデコーダーで検証済みです。
- 広く使われている Torque の CSV 形式で独自の値を読み込めます。Torque の計算式を完全に評価できます。

![バッテリーと充電](docs/screenshot-battery.png)

### 記録と再生
- 車とのセッションをファイルに記録し、あとで車なしで再生できます。トラブルシューティングに便利です。

### 車もアダプターもなしで
- 内蔵のデモカー：走り、暖機し、いくつか故障が記憶されていて、本物の ELM327 のように CAN で話します。
- 全コードのオフライン事典。ブランドで絞り込めます。

### 見た目と使い心地
- Odysync 風の新しい画面：落ち着いたダークテーマで、なめらかな遷移。
- 全ポートの自動検索つきの、ステップごとの接続。うまくいかないときは、その接続方式向けの短いチェックリスト（ドライバー、ペアリング、イグニッション、ビットレート、互換品のアダプター）と、Caruspex がすでに確認した内容を表示します。
- 初心者モードとプロモード：初心者には日常のページだけが表示され、整備工場向けのツール（KKL、アダプテーション、生コマンド、アドレス）はプロモードで現れます。
- 19 言語。設定はすぐに反映されます。
- 新しいバージョンが出ると知らせます。起動時に GitHub へ最新リリースを問い合わせるだけです（あなたや車に
  関するデータは送りません）。設定でオフにできます。

## 対応車両

OBD-II または EOBD を備えたすべての車両：ヨーロッパでは 2001 年以降のガソリン車と 2004 年以降のディーゼル車、アメリカでは 1996 年以降です。1990 年頃以降の古い VW、アウディ、セアト、シュコダは KKL ケーブルで使えます。車両のページで、その車にはどの方法が使えるかが分かります。

| 年代 | バス | 例 |
|---|---|---|
| 1995 年頃まで | メーカー固有 | 2x2 プラグ経由の KKL を使う VAG。それ以外は整備工場用ツールのみ |
| 1996 年から 2003 年頃 | K-Line（ISO 9141-2、KWP2000） | アウディ A2、VW ゴルフ IV、トヨタ、ルノー |
| 2004 年頃以降 | CAN（ISO 15765-4） | アウディ A4 B7、VW ゴルフ V、最近の日本車 |
| アメリカで 2005 年頃まで | SAE J1850 PWM と VPW | フォード、シボレー |
| 最新の車 | UDS 上の OBD（SAE J1979-2） | アメリカでは 2027 年モデルから義務化、一部の新しい車ではすでに採用。自動で検出して変換 |
| F シリーズ以降の BMW と Mini | ENET（イーサネット上の HSFZ）、または 6F1 アドレッシングの D-CAN | 全コントロールユニット |
| 2016 年頃以降の多くの車 | DoIP ケーブルによる DoIP（ISO 13400） | イーサネット上の OBD。自動で見つかる |
| テスラ Model 3 と Y | OBD なし：ブロードキャスト CAN フレーム | バッテリー、セル、温度、速度、オドメーターを受信で取得（診断コネクターではなく、センターコンソール後部のアダプターケーブルが必要） |

完全な電気自動車は OBD-II の排出ガスデータを提供する必要がありません。それでも一部は応答する車があります。応答がなくてもバス上に通信がある車では、Caruspex は受信専用で接続し、内蔵パックが把握している内容を読み取ります（今のところテスラ Model 3 と Y）。

## 対応アダプター

- **ELM327** 互換のすべてのアダプター：USB、クラシック Bluetooth（Windows と Linux ではペアリング後に RFCOMM で直接、または COM ポート経由）、**Bluetooth LE**
  （Vgate iCar Pro BLE、vLinker、OBDLink CX、Veepeak BLE など、一般的な GATT サービスを持つアダプター。
  スキャンで見つかり、ペアリング不要）、または TCP 経由の Wi-Fi
- F シリーズ以降の BMW と Mini 用の **ENET ケーブル**（OBD から RJ45）：Caruspex がネットワーク上で車を見つけ
  （HSFZ、ポート 6811 と 6801）、アダプターチップを介さずにイーサネットで全コントロールユニットを読み取ります。コンピューターには
  自動アドレス（169.254.x.x）が必要です。DHCP の応答がないとき、Windows、macOS、Linux が自分で割り当てます。
  ここでも Caruspex は読み取りだけです。コーディングとフラッシュは E-Sys、ISTA、チューニングツールに任せます。
- **KKL ケーブル（VAG 409.1）** なら何でも。FTDI または CP2102 ベースのケーブルは、K-Line 上では最安の
  互換品よりずっと信頼できます。KWP1281 には本物の FTDI FT232RL をおすすめします。
  OTG アダプターを付けた Android スマートフォンでも使えます。読み取りのみです（0.36 の新機能、実車では未確認）。
- オープンソースの **OpenDIAG アダプター**（ESP32-S3）：USB と Bluetooth LE の ELM327、および J2534 ドライバー。ファームウェアは [opendiag-firmware](https://github.com/maximus64/opendiag-firmware)、基板は [opendiag-hardware](https://github.com/maximus64/opendiag-hardware)。まだ実車では試していません。

Delphi DS150E、Autocom、VAS 5054A などの独自仕様のインターフェースは、ELM327 で話さないため対応していません。

| 機能 | ELM327 | KKL 409.1 |
|---|---|---|
| エンジンの故障の読み取りと消去 | はい | はい |
| ライブデータ、フリーズフレーム、レディネス | はい | はい |
| ABS、エアバッグ、メーターパネル、コンフォート | CAN 経由、2008 年頃から | はい |
| メーカーの測定ブロック | **いいえ** | はい |
| **スロットルボディの適応** | **いいえ** | はい |

これはソフトウェアではなくハードウェアの限界です。KWP1281 はブロックプロトコルで、すべてのバイトを
相手側が応答します。ELM327 のファームウェアは、リクエストとレスポンスのひと組しか扱えません。
KKL ケーブルは K-Line をそのまま通すので、Caruspex 自身がプロトコルを話せます。

### 2 つの VAG プロトコル、自動検出

| プロトコル | 典型的な対象 | 基本設定 |
|---|---|---|
| KWP1281（ブロックプロトコル） | 1.4 MPI エンジン | 専用コマンド（ブロック 0x28） |
| KWP2000（ISO 14230） | ボッシュ MED の 1.6 FSI | 当面は使用不可、安全な方法が文書で確認できない |

適応チャンネルと出力テストは、現在は KWP1281 の経路で実装されています。KWP2000 では、
アプリは黙って失敗せず、その旨を伝えます。

2004 年頃から 2012 年頃の VW、Audi、Seat、Skoda は CAN 上で VW TP 2.0 を使います。アプリは生の CAN インターフェース（J2534、SLCAN、SocketCAN、PCAN、Kvaser）を通じて、これらの車両のすべてのコントロールユニットにアクセスします。コマンドラインプログラム（`caruspex_cli tp20`）は ELM327 または STN アダプターでも可能で、読み取り専用です。これまでのテストは模擬したコントロールユニットによるもので、実車では試していません。

## 特長

- **完全な診断スタックが 2 つ**：任意の ELM327 アダプター経由の標準 OBD-II/EOBD と、素の KKL K-Line ケーブル経由の VW/Audi
  メーカー診断（KWP1281 と KWP2000）。
- **プロトコルをすべてゼロから実装**：KWP1281 は 1 バイトごとにその補数で応答します。
  これは ELM327 のファームウェアにはできないことです。Caruspex は K-Line を自分で駆動します。5 ボーの起動
  アドレスも、シリアルのブレーク信号を切り替えて 1 ビットずつ送り、期限ベースのタイミングで制御するので、OS の
  スケジューリングのゆらぎが 10 ビットの間に積み重なりません。
- **プロトコルの自動検出**：起動のあと、ECU が返す 2 つのキーバイトから
  KWP1281 か KWP2000（ISO 14230）かが分かり、Caruspex はそれに合わせて切り替えます。
- **モジュール式の Rust ワークスペース**：分野ごとに 1 つの crate（アダプター接続、プロトコル、ネットワークと CAN、車両、データ、
  記録、分析、デモカー、コマンドラインツール）があり、その上に Tauri アプリが載ります。コアは画面のことを何も知らないので、
  アプリとコマンドラインツールはまったく同じコードで動きます。
- **車なしでテスト**：模擬 ECU（`crates/caruspex-protocols/tests/common/`）が
  バイト単位のハンドシェイクを再現し、偽のゲートウェイが ENET と DoIP の代わりをし、偽の J2534 ドライバーが PassThru の経路をカバーし、
  Python の ELM327 シミュレーターでアプリのエンドツーエンドの実行ができます。
- **翻訳は 1 セット**：コアと画面は `translations/<code>/` にある同じ翻訳ファイルを共有します。
  19 言語分です。コアは英語の文章をキーに文章を探し、画面は
  同じファイルから自分のカタログを作ります。
- **どんな車も認識**：1,280 のメーカーコードを持つ VIN デコーダーと、1980 年以降の
  8,800 を超えるモデル世代のカタログが、どの車がつながっているか、何が使えるかを教えてくれます。
- **内蔵のデモカー**：プロセス内の ELM327 で、CAN 上にエンジンとギアボックスがあり、
  ハードウェアなしですべてを試せます。
- **手入力ではなく生成されたデータ**：約 16,000 の故障コード。その多くは `tools/gen_dtc.py` が規則的なコード群
  （シリンダーごと、バンクごと、酸素センサーごと）から計算して作ります。

## 技術スタック

| 分野 | 技術 |
|---|---|
| 言語 | Rust（edition 2024） |
| 画面 | Tauri 2、React 19、TypeScript、ビルドは Vite |
| ライブラリ | `serialport`（シリアルポート）、`btleplug`（Bluetooth LE）、`libloading`（J2534 ドライバー） |
| ローカライズ | コアと画面で共通の JSON ファイル一式を `translations/` に配置、19 言語 |
| ビルド | Cargo ワークスペース、画面は npm |
| テスト | 模擬 ECU、偽のゲートウェイ、偽の J2534 ドライバーに対する `cargo test` |
| ツール | Python 3（コードと表のジェネレーター、翻訳チェック、ELM327 シミュレーター） |
| プラットフォーム | Windows 10 と 11、Linux、macOS、Android |

<!-- tested -->
## 動作確認済み

これまでに Caruspex で実際に試したものを、正直に挙げます。それ以外はすべて規格に沿って作られ、模擬コントロールユニット、偽のゲートウェイ、偽のドライバーでテストされていますが、まだ実車では試していません。

| 車両 | インターフェース | 動作したもの | 未解決 | バージョンとレポート |
| --- | --- | --- | --- | --- |
| Acura TL II, 2000, V6 | ELM327 v1.5, Bluetooth | OBD でのライブ値、レディネス、故障（車は車台番号を返さない） | 0.34.1 で変更済み、実車ではまだ未確認 | 0.34.0、[#414](https://github.com/SenseiIssei/Caruspex/issues/414) |
| Audi A4 B8, 2010, 2.0 TDI (CAHB) | OBD-Diag AGV4000B v1.3 | OBD での車台番号、レディネス、故障 | 個別のコントロールユニット | 0.29.0、[#137](https://github.com/SenseiIssei/Caruspex/issues/137) |
| Audi A6 C5 Avant, 2001, 1.8T (AWT) | KKL ケーブル、VAG 409.1, FTDI FT232R | • 故障を読み取り：エンジン、ABS、エアバッグ、メーターパネル<br>• 応答あり：イモビライザー<br>• 測定ブロック | • 見つからず：エアコン<br>• 0.30.0 で変更済み、実車ではまだ未確認 | 0.29.0、[#69](https://github.com/SenseiIssei/Caruspex/issues/69) |
| Audi TT 8N, 1.8T (BAM) | KKL ケーブル、FTDI FT232R | • 故障を読み取り：エンジン、ABS、エアバッグ、メーターパネル<br>• 応答あり：イモビライザー<br>• 測定ブロック | • ときどきしか応答しない：ABS<br>• 見つからず：エアコン<br>• 0.30.0 で変更済み、実車ではまだ未確認 | 0.29.0 ([a2aaf94d](https://github.com/SenseiIssei/Caruspex/commit/a2aaf94d))、[#72](https://github.com/SenseiIssei/Caruspex/issues/72)、[#110](https://github.com/SenseiIssei/Caruspex/issues/110)、[#133](https://github.com/SenseiIssei/Caruspex/issues/133)、ログあり |
| BMW i4 G26 | ENET ネットワークケーブル | • 28 個のコントロールユニットとその故障<br>• 高電圧バッテリーと走行距離 | このケーブルでの OBD の値 | 0.28.0 ([84e3c5b5](https://github.com/SenseiIssei/Caruspex/commit/84e3c5b5))、[#117](https://github.com/SenseiIssei/Caruspex/issues/117)、[#119](https://github.com/SenseiIssei/Caruspex/issues/119)、ログあり |
| Fiat Doblo, 2013, 1.6 Multijet | Vgate iCar Pro 2S, Bluetooth | OBD でのライブ値、レディネス、故障（車は車台番号を返さない） | 個別のコントロールユニット | 0.34.0、[#427](https://github.com/SenseiIssei/Caruspex/issues/427) |
| Ford E-350, 1999, V10 | ELM327 v1.5, Bluetooth | OBD でのライブ値、レディネス、故障（車は車台番号を返さない） |  | 0.34.0、[#366](https://github.com/SenseiIssei/Caruspex/issues/366) |
| なし、車なしでのアダプターのテスト | STN2232 チップ搭載の OBDLink | チップ、ファームウェア、コマンドを正しく認識 |  |  |
|  | その他すべてのアダプターとインターフェース |  | まだ実車では未テスト |  |

ご自分の車で Caruspex を試しましたか？ぜひ[テストレポート](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml)を送ってください。どのレポートもメーカーとインターフェースごとにこの一覧に載ります。
<!-- /tested -->

<!-- help -->
## 協力できること

Caruspex は、私が空き時間に取り組んでいる趣味のプロジェクトです。自分一人ではできないことがあり、そのどれもがすべてのユーザーの役に立ちます。

- **ご自分の車で試す。** デモ車を除けば、これまでほぼすべてが模擬コントロールユニットでしかテストされていません。車、アダプター、うまくいったこととうまくいかなかったことを書いた短い[テストレポート](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml)が、何よりの助けになります。特に必要なのは次のものです。
  - K-Line を持つ車：2005 年頃までの VW グループや BMW の E シリーズなど、KKL または OBDLink ケーブルで接続するもの
  - VW グループのディーゼル車：アイドリング中と走行中に、エンジンコントロールユニットがすすの値を読むための拡張診断セッションを許可するかどうか
  - DoIP を使う新しい車（VW MEB、Volvo、MBUX 搭載の Mercedes）：スキャンで見つかるコントロールユニットの一覧
  - 電気自動車、特に Tesla Model S と X、BYD、Xpeng、NIO
- **記録を共有する。** アプリでセッションを記録し、**記録を共有**を使ってください。個人データを取り除き、何かがパソコンの外に出る前に、何が残るかを表示します。記録を見れば車がどう応答するかが正確にわかるので、車が手元になくても対応できます。
- **自由に使える情報源を教える。** メーカー固有の故障コード（たとえば BMW、Opel、Renault、PSA、Volvo）、OBD コネクターの正確な位置、さらに多くの車の信号は、自由に使える情報源（CC0、CC BY、CC BY-SA、MIT またはパブリックドメイン）からしか取り込みません。心当たりがあれば、リンクを添えて issue を作成してください。ご自分の車でコネクターがどこにあるかを教えていただくだけでも助かります。
- **翻訳を改善する。** Caruspex は 19 の言語に対応していますが、そのほとんどはまだネイティブスピーカーの確認を受けていません。ご自分の言語で不自然な表現があれば、[translations/TRANSLATING.md](translations/TRANSLATING.md) に直し方が書いてあります。
- **コード。** プルリクエストを歓迎します。[CONTRIBUTING.md](CONTRIBUTING.md) をご覧ください。
- **コーヒーをおごる。** Caruspex は無料で、これからも無料です。整備工場に行かずに済んだなら、[GitHub Sponsors](https://github.com/sponsors/SenseiIssei) か [Ko-fi](https://ko-fi.com/senseiissei) で支援していただけるとうれしいです。

[![Sponsors](https://senseiissei.github.io/Caruspex/sponsors.svg)](https://github.com/sponsors/SenseiIssei)
<!-- /help -->

## ダウンロード

ビルド済みのパッケージは [リリースページ](https://github.com/SenseiIssei/Caruspex/releases) にあります。

| システム | ファイル | 備考 |
|---|---|---|
| Windows 10 と 11、64 ビット | `Caruspex-<version>-windows-x64-setup.exe` | 管理者権限なしでインストールでき、`caruspex_cli` を検索パスに追加できます。インストール済みの 0.8 はその場で更新し、WebView2 ランタイムは足りないときだけインストールします |
| Windows 10 と 11、64 ビット | `Caruspex-<version>-windows-x64.zip` | ポータブル版。展開して起動するだけ。WebView2 ランタイムが必要ですが、Windows 10 と 11 には最初から入っています |
| macOS 13 以降、Apple Silicon | `Caruspex-<version>-macos.dmg` | アプリを「アプリケーション」へドラッグ |
| Linux、x86_64 | `Caruspex-<version>-linux-x86_64.AppImage` | `chmod +x` してから起動 |
| Debian と Ubuntu、64 ビット | `Caruspex-<version>-linux-amd64.deb` | `sudo apt install ./Caruspex-<version>-linux-amd64.deb` でインストール |
| Android 7 以降 (ARM, 64-bit) | `Caruspex-<version>-android-arm64.apk` | ファイルを開き、ブラウザーに不明なアプリのインストールを一度許可します。Play ストアのアプリではないため、Android が確認してきます。 |
| コマンドラインツールのみ | `caruspex_cli-<version>-windows-x64.zip`、`caruspex_cli-<version>-linux-x86_64.tar.gz`、`caruspex_cli-<version>-macos.tar.gz` | スクリプトとサーバー用。画面なし |

パッケージにはまだ署名がないため、システムが一度だけ確認してきます。Windows："詳細情報"、次に"実行"。macOS：一度開こうとした後、システム設定、プライバシーとセキュリティ、"このまま開く"。

## ビルド

必要なもの：安定版の Rust ツールチェーン（edition 2024、Rust 1.94 以降）、npm つきの Node 26、そしてジェネレーターと翻訳チェック用の
Python 3。Linux では、画面とアダプター接続に必要なシステムパッケージも必要です
（Debian と Ubuntu での名前）。

```bash
sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config
```

Windows には Visual Studio の C++ ツール（[Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) のワークロード「C++ によるデスクトップ開発」）と WebView2 ランタイム（Windows 10 と 11 には含まれています）が必要です。macOS には Xcode のコマンドラインツール（`xcode-select --install`）が必要です。

画面の依存関係を最初に一度インストールしてから、コマンドラインツールとアプリをビルドします。

```bash
npm --prefix app ci
```

```bash
cargo build --release -p caruspex-cli
```

```bash
npm --prefix app run tauri -- build
```

`npm --prefix app run dev:app` は、開発中にライブリロードつきでアプリを起動します。Tauri のウィンドウなしの
画面だけなら、内蔵のデモカーを使って普通のブラウザーで動かせます。

```bash
npm --prefix app run dev
```

`http://localhost:5287/?demo` を開くと、すぐにデモカーに接続します。`?lang=de` で言語を、
`?theme=light` でライトテーマを選べます。たとえば `?demo&lang=de&theme=light` です。Tauri のシェルがないとアダプターには
アクセスできないので、ブラウザー版が知っているのはデモカーだけです。

### Linux でのシリアルポートの権限

`sudo` なしでアダプターにアクセスするには：

```bash
sudo usermod -aG dialout $USER
```

そのあと、いったんログアウトしてから再びログインしてください。

## ビルドの成果物

| 成果物 | 説明 |
|---|---|
| `target/release/caruspex` / `caruspex.exe` | Tauri の画面つきのアプリ（`tauri build` はインストーラーとバンドルも `target/release/bundle/` に出力します） |
| `target/release/caruspex_cli` / `caruspex_cli.exe` | 同じコアで動く、スクリプトから使えるコマンドラインツール。[コマンドラインツール](#コマンドラインツール) を参照 |

### パッケージとリリース

`bash tools/package.sh` は、現在のシステム用のパッケージを `dist/` に作ります。Windows ではインストーラーと
2 つの zip（インストーラーには [Inno Setup 6](https://jrsoftware.org/isinfo.php) が必要）、macOS では dmg とコマンドラインのアーカイブ、
Linux では AppImage、`.deb`、コマンドラインのアーカイブです。そのあと `bash tools/smoke_test.sh` が、ユーザーと同じようにインストールするか
開き、両方のプログラムを起動して、また取り除きます。CI は毎回この両方を実行します。

リリースはタグから作られます。`bash tools/release.sh <version>` は、何もプッシュせずに専用のブランチで準備します。
`Cargo.toml` と `app/package.json` のバージョンを設定し、`changelog/<version>.md`（ドイツ語と英語）を作り、
チェック、テスト、パッケージ作成、スモークテストを実行し、README のスクリーンショット（`tools/screenshots.sh de` と
`tools/screenshots.sh en`）を更新します。プルリクエストがマージされたら、タグ `v<version>` を付けてタグをプッシュします。CI は 3 つの
システムすべてをビルドし、パッケージと変更一覧つきでリリースを公開します。

CI（`.github/workflows/build.yml`）はまず Linux でフォーマット、生成された表のチェック、翻訳チェック、
画面のビルド、clippy を実行し、そのあと Windows、Linux、macOS でテスト、パッケージ作成、スモークテストを行います。
2 つ目のワークフロー（`.github/workflows/data-check.yml`）は、月に一度、上流に新しい VIN コード、車両、DBC ファイルがないか調べ、
新しい内容をまとめた issue を作ります。

## テスト

```bash
cargo test --workspace
```

約 2,000 のテストが数分で実行され、すべて車なしで動きます。ELM327 の応答パーサー、故障コードの
デコード、PID の変換、車両プロファイルと VIN デコーダー、デモカーに対する OBD-II と UDS のサービス、
模擬コントロールユニットに対する KWP1281 と KWP2000 の完全なセッション、偽のゲートウェイに対する ENET（HSFZ）と DoIP、
偽のドライバーに対する SLCAN と J2534 の経路、記録と再生、そして分析（状態チェック、バッテリーテスト、
トリップコンピューター、パフォーマンスタイマー）を対象にしています。コマンドラインのテストはビルドした `caruspex_cli` を実行し、その出力を
`crates/caruspex-cli/tests/golden/` のゴールデンファイルと比較します。このファイルには、以前の C++ 版が同じ
コマンドで出力した内容が入っているので、古いツールとの違いがあればすぐ分かります。

CI がテスト以外に実行するチェック：

```bash
cargo fmt --all --check
```

```bash
cargo clippy --workspace --all-targets -- -D warnings
```

```bash
python tools/i18n_rust.py --strict
```

```bash
npm --prefix app run build
```

最初の 2 つはフォーマットとリントです。`tools/i18n_rust.py --strict` は、コアの文章が翻訳ファイルにないとき、
または 19 言語のどれかで翻訳が欠けているときに失敗します。画面のビルドは、`I18N_STRICT=1` を設定すると自分の
文章を同じ方法で確認します。生成された表を更新するには、`python tools/gen_dtc.py`、`gen_vehicles.py`、`gen_ecus.py`、
`gen_pids.py` を実行してください。コミット済みの内容と異なると CI は失敗します。

## 車なしで試す

いちばん手軽なのは内蔵のデモカーです。接続ページで「デモカー」を選ぶか、次のように起動します。

```bash
target/release/caruspex --demo --language en
```

`caruspex --help` はアプリのすべてのオプションを一覧表示します：`--tcp`、`--port`、`--bluetooth`、`--enet`、`--can`、
`--replay`、`--report`、`--language`、`--theme`、`--page`、`--shot`、`--size`。

Python のシミュレーターは、K-Line 上のアウディ A2 のエンジンを再現するか、`--can` を付けると、エンジンと
ギアボックスを持つ CAN の車を再現します（ヘッダー、ISO-TP、コントロールユニットごとのモード 06 と 09）。

```bash
python tools/mock_elm327.py --can
```

そのあとアプリを接続します（Windows ではバイナリは `target/release/caruspex.exe` です）。

```bash
target/release/caruspex --tcp 127.0.0.1:35000 --language en
```

コマンドラインツールもシミュレーターに対して使えます。

```bash
target/release/caruspex_cli read --tcp 127.0.0.1:35000
```

### コマンドラインツール

`caruspex_cli <command>`。`--demo`、`--tcp HOST[:PORT]`、`--port NAME [--baud N]`、`--enet HOST|auto`、
`--can SPEC`、`--replay FILE` と組み合わせます。

| コマンド | 機能 |
|---|---|
| `read` | 警告灯、レディネス、故障コード。VIN からメーカーが分かる場合は、そのメーカーでの意味つき |
| `vin` | VIN、その内容（メーカー、国、年式、チェックディジット）、カタログの該当車 |
| `freeze` | すべてのフリーズフレーム。記憶された故障ごとに 1 つ |
| `lifetime` | 新車のときからの走行距離、燃料、エンジン稼働時間。EU の新車は 2021 年からこれを出力する義務があります。未確認：応答の形式は 1 台の車でしか確かめていません |
| `health` | 状態チェック：故障、レディネス、モード 06、ライブの計測系列（`--seconds N`、既定は 15） |
| `probe` | アダプターのテスト：ELM327 の正体、知っているコマンド、往復時間 |
| `uds` | CAN 上の UDS：全コントロールユニットの識別情報と故障メモリー（独自のアドレスには `--ids A,B,...`） |
| `custom` | 内蔵パック（`--pack NAME`）または Torque の CSV（`--csv FILE`）にあるメーカー値とカスタム値を、1 回 |
| `log` | ライブ値を CSV で 1 行ずつファイルまたは標準出力へ（`--pids 0C,0D`、`--every MS`、`--seconds N`）。1 日動かしても 1 分後と同じ少ないメモリーで済みます |
| `pids` | 車が提供するライブ値（モード 01）を CSV で、`--json` を付けると JSON で出力。CSV に VIN は入りません |
| `live`、`info`、`clear`、`ecus`、`ports`、`kklcheck` | ライブ値、VIN と最初のフリーズフレーム、消去（いずれもコントロールユニットごと）、シリアルポート、KKL ケーブルの自己診断 |
| `enet`、`interfaces` | ネットワーク上の BMW と Mini の車、DoIP の車を探す。このコンピューターの CAN インターフェース（J2534 ドライバー、SocketCAN）を一覧表示 |
| `mcp` | MCP サーバー：Claude Desktop、Claude Code、VS Code、Cursor などの AI プログラムが Caruspex を通して車を読み取ります。[docs/mcp.md](docs/mcp.md) を参照 |
| `version`、`help` | プログラムのバージョン、コマンドとオプションの完全な一覧 |

`--json` は `read`、`clear`、`live`、`vin`、`health`、`probe`、`freeze`、`info`、`ecus`、`uds`、`custom` をスクリプト向けに JSON で出力します。`--record FILE`
はアダプターとのセッション全体を `--replay` 用に保存します。`--fast-timing` はアダプターを積極的な適応
タイミングに切り替えます。`-v` はアダプターへのコマンドをすべて記録します（`--json` と一緒のときは stderr に出力）。`caruspex_cli help` ですべて確認できます。
`--no-can` は 2003 年または 2004 年のトヨタ 4Runner で CAN を使わないようにします（試すだけでも横滑り防止装置が乱れることがあります）。

```bash
target/release/caruspex_cli health --demo --json > health.json
```

このページのスクリーンショットはデモカーのもので、アプリ自身が撮影しています。
`--demo --page faults --shot shot.png --size 1440x920` はページを開き、数秒後にウィンドウの画像を保存して
終了します（`tools/screenshots.sh` は一式を撮影します）。

## プロジェクト構成

```
crates/caruspex-i18n/       言語：ドイツ語と英語はコード内、残りの 17 言語は translations/ から
crates/caruspex-vehicles/   VIN デコーダーと車両カタログ（ブランド、モデル、世代、コネクター、バス）
crates/caruspex-data/       故障コード、PID、コントロールユニットのアドレス、コードと部品の対応
crates/caruspex-link/       アダプターへの経路（シリアル、TCP、Bluetooth LE）、ELM327 ドライバー、アダプターのテスト
crates/caruspex-protocols/  OBD-II、UDS、KWP2000、KWP1281（K-Line、バイト単位）
crates/caruspex-net/        BMW ENET（HSFZ）、DoIP、SLCAN、GVRET、candleLight、SocketCAN、J2534 PassThru
crates/caruspex-record/     記録と再生、カスタム値（Torque CSV、PID パック）、JSON ライター
crates/caruspex-analysis/   状態チェック、ドライブサイクルのガイド、トリップコンピューター、パフォーマンスタイマー、バッテリーテスト
crates/caruspex-demo/       内蔵のデモカー：模擬コントロールユニットを持つ ELM327
crates/caruspex-local/      アプリが自分の接続を caruspex_cli mcp に貸すためのローカルの通路
crates/caruspex-mcp/        AI プログラム向けの MCP サーバー（caruspex_cli mcp）
crates/caruspex-cli/        コマンドラインツールとゴールデンファイルのテスト
app/src/                    画面：React 19 と TypeScript（ページ、シェル、状態、レポート、i18n）
app/src-tauri/              Tauri アプリ：ウィンドウ、コマンド、更新チェック、コマンドラインオプション
translations/               コアと画面で共通の翻訳ファイル、19 言語
data/                       手作業で管理する CSV の車両カタログ、コントロールユニットと PID のソース
tools/                      ジェネレーター、翻訳チェック、パッケージ作成、リリースとスクリーンショットのスクリプト、ELM327 シミュレーター
docs/                       README のスクリーンショット
packaging/                  Windows のインストーラースクリプト、Linux の desktop ファイル、macOS の Info.plist
changelog/                  バージョンごとのリリースノート、ドイツ語と英語
```

故障コードのデータベースは生成されます。`tools/gen_dtc.py` が、規則的な EOBD のコード群と
`tools/dtc/` にある選りすぐりのリストを `crates/caruspex-data/src/generated/*.rs` に展開します。データを変更したら再実行してください。

```bash
python tools/gen_dtc.py
```

車両カタログも同じ仕組みです。`data/vehicles/` の CSV ファイルを編集してから、次を実行します。

```bash
python tools/gen_vehicles.py
```

コントロールユニットのアドレスと PID パックには `tools/gen_ecus.py` と `tools/gen_pids.py` があります。翻訳については
[translations/TRANSLATING.md](translations/TRANSLATING.md) に説明があります。コードに文章を追加したあとは、
`python tools/i18n_rust.py` で、まだ翻訳が必要なものが一覧表示されます。

## コードの消去についての注意

OBD のモード 04 は、故障メモリー、フリーズフレーム、レディネスモニターを消去します。その直後は、
車は完全なドライブサイクルを数回終えるまで排出ガス検査に通りません。また、原因がまだ残っているコードは、
少し走ればまた戻ってきます。消去は修理ではありません。

<!-- people -->
## 貢献者

コード、データ、翻訳：

<a href="https://github.com/SenseiIssei"><img src="https://github.com/SenseiIssei.png?size=96" width="48" height="48" alt="SenseiIssei" title="SenseiIssei"></a>
<a href="https://github.com/lkusinski"><img src="https://github.com/lkusinski.png?size=96" width="48" height="48" alt="lkusinski" title="lkusinski"></a>
<a href="https://github.com/davidelang"><img src="https://github.com/davidelang.png?size=96" width="48" height="48" alt="davidelang" title="davidelang"></a>
<a href="https://github.com/a0548499477"><img src="https://github.com/a0548499477.png?size=96" width="48" height="48" alt="a0548499477" title="a0548499477"></a>
<a href="https://github.com/iceyy-y"><img src="https://github.com/iceyy-y.png?size=96" width="48" height="48" alt="iceyy-y" title="iceyy-y"></a>
<a href="https://github.com/mhdwasi"><img src="https://github.com/mhdwasi.png?size=96" width="48" height="48" alt="mhdwasi" title="mhdwasi"></a>
<a href="https://github.com/matt2005"><img src="https://github.com/matt2005.png?size=96" width="48" height="48" alt="matt2005" title="matt2005"></a>
<a href="https://github.com/peter9811"><img src="https://github.com/peter9811.png?size=96" width="48" height="48" alt="peter9811" title="peter9811"></a>
<a href="https://github.com/MauroKinjuk"><img src="https://github.com/MauroKinjuk.png?size=96" width="48" height="48" alt="MauroKinjuk" title="MauroKinjuk"></a>
<a href="https://github.com/janokary"><img src="https://github.com/janokary.png?size=96" width="48" height="48" alt="janokary" title="janokary"></a>

[SenseiIssei](https://github.com/SenseiIssei) · [lkusinski](https://github.com/lkusinski) · [davidelang](https://github.com/davidelang) · [a0548499477](https://github.com/a0548499477) · [iceyy-y](https://github.com/iceyy-y) · [mhdwasi](https://github.com/mhdwasi) · [matt2005](https://github.com/matt2005) · [peter9811](https://github.com/peter9811) · [MauroKinjuk](https://github.com/MauroKinjuk) · [janokary](https://github.com/janokary)

修正につながった、実際の車やパソコンからの報告： [harrifi](https://github.com/harrifi), [FranzBranntvino](https://github.com/FranzBranntvino), [rb9b45n62s-spec](https://github.com/rb9b45n62s-spec), [San0M](https://github.com/San0M), [tolgakurtuluss](https://github.com/tolgakurtuluss), [xiaolong100](https://github.com/xiaolong100), [Frosty-Teh-Snowman](https://github.com/Frosty-Teh-Snowman)
<!-- /people -->

<!-- legal -->
## 安全と責任

Caruspex は自由な趣味のプロジェクトであり、[MIT ライセンス](LICENSE) にあるとおり無保証で提供されます。ご利用は自己責任でお願いします。

- 運転中は絶対に操作しないでください。設定は停車中に行い、ライブ値は同乗者に見てもらってください。
- 故障の消去、アクチュエータテスト、基本設定は車に何かをさせます。Caruspex はそれぞれの前に確認します。停車して車を固定した状態で、作業を許された車両でのみ行ってください。
- Caruspex は整備工場の代わりにはなりません。故障コードは症状を示すもので、原因を示すとは限りません。ブレーキ、エアバッグ、ステアリングなど安全に関わるものは専門家に任せてください。
- 消去は修理ではありません。消去した故障やリセットされたレディネスモニターにより、排ガス検査や車検に通らないことがあります。
- Caruspex は走行距離、イモビライザー、キー、排ガス浄化装置、タコグラフを変更しません。また、そうした変更を行う貢献は受け付けません。走行距離計、排ガス浄化装置、タコグラフの改ざんは多くの国で違法です。

## 商標

自動車メーカー、車種、アダプター、プログラム、規格の名称（例：Volkswagen、Audi、BMW、Mercedes-Benz、Tesla、OBDLink、ELM327、VCDS、ISTA）は、それぞれの所有者の商標です。Caruspex がどの車、アダプター、インターフェースで動作するかを示すためだけに記載しています。Caruspex は独立したプロジェクトであり、自動車メーカー、アダプターメーカー、ソフトウェアベンダーのいずれとも提携しておらず、承認や後援も受けていません。アプリとこのリポジトリはこれらの企業のロゴを使用していません。

## ライセンスと出典

コードは MIT ライセンスです。[LICENSE](LICENSE) を参照してください。プログラムに含まれるライブラリとそのライセンスは [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) にあり、アプリでは設定画面に表示されます。プログラムに組み込まれたデータ：

- 約 640 車種のメーカー値。[OBDb](https://github.com/OBDb) から変換したもので、OBDb と同じく CC BY-SA 4.0 です。コードとは別に [data/obdb](data/obdb) に置かれ、ライセンスと出典一覧（[ATTRIBUTION.md](data/obdb/ATTRIBUTION.md)）が付いています。
- CAN 信号の定義は [opendbc](https://github.com/commaai/opendbc)（comma.ai）と [model3dbc](https://github.com/joshwardell/model3dbc) から、MIT ライセンス（[data/opendbc](data/opendbc)、[data/tesla](data/tesla)）。
- Hyundai Ioniq と Kona、Kia e-Niro、Nissan Leaf、Renault Zoe のバッテリー値は OBDb（CC BY-SA 4.0、このパックも同じ）、[Open Vehicle Monitoring System](https://github.com/openvehicles/Open-Vehicle-Monitoring-System-3)、[evDash](https://github.com/nickn17/evDash)（どちらも MIT）に基づきます：[data/pids](data/pids) ([ATTRIBUTION.md](data/pids/ATTRIBUTION.md))。
- エンジンコードは Wikipedia の記事から、CC BY-SA 4.0（[data/engines](data/engines)、各行に記事と版を記載）。
- VIN のメーカーコードは [NHTSA vPIC](https://vpic.nhtsa.dot.gov)（パブリックドメイン）と [Wikidata](https://www.wikidata.org)（CC0）で確認済み。[Wikibooks の WMI 一覧](https://en.wikibooks.org/wiki/Vehicle_Identification_Numbers_%28VIN_codes%29/World_Manufacturer_Identifier_%28WMI%29) にしかないコードは CC BY-SA 4.0 で、[data/wmi](data/wmi) に分けて置いています。VIN から分かる車種は、ニュージーランド（NZTA Waka Kotahi）、フィンランド（Traficom）、ウクライナ（内務省）、スペイン（DGT）の公開車両登録データの集計によるもので、CC BY です。日本向けの車の車台番号は国土交通省 [MLIT](https://www.mlit.go.jp/jidosha/) の一覧も編集して使っています（公共データ利用規約 第1.0版、Public Data License 1.0）。
- 車両の寸法は [Wikidata](https://www.wikidata.org) / [RDW Open Data](https://opendata.rdw.nl) から、CC0。
- SIL Open Font License 1.1 のフォント：JetBrains Mono ([OFL.txt](resources/fonts/OFL.txt)), Inter ([OFL-Inter.txt](resources/fonts/OFL-Inter.txt)), Plus Jakarta Sans ([OFL-PlusJakartaSans.txt](resources/fonts/OFL-PlusJakartaSans.txt))。
<!-- /legal -->
