# iPhone 和 iPad 上的 Caruspex

应用免费，正在通过 Apple 的 TestFlight 测试，尚未上架 App Store。

[在 TestFlight 加入测试](https://testflight.apple.com/join/R3R5avF2)

## 如何安装

1. 安装 Apple 的免费应用 [TestFlight](https://apps.apple.com/app/testflight/id899247664)。Caruspex 需要 iOS 15 或更高版本。
2. 在同一台设备上打开[邀请链接](https://testflight.apple.com/join/R3R5avF2)，从那里安装 Caruspex。
3. 启动 Caruspex。内置的演示车无需适配器即可使用。

新版本通过 TestFlight 提供。每个测试版可使用 90 天。

## 哪些适配器可用

| 可用 | 不可用 |
|---|---|
| 低功耗蓝牙（Bluetooth LE），例如 Vgate iCar Pro BLE、OBDLink CX、Veepeak BLE | 经典蓝牙：带 PIN 码的廉价插头，OBDLink LX |
| Wi-Fi 适配器 | USB、KKL 和网络线缆 |
| OBDLink MX+，见下文 | |

iOS 会分别询问一次蓝牙和一次本地网络权限。Caruspex 需要哪一个取决于适配器。

不要在 iOS 设置中配对适配器，Caruspex 会自行找到它。只有 OBDLink CX 和 WiCAN 会要求配对。

例外是 **OBDLink MX+**：先在 iPhone 设置的蓝牙中配对，然后在 Caruspex 里搜索。TestFlight 版本可以使用它，已有人在 iPhone 上用它读取过一辆 Ford F-150。分支版本和自己编译的版本不能使用它，需要自己向 OBDLink 申请。

到目前为止，这款应用在 iPhone 上只连接过一辆真车，用的是低功耗蓝牙（Bluetooth LE）。一份[测试报告](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml)对大家都有帮助，出了问题也一样。
