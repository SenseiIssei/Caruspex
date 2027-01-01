<!-- en: b0cf326a -->
# アップデートとダウンロードの確認

## アプリのアップデート

Caruspex は、アップデートを確認してよいかを **一度だけ** 尋ねます。「はい」と答えた場合だけ、起動時と実行中の 6 時間ごとに、GitHub に最新バージョンを問い合わせます。あなたや車の情報は何も送りません。いつでも[設定](Settings.md#window-and-language)で変更できます。

新しいバージョンがあると、タイトルバーのボタンが光ります。作業の邪魔をすることはありません。

| パッケージ | 更新方法 |
|---|---|
| Windows、AppImage、macOS | アプリで 1 クリック。設定すれば自動で更新 |
| .deb | 新しいバージョンがあると、アプリが知らせてリリースページを開きます |
| Android | 新しいバージョンがあるとアプリが知らせ、ブラウザーが APK をダウンロードします。開くとインストールできます |
| iPhone のテスト版 | アプリが知らせて TestFlight を開きます |

アップデートは、**アプリに組み込まれた 2 つの公開鍵** のどちらかと署名が一致する場合にだけインストールされます。リリース用の鍵と、それを失ったときのためにオフラインで保管している予備の鍵です。自分でビルドしたものは、アップデートを確認しません。

修正が入るのは最新のリリースだけです。古いバージョン向けに個別の修正を出すことはありません。

## ダウンロードを手動で確認する

すべてのリリースには、パッケージと一緒に次のファイルがあります。

| ファイル | 内容 |
|---|---|
| `SHA256SUMS` | 全ファイルのチェックサム |
| `Caruspex-<version>-provenance.sigstore.json` | ファイルがどのようにビルドされたかを示す、GitHub の署名付き記録。APK には `-provenance-android` の専用のものがあります |
| `Caruspex-<version>-sbom-<platform>.cdx.json` | ソフトウェア部品表: 全ライブラリとそのバージョン |
| `*.sig` | アップデーターが確認する署名 |

### チェックサム

Linux では、ファイルを 1 つのフォルダーに置いて実行します。

```bash
sha256sum --ignore-missing -c SHA256SUMS
```

Windows と macOS では、結果を `SHA256SUMS` の行と比べます。

```powershell
Get-FileHash Caruspex-<version>-windows-x64-setup.exe
```

```bash
shasum -a 256 Caruspex-<version>-macos.dmg
```

### どこでビルドされたか

[GitHub CLI](https://cli.github.com/) を使うと、ファイルがこのリポジトリのリリースワークフローでビルドされたことを確認できます。

```bash
gh attestation verify Caruspex-<version>-windows-x64-setup.exe --repo SenseiIssei/Caruspex
```

### Android の証明書

アプリの全バージョンは同じ鍵で署名します。`apksigner verify --print-certs <file>.apk` の結果に、証明書の次の SHA-256 が表示されるはずです。

```
f7774789aeefa7ee8c827cbb050f4111583653a527d667c339ed7f4df0579570
```

`minisign` でアップデートの署名を確認する方法と、オフラインでの検証方法は [SECURITY.md](../../SECURITY.md#checking-a-download) にあります。
