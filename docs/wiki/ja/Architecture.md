<!-- en: 07b6c315 -->
# アーキテクチャ

Caruspex は Rust の Cargo ワークスペース 1 つと、その上の Tauri アプリでできています。画面はシステムの Web ビュー上の React と TypeScript です。全体図は [docs/ARCHITECTURE.md](../ARCHITECTURE.md) にあり、ここでは概要を説明します。

```mermaid
flowchart LR
  page["Page<br/>app/src"] -- command --> tauri["Tauri command"]
  tauri -- job --> worker["Worker thread"]
  worker --> protocol["Protocol"]
  protocol --> transport["Transport"]
  transport --> adapter["Adapter"]
  adapter --> car["Car"]
  worker -- events --> page
```

## 考え方

- **接続は 1 つのスレッドが持ちます。** ワーカーがジョブを順番に処理します。画面は車を待ちません。
- **すべては ELM327 のように見えます。** LAN ケーブル、CAN インターフェース、デモカー、記録は、どれも ELM327 のように応答するもので終わります。上のプロトコルは、下が何かを気にしません。
- **車は不要です。** デモカーと記録は普通の Transport なので、すべてのテストがハードウェアなしで動きます。

## クレート

| クレート | 内容 |
|---|---|
| `caruspex-link` | アダプターへの接続方法：シリアル、TCP、Bluetooth、K-line、ELM327 ドライバー |
| `caruspex-net` | ENET、DoIP、独自のトランスポートプロトコルを持つ生の CAN インターフェース |
| `caruspex-j2534` | J2534 ドライバーと 32 ビット版用のヘルパー |
| `caruspex-protocols` | OBD-II、UDS、KWP1281、KWP2000、TP 2.0、BMW K-line、J1939 |
| `caruspex-data` | 故障コード、PID、コントロールユニットのアドレス |
| `caruspex-vehicles` | VIN、車両カタログ、コネクター、寸法、リコール |
| `caruspex-record` | 記録、再生、メーカー固有値のパック、問題報告 |
| `caruspex-analysis`, `caruspex-advice` | 状態チェック、中古車チェック、バッテリーテスト、対処の提案 |
| `caruspex-demo` | デモカーとトラック |
| `caruspex-tune` | 車への接続手段を持たないチューニングシミュレーター |
| `caruspex-pdf` | 小さな PDF ライター |
| `caruspex-i18n` | 19 言語 |
| `caruspex-cli`, `caruspex-dtc`, `caruspex-web` | コマンドラインツール、コード検索、ブラウザー版 |
| `app/src-tauri` | アプリ本体：ウィンドウ、ワーカー、設定、ガレージ、アップデーター |

Rust コードの規約は [crates/README.md](../../crates/README.md) にあります。

## 1 回のクリックを追う

「故障メモリーを読み取る」は `FaultsPage.tsx` から `commands.rs` のコマンド `read_faults` を通ってジョブとしてワーカーへ渡り、そこから `caruspex_protocols::Obd2` と ELM327 ドライバーを経てアダプターに届きます。応答はイベント `faults` として返ります。すべてのコマンドとイベントは `app/src/api/contract.ts` で宣言しています。普通のブラウザーでは、シミュレーションしたバックエンドが Rust の代わりになります。

## 小さく、速く

測定値、ベンチマーク、監視テストは [docs/performance.md](../performance.md) にあります。
