<!-- en: bf9a6848 -->
# 手机和平板

手机应用和电脑版是同一个程序，只是布局适配了小屏幕。Android 版已经通过蓝牙读取过几辆真实车辆，见[已测试车辆](Tested-cars.md)。iPhone 版目前只通过低功耗蓝牙连接过**一辆真实车辆**。所以每一份报告都有帮助。

## Android

需要 64 位 ARM 设备上的 Android 8 或更新版本。安装方法见[安装](Installation.md#android)。

| 能用 | 不能用 |
|---|---|
| Wi-Fi、经典蓝牙、低功耗蓝牙 | 插在 USB 口上的 CAN 接口 |
| 通过 OTG 线的 USB 适配器（FTDI、CH340、CP210x、PL2303） | 网线（ENET、DoIP） |
| 通过 OTG 转接头的 KKL 线，仅限读取（0.36 新增，尚未在实车上试过） | BMW 用的 K+DCAN 线 |
| 自带 Wi-Fi 的 CAN 接口（SLCAN、GVRET）和 ENET 适配器 | 在后台测量，但有两个例外，见下文 |
| 演示车辆和录制文件 | |

- **权限**：Android 12 及更新版本会请求访问*附近设备*的权限。没有它就无法连接任何蓝牙适配器。如果你拒绝了，请在该应用的 Android 设置中允许。
- **位置信息**：在 Android 11 及更早版本上，只有当应用可以使用位置且定位已开启时，系统才会显示新的蓝牙设备。Caruspex 不会读取你在哪里。已经配对的适配器不需要它也能用。
- **Wi-Fi 适配器** 没有互联网。如果 Android 问是否保持连接，请选是。
- **在后台**：已启动的[行车电脑](Live-values.md#more-measuring-pages)和[标定](Garage-and-backup.md#calibration)在你切换到其他应用或关闭屏幕后会继续运行。一条静音通知会提示这一点。其他页面都会停止。设置里的**在后台继续运行**可以关掉这项功能。
- **文件**：录制文件和日志在应用自己的文档文件夹里。报告是 HTML 页面。
- **更新**：应用会提示有新版本，浏览器会下载 APK，打开即可安装。

通过 Wi-Fi 的 CAN 接口和 ENET 目前在 Android 和 iPhone 上都只针对模拟设备试过。

## iPhone 和 iPad

应用通过 [TestFlight](https://testflight.apple.com/join/R3R5avF2) 测试中，**还没有上架 App Store**。

| 能用 | 不能用 |
|---|---|
| 低功耗蓝牙适配器，例如 Vgate iCar Pro BLE、带 LE 的 vLinker、OBDLink CX、Veepeak BLE、Kingbolen Ediag Elite（这一款已在实车上确认） | 经典蓝牙：需要 PIN 码的便宜插头、**OBDLink LX** |
| Wi-Fi 适配器 | USB、KKL 和网线、有线的 CAN 接口 |
| 自带 Wi-Fi 的 CAN 接口（SLCAN、GVRET）和 ENET 适配器 | |
| 演示车辆和录制文件 | |
| OBDLink MX+，见下文 | |

- iOS 会各询问一次**蓝牙**和**本地网络**权限。需要哪个取决于适配器，两者都可能需要。
- **通过 Wi-Fi 的 ENET**：手动输入车辆的地址。在 iPhone 上，应用不允许在网络中搜索它。
- 不要在 iOS 设置里配对适配器。低功耗蓝牙适配器在应用内查找。OBDLink CX 和 [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) 会在连接时要求配对。
- 例外是 **OBDLink MX+**：先在 iPhone 设置的蓝牙中配对，然后在 Caruspex 里搜索。TestFlight 版本可以使用它，已有人在 iPhone 上用它读取过一辆 Ford F-150。分支版本和自己编译的版本不能使用它，需要自己向 OBDLink 申请。
- 文件在“文件”应用的“我的 iPhone”下的“Caruspex”中。

## 帮忙测试

有一份五分钟的测试清单，分别针对 [Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) 和 [iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes)。
