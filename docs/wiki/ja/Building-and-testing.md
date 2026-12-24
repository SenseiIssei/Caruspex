<!-- en: 210e3d1b -->
# ビルドとテスト

完全なガイドは [CONTRIBUTING.md](../../CONTRIBUTING.md) です。このページは最初の一歩です。

## 必要なもの

- Rust {{rust}} 以降と `rustfmt`、`clippy`
- Node 26 と npm
- ツール用の Python 3.12（標準ライブラリのみ）。Windows では `python` の代わりに `py -I` と書きます
- Linux：`sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config`
- Windows：WebView2 ランタイム（Windows 10 と 11 には入っています）

## 最初のビルド

```bash
git clone https://github.com/SenseiIssei/Caruspex.git
cd Caruspex
npm --prefix app ci
npm --prefix app run build
cargo run -p caruspex-app -- --demo
```

画面はアプリに組み込まれるため、最初の `cargo` コマンドの前と、`app/src` を変更したあとにビルドしてください。

## 作業中

| コマンド | できること |
|---|---|
| `npm --prefix app run dev:app` | ライブリロード付きのアプリ |
| `npm --prefix app run dev` | ブラウザーで画面だけ、`http://localhost:5287/?demo` |
| `cargo run -p caruspex-cli -- read --demo` | デモカーを使うコマンドラインツール |
| `python tools/mock_elm327.py --can` | `127.0.0.1:35000` のシミュレーションアダプター |

テストには専用のガレージを使い、自分のものを汚さないようにしてください。`CARUSPEX_GARAGE` にファイルを、または `CARUSPEX_PROFILE_DIR` にフォルダーを指定します。

## テスト

どのテストも車やアダプターを必要としません。

```bash
cargo test --workspace
npm --prefix app test
```

pull request が通る必要のあるものはすべて、1 つのコマンドで、オフラインで実行できます。

```bash
bash tools/check_all.sh
```

失敗があっても続行し、最後にすべて一覧にします。CI は Windows、Linux、macOS で同じことを実行し、パッケージをビルドします。

## pull request

1. 修正か機能を 1 つ、`main` に向けて。
2. 何を、なぜ変えたか、どうテストしたか（デモカー、記録、実車）を書きます。
3. [コードスタイルと安全ルール](Code-style-and-safety-rules.md)に従ってください。
4. あなたの貢献は MIT ライセンスで公開されます。
