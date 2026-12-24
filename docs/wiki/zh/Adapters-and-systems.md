<!-- en: 46830762 -->
# 适配器与系统

## 哪个能在哪里用

| 适配器 | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| USB 接口的 ELM327 或 OBDLink | 是 | 是 | 是 | 是，需要 OTG 线 | 否 |
| 低功耗蓝牙 (Bluetooth LE) | 是 | 是 | 是 | 是 | 是 |
| 经典蓝牙 | 是 | 是 | 仅当 macOS 提供串口时 | 是 | 否 |
| WLAN | 是 | 是 | 是 | 是 | 是 |
| KKL 和 K+DCAN 线 (K 线) | 是 | 是 | 是 | 否 | 否 |
| ENET 线 (BMW、Mini)，DoIP | 是 | 是 | 是 | 否 | 否 |
| SLCAN 适配棒 | 是 | 是 | 是 | 否 | 否 |
| SocketCAN | 否 | 是 | 否 | 否 | 否 |
| J2534 PassThru | 是 | 否 | 否 | 否 | 否 |
| PEAK PCAN、Kvaser，使用厂家驱动 | 是 | 作为 SocketCAN | 否 | 否 | 否 |

“是”表示 Caruspex 支持它。哪些真正在车上试过，见[已测试车辆](Tested-cars.md)。

## 各自能做什么

| 适配器 | 发动机 (OBD-II) | 所有控制单元 | 老款大众集团车 | 速度 |
|---|---|---|---|---|
| ELM327 | 是 | 大约 2008 年起的大多数车 | 否 | 尚可 |
| OBDLink (STN 芯片) | 是 | 是，有些还能访问 Ford 和 GM 的车身网络 | 否 | 好 |
| KKL 线 | 否 | 大约 1990 到 2004 年的大众集团车 | 是 | 慢，和车本身一样 |
| ENET、DoIP | 是 | 是 | 否 | 很好 |
| CAN 接口 | 是 | 是，包括 VW TP 2.0 | 仅通过 J2534 | 很好 |

## 各类适配器的设置

网站上每一类都有单独一页，包括驱动、技巧和常见问题：

- [USB 版 ELM327](https://senseiissei.github.io/Caruspex/en/elm327-usb.html)、[蓝牙版](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html)、[WLAN 版](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink 和 STN 芯片](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [KKL 线](https://senseiissei.github.io/Caruspex/en/kkl.html)、[K+DCAN 线](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html)、[DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html)、[SLCAN](https://senseiissei.github.io/Caruspex/en/slcan.html)、[SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html)、[PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html)、[Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## 已知限制

- **iPhone 上的 OBDLink MX+ 和 LX**：无法使用。它们用的是经典蓝牙，Apple 只向获得许可的厂商开放。
- **K+DCAN**：只支持 K 线模式，不支持 D-CAN。
- **CAN FD**：仅通过 SocketCAN 和 J2534。
- **J2534**：只用模拟驱动测试过，还没有用真实设备测试。
- **OBDLink**：有一个通过了适配器测试。批量请求和额外网络还没有在车上得到确认。
- **同时运行多个程序**：一个适配器只能服务一个程序。请关闭其他诊断软件和手机应用。
