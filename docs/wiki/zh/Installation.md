<!-- en: 93ca5945 -->
# 安装

所有版本都在[发布页面](https://github.com/SenseiIssei/Caruspex/releases/latest)上。下面的链接总是获取最新版。请只从那里下载 Caruspex：别处的副本可能被改动过。

| 系统 | 文件 | 备注 |
|---|---|---|
| Windows 10 和 11 | [安装程序](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) | 不需要管理员权限 |
| macOS 13 及更新版本，Apple Silicon | [磁盘映像](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) | 没有 Intel 版 |
| Linux x86_64 | [AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) | 几乎能在任何发行版上运行 |
| Debian、Ubuntu | [.deb 软件包](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) | |
| Android 8 及更新版本 | [APK](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) | 64 位 ARM，几乎所有手机都是 |
| iPhone、iPad | [TestFlight](https://testflight.apple.com/join/R3R5avF2) | 通过 TestFlight 测试中，未上架 App Store |

Windows 和 macOS 安装包**没有用付费证书签名**，所以系统在第一次启动前会询问一次。如何确认文件确实是官方原版，见[更新与验证下载](Updates-and-verifying-downloads.md)。

所有安装包都来自 GitHub，而在中国大陆并不总能访问 GitHub。如果下载中断，请稍后再试，或换一个网络。其他任何地方都没有官方副本。如果文件是别人给你的，请先验证再打开。

## Windows

1. 运行安装程序。它还可以把命令行工具 `caruspex_cli` 加到搜索路径，并且只在缺少时才安装 Microsoft 的 WebView2 运行时。
2. 如果 SmartScreen 提示该应用未知，点击 **更多信息**，再点 **仍要运行**。

发布页面上还有一个便携版 zip：解压后启动 `caruspex.exe`。

USB 适配器需要其内部芯片的驱动。Windows 通常会自动找到。如果没有出现 COM 端口，见[故障排查](Troubleshooting.md#no-port-appears)。

## macOS

1. 打开磁盘映像，把 Caruspex 拖到 **应用程序**。
2. 第一次启动会被拒绝。打开 **系统设置**、**隐私与安全性**，在底部点击 **仍要打开**。只需做一次。

## Linux

AppImage 需要先设为可执行，之后即可启动，以后会自行更新：

```bash
chmod +x Caruspex-linux-x86_64.AppImage
./Caruspex-linux-x86_64.AppImage
```

.deb 软件包用 `apt` 安装：

```bash
sudo apt install ./Caruspex-linux-amd64.deb
```

使用串口适配器需要属于 `dialout` 组。把自己加进去（只需一次），然后注销再重新登录：

```bash
sudo usermod -aG dialout $USER
```

## Android

打开 APK，并允许你的浏览器安装未知应用（只需一次）。Android 会询问，是因为该应用不是来自 Play Store。手机上哪些能用、哪些不能用，见[手机和平板](Phones-and-tablets.md)。

## iPhone 和 iPad

应用已经做好，正通过 Apple 的 [TestFlight](https://testflight.apple.com/join/R3R5avF2) 测试。它**还没有上架 App Store**。它能做什么、不能做什么，见[手机和平板](Phones-and-tablets.md#iphone-and-ipad)。

## 只要命令行工具

`caruspex_cli` 随 Windows 安装程序提供，在发布页面上也有面向 Windows、Linux 和 macOS 的独立压缩包。见[命令行](Command-line.md)。

## 卸载 Caruspex

1. 如果连数据也想删掉，请先在[设置](Settings.md)里按 **删除所有数据**。
2. Windows：**设置**、**应用**。macOS：把 Caruspex 从 **应用程序** 中拖出。Linux：删除 AppImage，或运行 `sudo apt remove caruspex`。手机：删除应用，数据会一起删除。

你自己保存的报告和录制文件仍留在你保存的位置。

## 运行时需要多少资源

空闲时，所有进程合计约占 220 到 330 MB 内存，其中大部分是系统用来绘制界面的 web view。程序本身占用不到 10 MB，处理器基本空闲。测量方法见 [docs/performance.md](../performance.md)。
