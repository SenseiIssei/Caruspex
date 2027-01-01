<!-- en: b0cf326a -->
# 更新与验证下载

## 应用内更新

Caruspex 会**询问一次**是否可以检查更新。只有回答“是”之后，它才会向 GitHub 询问最新版本，启动时询问一次，运行期间每六小时一次。不会附带任何关于你或你车的信息。你可以随时在[设置](Settings.md#window-and-language)中改变主意。

有新版本时标题栏会亮起一个按钮，绝不打断你。

| 安装包 | 如何更新 |
|---|---|
| Windows、AppImage、macOS | 在应用里点一下，或开启后自动更新 |
| .deb | 应用提示有新版本，并打开发布页面 |
| Android | 应用会提示有新版本，浏览器会下载 APK，打开即可安装 |
| iPhone 测试版 | 应用会提示并打开 TestFlight |

只有当更新的签名与**内置于应用的两个公钥之一**匹配时才会安装：发布密钥，或者一个离线保存、以防前者丢失的备份密钥。你自己构建的版本从不检查更新。

只有最新版本会得到修复。旧版本没有单独的修复。

## 手动验证下载

每个发布版本在安装包旁边附带这些文件：

| 文件 | 是什么 |
|---|---|
| `SHA256SUMS` | 每个文件的校验和 |
| `Caruspex-<version>-provenance.sigstore.json` | GitHub 签名的文件构建记录；APK 有自己单独的一份，带 `-provenance-android` |
| `Caruspex-<version>-sbom-<platform>.cdx.json` | 软件物料清单：每个库及其版本 |
| `*.sig` | 更新器核对的签名 |

### 校验和

在 Linux 上，把文件放在同一个文件夹里：

```bash
sha256sum --ignore-missing -c SHA256SUMS
```

在 Windows 和 macOS 上，把结果与 `SHA256SUMS` 中对应的行比较：

```powershell
Get-FileHash Caruspex-<version>-windows-x64-setup.exe
```

```bash
shasum -a 256 Caruspex-<version>-macos.dmg
```

### 文件是在哪里构建的

用 [GitHub CLI](https://cli.github.com/) 可以验证某个文件是由本仓库的发布工作流构建的：

```bash
gh attestation verify Caruspex-<version>-windows-x64-setup.exe --repo SenseiIssei/Caruspex
```

### Android 证书

该应用的每个版本都用同一个密钥签名。`apksigner verify --print-certs <file>.apk` 必须显示证书的以下 SHA-256 值：

```
f7774789aeefa7ee8c827cbb050f4111583653a527d667c339ed7f4df0579570
```

如何用 `minisign` 验证更新签名以及如何离线验证，见 [SECURITY.md](../../SECURITY.md#checking-a-download)。
