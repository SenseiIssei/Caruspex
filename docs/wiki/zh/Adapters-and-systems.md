<!-- en: 9e3b9051 -->
# 适配器与系统

## 哪个能在哪里用

| 适配器 | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| USB 接口的 ELM327 或 OBDLink | 是 | 是 | 是 | 是，需要 OTG 线 | 否 |
| 低功耗蓝牙（Bluetooth LE） | 是 | 是 | 是 | 是 | 是 |
| 经典蓝牙 | 是 | 是 | 仅当 macOS 提供串口时 | 是 | 否 |
| Wi-Fi | 是 | 是 | 是 | 是 | 是 |
| KKL 线（K-Line） | 是 | 是 | 是 | 仅读取，需 OTG 线 | 否 |
| K+DCAN 线（K-Line） | 是 | 是 | 是 | 否 | 否 |
| ENET 线（BMW、Mini），DoIP | 是 | 是 | 是 | 否 | 否 |
| 自带 Wi-Fi 的 ENET 适配器 | 是 | 是 | 是 | 是 | 是 |
| 通过 USB 的 SLCAN 和 GVRET | 是 | 是 | 是 | 否 | 否 |
| 通过 Wi-Fi 的 SLCAN 和 GVRET | 是 | 是 | 是 | 是 | 是 |
| candleLight 适配器（CANable、CANtact） | 是，无需驱动 | 作为 SocketCAN | 是，无需驱动 | 否 | 否 |
| SocketCAN | 否 | 是 | 否 | 否 | 否 |
| J2534 PassThru | 是 | 否 | 否 | 否 | 否 |
| OpenDIAG 适配器（USB 或低功耗蓝牙） | 是 | 是 | 是 | 是，使用 OTG 线 | 仅低功耗蓝牙 |
| PEAK PCAN、Kvaser，使用厂家驱动 | 是 | 作为 SocketCAN | 否 | 否 | 否 |

“是”表示 Caruspex 支持它。哪些真正在车上试过，见[已测试车辆](Tested-cars.md)。

## 各自能做什么

| 适配器 | 发动机（OBD-II） | 所有控制单元 | 老款大众集团车 | 速度 |
|---|---|---|---|---|
| ELM327 | 是 | 大约 2008 年起的大多数车 | 否 | 尚可 |
| OBDLink（STN 芯片） | 是 | 是，有些还能访问 Ford 和 GM 的车身网络 | 否 | 好 |
| KKL 线 | 否 | 大约 1990 到 2004 年的大众集团车 | 是 | 慢，和车本身一样 |
| ENET、DoIP | 是 | 是 | 否 | 很好 |
| CAN 接口 | 是 | 是，包括 VW TP 2.0 | 仅通过 J2534 | 很好 |

## 各类适配器的设置

网站上每一类都有单独一页，包括驱动、技巧和常见问题：

- [USB 版 ELM327](https://senseiissei.github.io/Caruspex/en/elm327-usb.html)、[蓝牙版](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html)、[Wi-Fi 版](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink 和 STN 芯片](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [KKL 线](https://senseiissei.github.io/Caruspex/en/kkl.html)、[K+DCAN 线](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html)、[DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html)、[SLCAN、GVRET 和 candleLight](https://senseiissei.github.io/Caruspex/en/slcan.html)、[SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html)、[PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html)、[Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## CAN 适配器先监听

SLCAN、GVRET 和 candleLight 适配器一开始只监听。Caruspex 采用它在总线上听到的比特率，在弄清比特率之前什么都不发送。卡车也是如此。

- 当总线没有任何动静时，自动搜索不发送任何内容，并会告诉你。之后，按钮 **以 500 kbit/s 连接** 会以几乎所有车辆使用的比特率向车辆发出询问。
- J2534、PCAN、Kvaser 和 SocketCAN 在这里做不到这一点。它们按你选择的比特率打开。

## WiCAN 和 WiCAN PRO

通过 Wi-Fi 时，WiCAN PRO 开箱即用：加入它的网络，Caruspex 里的地址保持原样即可。WiCAN 则需要把它自身设置中的协议设为 `elm327`。

两者的低功耗蓝牙在全新时都是关闭的，需要多做几步：

1. 在适配器的设置中打开蓝牙。WiCAN PRO 要求你自己设定一个六位数字的配对密码。
2. 在 WiCAN PRO 上，还要在那里添加 OBD 芯片与蓝牙之间的连接。
3. 连接时，你的设备会要求输入这六位数字。没有它们，适配器不会应答。WiCAN PRO 只在蓝牙打开或按下它的按钮后的五分钟内接受新设备。

在 iPhone 和电脑上，Caruspex 最多等待 30 秒来接收这几位数字。这些步骤来自[厂家的手册](https://docs.meatpi.com/)。我没有用真实的 WiCAN 试过。

## 已知限制

- **iPhone 上的 OBDLink MX+**：只有 TestFlight 版本可以使用，尚未用真实设备试过，见[手机和平板](Phones-and-tablets.md#iphone-and-ipad)。
- **iPhone 上的 OBDLink LX**：无法使用。它用的是经典蓝牙，Apple 只向获得许可的适配器开放。
- **K+DCAN**：只支持 K-Line 模式，不支持 D-CAN。
- **CAN FD**：仅通过 SocketCAN、J2534 和 candleLight。
- **candleLight、GVRET 以及通过 Wi-Fi 的 ENET**：只针对模拟设备试过，没有用真实设备试过。
- **Android 手机上的 KKL 线**：尚未在手机或车上试过，所以只读取。
- **J2534**：只用模拟驱动测试过，还没有用真实设备测试。
- **OBDLink**：有一个 OBDLink 通过了适配器测试。批量请求和额外网络还没有在车上得到确认。
- **同时运行多个程序**：一个适配器只能服务一个程序。请关闭其他诊断软件和手机应用。
