<!-- en: 93ca5945 -->
# インストール

すべてのバージョンは[リリースページ](https://github.com/SenseiIssei/Caruspex/releases/latest)にあります。下のリンクからは常に最新版をダウンロードできます。Caruspex は必ずここから入手してください。ほかの場所で配布されているものは、改変されているおそれがあります。

| システム | ファイル | 備考 |
|---|---|---|
| Windows 10 と 11 | [インストーラー](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) | 管理者権限は不要 |
| macOS 13 以降、Apple Silicon | [ディスクイメージ](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) | Intel 版はありません |
| Linux x86_64 | [AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) | ほぼすべてのディストリビューションで動作 |
| Debian、Ubuntu | [.deb パッケージ](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) | |
| Android 8 以降 | [APK](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) | 64 ビット ARM (ほぼすべてのスマートフォン) |
| iPhone、iPad | [TestFlight](https://testflight.apple.com/join/R3R5avF2) | TestFlight でテスト中で、App Store にはありません |

Windows と macOS のパッケージは **有料の証明書で署名していない** ため、初回起動の前に一度だけシステムの確認が表示されます。ファイルが本物かを確かめる方法は[アップデートとダウンロードの確認](Updates-and-verifying-downloads.md)にあります。

パッケージはすべて GitHub で配布しています。中国本土からは、GitHub に接続できないことがあります。ダウンロードが途中で切れたら、時間をおくか、別のネットワークで試してください。公式の配布場所はほかにありません。誰かからファイルを受け取った場合は、開く前に本物かどうかを確認してください。

## Windows

1. インストーラーを実行します。コマンドラインツール `caruspex_cli` を検索パスに追加することもできます。Microsoft の WebView2 ランタイムは、入っていない場合にだけインストールされます。
2. SmartScreen に不明なアプリだと表示されたら、**詳細情報** をクリックし、**実行** を押します。

リリースページにはポータブル版の zip もあります。展開して `caruspex.exe` を起動してください。

USB アダプターには、中のチップ用のドライバーが必要です。たいていは Windows が自動で見つけます。COM ポートが出てこないときは[トラブルシューティング](Troubleshooting.md#no-port-appears)をご覧ください。

## macOS

1. ディスクイメージを開き、Caruspex を **アプリケーション** にドラッグします。
2. 初回の起動は拒否されます。**システム設定** の **プライバシーとセキュリティ** を開き、下のほうにある **このまま開く** をクリックしてください。必要なのは一度だけです。

## Linux

AppImage は、実行権限を付けると起動できます。以後のアップデートはアプリ自身が行います。

```bash
chmod +x Caruspex-linux-x86_64.AppImage
./Caruspex-linux-x86_64.AppImage
```

.deb パッケージは `apt` でインストールします。

```bash
sudo apt install ./Caruspex-linux-amd64.deb
```

シリアルアダプターを使うには `dialout` グループの権限が必要です。一度だけ自分のユーザーを追加し、ログアウトしてから再度ログインしてください。

```bash
sudo usermod -aG dialout $USER
```

## Android

APK を開き、ブラウザーに不明なアプリのインストールを一度だけ許可します。Play ストアのアプリではないため、Android が確認を求めます。スマートフォンでできることとできないことは[スマートフォンとタブレット](Phones-and-tablets.md)にあります。

## iPhone と iPad

アプリはすでにあり、Apple の [TestFlight](https://testflight.apple.com/join/R3R5avF2) でテスト中です。**まだ App Store にはありません**。何ができて何ができないかは[スマートフォンとタブレット](Phones-and-tablets.md#iphone-and-ipad)をご覧ください。

## コマンドラインツールだけ

`caruspex_cli` は Windows インストーラーに同梱され、Windows、Linux、macOS 向けの単体アーカイブもリリースページにあります。[コマンドライン](Command-line.md)を参照してください。

## Caruspex の削除

1. データも消したい場合は、先に[設定](Settings.md)の **すべてのデータを削除** を押してください。
2. Windows では **設定** の **アプリ** から削除します。macOS では Caruspex を **アプリケーション** の外にドラッグします。Linux では AppImage を削除するか、`sudo apt remove caruspex` を実行します。スマートフォンではアプリを削除してください。データも一緒に消えます。

自分で保存したレポートや記録は、保存した場所に残ります。

## 動作中に必要なもの

待機時のメモリ使用量は、全プロセス合わせて約 220 から 330 MB です。その大半は、画面を描画するシステムの Web ビューが使います。プログラム本体は 10 MB 未満で、CPU はほとんど使いません。測定方法は [docs/performance.md](../performance.md) にあります。
