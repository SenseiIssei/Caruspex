<!-- en: 4451f4e6 -->
# インストール

すべてのバージョンは[リリースページ](https://github.com/SenseiIssei/Caruspex/releases/latest)にあります。下のリンクは常に最新版を取得します。Caruspex はここからだけダウンロードしてください。他の場所のコピーは改変されているおそれがあります。

| システム | ファイル | 備考 |
|---|---|---|
| Windows 10 と 11 | [インストーラー](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) | 管理者権限は不要 |
| macOS 13 以降、Apple Silicon | [ディスクイメージ](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) | Intel 版はありません |
| Linux x86_64 | [AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) | ほぼすべてのディストリビューションで動作 |
| Debian、Ubuntu | [.deb パッケージ](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) | |
| Android 7 以降 | [APK](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) | 64 ビット ARM（ほぼすべてのスマートフォン） |
| iPhone、iPad | まだありません | TestFlight でテスト中で、App Store にはありません |

Windows と macOS のパッケージは **有料の証明書で署名していない** ため、初回起動の前にシステムが一度確認してきます。ファイルが本物かを確かめる方法は[アップデートとダウンロードの確認](Updates-and-verifying-downloads.md)にあります。

## Windows

1. インストーラーを実行します。コマンドラインツール `caruspex_cli` を検索パスに追加することもできます。Microsoft の WebView2 ランタイムは、ない場合にだけインストールします。
2. SmartScreen が不明なアプリだと表示したら、**詳細情報** をクリックし、**実行** を押します。

リリースページにはポータブル版の zip もあります。展開して `caruspex.exe` を起動してください。

USB アダプターには、中のチップ用のドライバーが必要です。たいていは Windows が自分で見つけます。COM ポートが出てこないときは[トラブルシューティング](Troubleshooting.md#no-port-appears)をご覧ください。

## macOS

1. ディスクイメージを開き、Caruspex を **アプリケーション** にドラッグします。
2. 初回の起動は拒否されます。**システム設定**の **プライバシーとセキュリティ** を開き、下の方の **このまま開く** をクリックしてください。必要なのは一度だけです。

## Linux

AppImage は実行可能にする必要があります。そうすれば起動でき、以後は自分で更新します。

```bash
chmod +x Caruspex-linux-x86_64.AppImage
./Caruspex-linux-x86_64.AppImage
```

.deb パッケージは `apt` でインストールします。

```bash
sudo apt install ./Caruspex-linux-amd64.deb
```

シリアルアダプターは `dialout` グループに属します。一度だけ自分を追加し、ログアウトしてから再度ログインしてください。

```bash
sudo usermod -aG dialout $USER
```

## Android

APK を開き、ブラウザーに不明なアプリのインストールを一度だけ許可します。アプリが Play ストアから来ていないため、Android が確認してきます。スマートフォンでできることとできないことは[スマートフォンとタブレット](Phones-and-tablets.md)にあります。

## iPhone と iPad

アプリは存在し、Apple の TestFlight でテスト中です。**まだ App Store にはない**ので、一般向けのダウンロードはありません。何ができて何ができないかは[スマートフォンとタブレット](Phones-and-tablets.md#iphone-and-ipad)をご覧ください。

## コマンドラインツールだけ

`caruspex_cli` は Windows インストーラーに同梱され、Windows、Linux、macOS 向けの単体アーカイブもリリースページにあります。[コマンドライン](Command-line.md)を参照してください。

## Caruspex の削除

1. データも消したい場合は、先に[設定](Settings.md)の **すべてのデータを削除** を押してください。
2. Windows：**設定**の **アプリ**。macOS：Caruspex を **アプリケーション** から取り除きます。Linux：AppImage を削除するか、`sudo apt remove caruspex` を実行します。スマートフォン：アプリを削除すると、データも一緒に消えます。

自分で保存したレポートや記録は、保存した場所に残ります。

## 動作中に必要なもの

待機時は、全プロセス合わせて約 220 から 330 MB のメモリを使います。その大半は、画面を描くシステムの Web ビューです。プログラム本体は 10 MB 未満で、プロセッサーはほぼ使いません。測定方法は [docs/performance.md](../performance.md) にあります。
