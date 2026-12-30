<!-- en: 080778ad -->
# 选择适配器

适配器是连接汽车诊断接口与你的电脑或手机的插头。哪一款合适，取决于你的**车**和你想用的**设备**。

## 简短回答

| 你的车 | 适合的适配器 |
|---|---|
| 几乎任何车：欧洲 2001 年起的汽油车和 2004 年起的柴油车，美国 1996 年起的车，[日本、中国和韩国](Vehicles-and-coverage.md#japan-china-and-korea)则再晚几年 | USB、蓝牙或 Wi-Fi 的 **ELM327** 适配器，或者 **OBDLink** |
| 大约 1990 到 2004 年的 VW、Audi、Seat 和 Skoda | **KKL 线**（VAG 409.1），最好带 FTDI 芯片：它能访问所有控制单元 |
| F 系列起的 BMW 和 Mini（大约 2008 年） | ELM327 适配器，想访问所有控制单元则用 **ENET 线** |
| BMW E 系列，经 K-Line 访问控制单元 | 处于 K-Line 档位的 **K+DCAN 线**，见[老款 VW 和 BMW](Older-VW-and-BMW-cars.md) |
| 卡车和客车 | 支持 SAE J1939 的适配器，或原始 CAN 接口 |

| 你的设备 | 能用什么 |
|---|---|
| Windows | 本页提到的全部 |
| Linux、macOS | 除 J2534 外的全部；在 macOS 上优先选 USB、Wi-Fi 或低功耗蓝牙 |
| Android | Wi-Fi、经典蓝牙、低功耗蓝牙，以及通过 OTG 线连接的 USB 适配器；KKL 线可通过 OTG 转接头连接，仅限读取（0.36 新增，尚未在实车上试过）；CAN 接口和 ENET 仅支持通过 Wi-Fi |
| iPhone、iPad | **只有低功耗蓝牙和 Wi-Fi** 适配器，也包括通过 Wi-Fi 的 CAN 接口和 ENET，以及 OBDLink MX+ |

完整表格见[适配器与系统](Adapters-and-systems.md)。

## ELM327：USB、蓝牙还是 Wi-Fi？

- **USB** 最可靠：不用配对，也没有无线干扰。笔记本电脑首选。
- **低功耗蓝牙（Bluetooth LE）** 不需要配对，也是 iPhone 唯一向所有应用开放的蓝牙。
- **经典蓝牙** 是大多数便宜插头用的方式。用 PIN 码配对一次即可，通常是 `1234` 或 `0000`。
- **Wi-Fi** 到处都能用，不需要驱动，但设备连在适配器的网络上时没有互联网。

## 当心仿制品

很多便宜适配器自称是 1.5 或 2.1 版，实际只认识老得多的版本的命令。对发动机来说往往够用了。如果出现奇怪现象，专业模式下的 **适配器** 页面可以测试你的适配器到底能做什么：它把适配器*声称的*和它*实际表现的*进行对比。Caruspex 从不向适配器写入任何内容。

<img src="../screenshot-adapter.png" alt="适配器测试，对比声称的版本和实际版本" width="700">

## 什么时候值得买 OBDLink

OBDLink 适配器带 STN 芯片，ELM327 会的它都会，还能做得更多。用它时 Caruspex 一次可以请求多达 24 项实时数据，而不是 6 项，部分型号还能访问 Ford（MS-CAN）和 General Motors（SW-CAN）的额外车身网络。

> 在 iPhone 上，TestFlight 版本可以使用 **OBDLink MX+**，但尚未用真实设备试过。**OBDLink LX 在 iPhone 上无法配合 Caruspex 使用**，因为它用的是经典蓝牙。OBDLink CX 用的是低功耗蓝牙。

## 哪些用不了

- 带自有固件的“HEX-USB”接口：它们不会透传 K-Line。
- K+DCAN 线的 D-CAN 模式。Caruspex 只使用这类线的 K-Line 模式。

下一步：[首次连接](First-connection.md)。
