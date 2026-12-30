# インストール

すべてのリリースは [GitHub のリリースページ](https://github.com/SenseiIssei/Caruspex/releases/latest)にあります。パッケージにはまだ署名がないため、Windows と macOS では初回起動の前に一度だけ確認が表示されます。

中国本土からは、GitHub に接続できないことがあります。ダウンロードが途中で切れたら、時間をおくか、別のネットワークで試してください。公式の配布場所はほかにありません。

## Windows 10 と 11

| ファイル | 内容 |
|---|---|
| `Caruspex-<version>-windows-x64-setup.exe` | インストーラー。管理者権限は不要で、コマンドラインツール `caruspex_cli` を検索パスに追加でき、WebView2 ランタイムは足りない場合にだけインストールします。 |
| `Caruspex-<version>-windows-x64.zip` | ポータブル版。展開して `caruspex.exe` を起動します。 |

初回起動時に Windows SmartScreen が「認識されないアプリ」と表示することがあります。その場合は「詳細情報」をクリックし、次に「実行」をクリックしてください。

USB アダプターには、その USB チップ用のドライバーが必要です。Windows 10 と 11 では、たいてい自動で見つかります。見つからない場合は [USB 接続の ELM327](elm327-usb.md) を参照してください。

## macOS 13 以降 (Apple Silicon)

`Caruspex-<version>-macos.dmg` をダウンロードして開き、Caruspex を「アプリケーション」にドラッグします。アプリはまだ Apple の公証を受けていないため、macOS は最初の起動を拒否します。そのあと、システム設定の「プライバシーとセキュリティ」を開き、下のほうにある「このまま開く」をクリックしてください。必要なのは一度だけです。

## Linux (x86_64)

| ファイル | 内容 |
|---|---|
| `Caruspex-<version>-linux-x86_64.AppImage` | ほぼすべてのディストリビューションで動きます。`chmod +x` で実行可能にして起動します。アップデートもアプリ自身が行います。 |
| `Caruspex-<version>-linux-amd64.deb` | Debian と Ubuntu 向け: `sudo apt install ./Caruspex-<version>-linux-amd64.deb` |

`sudo` なしでシリアルアダプターを使うには、一度だけ自分を `dialout` グループに追加し、ログアウトしてからログインし直します。

```
sudo usermod -aG dialout $USER
```

## Android 7 以降

`Caruspex-<version>-android-arm64.apk` は、64 ビット ARM プロセッサーのスマートフォンとタブレット用です。ほとんどの機種が当てはまります。ファイルを開き、ブラウザーに不明なアプリのインストールを一度だけ許可します。Play ストアのアプリではないため、Android が確認を求めます。

## iPhone と iPad

iPhone アプリは [TestFlight](iphone.md) でテスト中で、App Store にはまだありません。

## コマンドラインツールだけ

スクリプトやサーバー向けに、画面のない `caruspex_cli` を Windows、Linux、macOS 用に用意しています。`caruspex_cli help` でコマンドの一覧が出ます。

`caruspex_cli report` は、アプリなしで診断レポートを PDF ファイルに書き出します。ほかのコマンドと同じすべての接続方法が使えます (`--demo`、`--port`、`--tcp`、`--enet`、`--can`、`--replay`)。

```
caruspex_cli report --demo report.pdf
caruspex_cli report --port COM5 --lang de report.pdf
```

レポートの言語はドイツ語、英語、スペイン語、フランス語、ポルトガル語、イタリア語、オランダ語、インドネシア語から選べます (`--lang`)。日本語を含むほかの言語では英語で出力されます。どの PDF ビューアーにも内蔵されているフォントに、その文字がないためです。

`caruspex_cli log` はライブデータを CSV で書き出します。1 秒に 1 行、または `--every` で指定した間隔です。各行はすぐに保存されるので、Ctrl+C で止めても何も失われません。ファイル名を付けないと、ほかのプログラム向けに標準出力へ書き出します。

```
caruspex_cli log --port COM5 drive.csv
caruspex_cli log --demo --pids 0C,0D,05 --every 500 --seconds 60
```

## アップデート

Caruspex は、インストールするたびに一度だけ、アップデートを確認してよいかを尋ねます。「はい」と答えたあとにだけ、新しいバージョンがあるかを GitHub に問い合わせます。それ以外の問い合わせはしません。新しいバージョンは、その署名がアプリに組み込まれた 2 つの鍵のどちらかと一致した場合にだけインストールされます。確認も自動インストールも、設定でいつでも変更できます。

## パッケージマネージャー

Homebrew、Flathub、Snap 用のパッケージを準備中です。公開されるまでは、上のファイルで Caruspex をインストールしてください。
