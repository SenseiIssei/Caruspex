# 安装

每个版本都在 [GitHub 上的发布页面](https://github.com/SenseiIssei/Caruspex/releases/latest)。安装包目前还没有签名，所以 Windows 和 macOS 会在首次启动前询问一次。

在中国大陆并不总能访问 GitHub。如果下载中断，请稍后再试，或换一个网络。其他任何地方都没有官方副本。

## Windows 10 和 11

| 文件 | 说明 |
|---|---|
| `Caruspex-<version>-windows-x64-setup.exe` | 安装程序。无需管理员权限，可将命令行工具 `caruspex_cli` 加入搜索路径。如果系统缺少 WebView2 运行时，安装程序会自动补装。 |
| `Caruspex-<version>-windows-x64.zip` | 便携版：解压后启动 `caruspex.exe`。 |

首次启动时，Windows SmartScreen 可能会提示这是未知应用：点击“更多信息”，再点“仍要运行”。

USB 适配器需要对应其 USB 芯片的驱动。Windows 10 和 11 通常会自己找到；如果没有，请看[通过 USB 连接 ELM327](elm327-usb.md)。

## macOS 13 及更新版本（Apple Silicon）

下载 `Caruspex-<version>-macos.dmg`，打开后把 Caruspex 拖到“应用程序”中。这个应用还没有经过公证，所以 macOS 会拒绝第一次启动。此时打开系统设置、隐私与安全性，在底部点“仍要打开”。只需要做一次。

## Linux（x86_64）

| 文件 | 说明 |
|---|---|
| `Caruspex-<version>-linux-x86_64.AppImage` | 几乎在所有发行版上都能运行：用 `chmod +x` 设为可执行后启动。它还会自己更新。 |
| `Caruspex-<version>-linux-amd64.deb` | 适用于 Debian 和 Ubuntu：`sudo apt install ./Caruspex-<version>-linux-amd64.deb` |

要在不用 `sudo` 的情况下使用串口适配器，请把自己加入 `dialout` 组（只需一次），然后注销并重新登录：

```
sudo usermod -aG dialout $USER
```

## Android 8 及更新版本

`Caruspex-<version>-android-arm64.apk`：适用于采用 64 位 ARM 处理器的手机和平板，几乎所有设备都是。打开文件，并允许浏览器安装未知应用（只需一次）。Android 会询问，因为该应用不是来自 Play 商店。

## iPhone 和 iPad

iPhone 应用正在通过 [TestFlight](iphone.md) 测试，尚未上架 App Store。

## 只用命令行工具

用于脚本和服务器的 `caruspex_cli` 不带界面，适用于 Windows、Linux 和 macOS。`caruspex_cli help` 会列出所有命令。

`caruspex_cli report` 把诊断报告写成 PDF 文件，不需要应用程序，并支持其他命令能用的所有连接方式（`--demo`、`--port`、`--tcp`、`--enet`、`--can`、`--replay`）：

```
caruspex_cli report --demo report.pdf
caruspex_cli report --port COM5 --lang de report.pdf
```

报告可以是德语、英语、西班牙语、法语、葡萄牙语、意大利语、荷兰语和印尼语（`--lang`）。其他语言（包括中文）会输出为英语，因为每个 PDF 阅读器内置的字体里没有这些语言的文字。

`caruspex_cli log` 把实时数据写成 CSV，每秒一行，或按 `--every` 指定的间隔。每一行都会立即保存，因此用 Ctrl+C 停止时不会丢失任何内容。不给文件名时，各行会写到标准输出，供其他程序使用：

```
caruspex_cli log --port COM5 drive.csv
caruspex_cli log --demo --pids 0C,0D,05 --every 500 --seconds 60
```

## 更新

每次安装后，Caruspex 会问一次是否要检查更新。只有回答“是”之后，它才会向 GitHub 询问是否有新版本，除此之外什么都不问。只有当新版本的签名与应用内置的两个密钥之一相符时才会安装。检查和自动安装都可以随时在设置中更改。

## 软件包管理器

Homebrew、Flathub 和 Snap 的软件包正在准备中。在它们发布之前，请用上面的文件安装 Caruspex。
