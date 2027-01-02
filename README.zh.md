# Caruspex

<!-- languages -->
[English](README.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Türkçe](README.tr.md) · [العربية](README.ar.md) · **中文** · [日本語](README.ja.md) · [한국어](README.ko.md) · [हिन्दी](README.hi.md) · [Bahasa Indonesia](README.id.md)
<!-- /languages -->

[![Build](https://github.com/SenseiIssei/Caruspex/actions/workflows/build.yml/badge.svg)](https://github.com/SenseiIssei/Caruspex/actions/workflows/build.yml)
![Rust](https://img.shields.io/badge/Rust-2024-orange)
![Tauri 2](https://img.shields.io/badge/Tauri-2-24c8db)
![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux%20%7C%20macOS%20%7C%20Android-lightgrey)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)

免费的开源车辆诊断软件，适用于所有汽车品牌，可在 Windows、Linux、macOS 和 Android 上运行。插上便宜的 ELM327 或其他常见适配器，就能读取和清除故障码、查看实时数据、
检查排放就绪状态和蓄电池，并用通俗的话告诉你故障码是什么意思、这辆车还能不能安全行驶。除了标准 OBD-II，Caruspex 还能通过 UDS 与每个控制单元通信，通过 ENET 与宝马通信，
通过 DoIP 与较新的车通信，能监听特斯拉的 CAN 总线，读取电动车电池的健康状态，并通过 KKL K-Line 线缆逐字节地与大众/奥迪的控制单元通信。

![带实时仪表的总览](docs/screenshot-overview.png)

<!-- start -->
## 三步开始

**1. 用于诊断接口的适配器**

| 你的车 | 适用的适配器 |
|---|---|
| 几乎所有汽车：汽油车 2001 年起，柴油车 2004 年起，美国 1996 年起 | USB、蓝牙或 Wi-Fi 的 [ELM327 适配器](https://senseiissei.github.io/Caruspex/zh/elm327-bluetooth.html)，或 [OBDLink](https://senseiissei.github.io/Caruspex/zh/obdlink-stn.html) |
| 约 1990 至 2004 年的大众、奥迪、西雅特和斯柯达 | [KKL 线](https://senseiissei.github.io/Caruspex/zh/kkl.html)（VAG 409.1），最好带 FTDI 芯片：可访问所有控制单元 |
| F 系列起的宝马和 Mini | ELM327 适配器，或 [ENET 线](https://senseiissei.github.io/Caruspex/zh/enet.html) |

还没有适配器？内置的演示车辆无需适配器即可展示全部功能。其他线缆见[适配器和接口](https://senseiissei.github.io/Caruspex/zh/interfaces.html)。

**2. 下载，免费且无需账号**

[Windows](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) · [macOS (Apple Silicon)](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) · [Linux AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) · [Debian, Ubuntu](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) · [Android](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) · [iPhone, iPad (TestFlight)](https://testflight.apple.com/join/R3R5avF2) · [全部文件](https://github.com/SenseiIssei/Caruspex/releases/latest)

安装包还没有签名，所以系统会询问一次。Windows：“更多信息”，然后“仍要运行”。macOS：第一次尝试打开后，进入系统设置、隐私与安全性，点“仍要打开”。Android：打开文件，并允许浏览器安装未知应用（只需一次）。Android 会询问，因为该应用不是来自 Play 商店。

**3. 插上适配器，打开点火开关，点“查找适配器”**

Caruspex 会列出找到的设备，点一下即可连接。它只读取；清除故障码或驱动部件之前一定会先问你。iPhone 应用正在通过 [TestFlight](https://testflight.apple.com/join/R3R5avF2) 测试，尚未上架 App Store。目前只在少数真实车辆上试过，所以一份[测试报告](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml)对大家都有帮助。
<!-- /start -->

<!-- docs -->
**文档：** [安装、入门、每种适配器和接口、隐私、常见问题](https://senseiissei.github.io/Caruspex/zh/index.html)，提供全部 18 种语言。

**Wiki：** [应用的每个页面、所有适配器、命令行以及 Caruspex 的构建方式](https://github.com/SenseiIssei/Caruspex/wiki/Home-zh)。

**无需安装：** [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html?lang=zh) 在 Chrome 或 Edge 中读取和清除故障码（原型），[故障码数据库](https://senseiissei.github.io/Caruspex/zh/dtc/index.html) 解释了 3400 多个通用故障码，每个都有单独的页面。
<!-- /docs -->

<!-- contrib -->
**参与贡献：** 欢迎提交代码、翻译和测试报告，见 [CONTRIBUTING.md](CONTRIBUTING.md)（英文）。提问、想法和用车体验请到 [Discussions](https://github.com/SenseiIssei/Caruspex/discussions)。
<!-- /contrib -->

<!-- ask -->
**有疑问或遇到问题？** 写邮件到 [dev@senseiissei.dev](mailto:dev@senseiissei.dev)，或者在 [GitHub](https://github.com/SenseiIssei/Caruspex/issues/new/choose) 上留言，两种方式都可以。GitHub 上的内容所有人都能看到。如果不想公开车架号和其他私人数据，请不要写进去。
<!-- /ask -->

名字来自 *haruspex*，即古罗马通过动物内脏解读预兆的占卜师。Caruspex 读的是汽车的内脏。

应用支持 20 种语言，界面和每一条故障码文本都是如此：英语、德语、西班牙语、
法语、葡萄牙语、意大利语、荷兰语、波兰语、捷克语、俄语、乌克兰语、土耳其语、阿拉伯语和希伯来语（从右到左）、中文（简体和繁体）、
日语、韩语、印地语和印度尼西亚语。应用会跟随系统语言，也可以在设置中切换，
或者用 `--language fr` 之类的参数在单次运行时指定。翻译如何制作和检查，请看
[translations/TRANSLATING.md](translations/TRANSLATING.md)。

## 功能

### 认得你的车
- 连接后，Caruspex 读取 VIN 并告诉你这是哪辆车：品牌、车型、代次、年款。
- 目录收录 583 个品牌、超过 8,800 款车型（每一代单独计数），从 1980 年到今天，包括已经不存在的品牌。
- 每一代车型都写明：用哪种诊断接口、在哪里、哪种协议，以及 OBD-II、KKL 线缆还是只有厂家自己的工具才能用。
- 可检查任意 VIN：厂家、国家、年款、校验位、车型代码。
- 车库用 VIN 认出每辆车，并保存它的检查历史和里程表读数。
- 长期保存部件测试（模式 06）的结果：车库会显示某个数值是否正在接近限值，远早于警告灯亮起。
- 按车辆保存对全部控制单元的扫描，并可比较其中两次：新增和消失的故障码、不同的软件、不同的控制单元。

![车辆](docs/screenshot-vehicles.png)

### 一键健康检查
- 读取故障存储器、就绪监测项和部件测试，然后用半分钟观察混合气、温度、氧传感器和充电电压。
- 0 到 100 的评分，每一个扣分点都用通俗的话解释，并给出下一步。
- 能通过排放检测吗？哪个监测项还没完成，以及该怎么开才能完成。
- 可生成 PDF 格式的检测报告，用于打印或交给修理厂。

![健康检查](docs/screenshot-health.png)

### 故障存储器
- 已存储、待定和永久性故障码；有多个控制单元时，每个故障码都会显示是谁报告的（发动机、变速箱）。
- 约 9,400 个标准故障码（P、C、B、U），外加大众集团、福特、通用、丰田、本田、日产、现代/起亚、斯巴鲁等的厂家故障码。P1 故障码按识别出的品牌的含义来读取。
- 每个故障码一个红绿灯，回答大家最先想问的问题：还能继续开吗？
- 常见原因、你可以自己检查的项目，以及大致的费用等级。
- 透视视图下的汽车会显示受影响的部件在哪里。
- 清除前有明确警告，清除后自动重新读取；可导出 CSV。
- 维修之后会询问最终是什么问题。答案会保存在这辆车下，你也可以选择分享。

![故障存储器](docs/screenshot-faults.png)

### 我现在该怎么办？
- 一个页面，把 Caruspex 发现的一切分成三档：立即停车、尽快去修理厂、可以再等等。
- 每一条都有一句通俗的原因说明、大致的费用范围，以及可在修理厂出示的备注（故障码、控制单元、部位、常见原因）。
- OBD 看不到发动机故障灯是否在闪烁、也看不到红色警告灯是否亮起：所以用两个勾选框来询问，灯在闪烁且伴有失火时，这一条会移到“立即停车”。

![我现在该怎么办](docs/screenshot-todo.png)

### 检查二手车
- 用于买车前的看车：车上的 VIN 与证件和车型目录是否一致，各控制单元的里程是否相符，故障是否在不久前被清除过（清除后的行驶距离和时间）？
- 就绪监测项、已存储的故障、健康检查，电动车还有电池状态。
- 一个红绿灯、可以问卖家的问题，以及用于购车的 PDF。

![检查二手车](docs/screenshot-used-car.png)

### 3D 透视视图
- 已连接的车辆以可旋转的玻璃模型呈现：发动机或电机、变速箱、油箱或高压电池、排气、散热器、12 V 蓄电池和 OBD 接口，按识别出的车辆的车身类型和驱动方式布置。
- 扫描发现的每个控制单元都位于通常的位置，并用各自的数据线相连（动力 CAN 和舒适 CAN）；Caruspex 读取时，小数据包会流向被询问的控制单元。
- 故障会点亮所在部位并把相关控制单元变红，实时数据显示在所属部件上，点“检查车辆”镜头会飞向每个发现。图层可以逐个关闭。
- 这是按车身类型和年代给出的典型尺寸，不是具体车型的复刻：厂家的设计数据和电路图并未公开。

![透视视图](docs/screenshot-xray.png)

![目录中的汽车和摩托车的透视视图](docs/xray-cars.png)

### 实时数据
- SAE J1979 的所有模式 01 数值，直到 PID C4：145 个 PID，300 多项读数，分组显示并可搜索。另有 15 个用于电动车电池的 PID，直到 PID D2：充电功率、单体电压和温度、能量、限值、认证能量和续航里程。
- 里程表、档位、机油温度、油耗、扭矩、增压、排气温度、颗粒捕集器、AdBlue、NOx 和混合动力电池，只要车辆会报告。
- 滚动图表和 CSV 记录。
- 每个数值的最小、平均和最大读数，以及你自己的警告限值：越过限值时每个页面都会显示提示，也可以加提示音。
- 读取数值期间，每 30 秒查询一次待定故障，出现新故障码立即提示，往往早于发动机故障灯亮起。默认关闭，需要你自己打开。

![实时数据](docs/screenshot-live.png)

### 测量
- 行车电脑：实时和平均油耗、费用、CO2、里程和温和的驾驶风格评分，没有自带行车电脑的车也能用。
- 对比行程：把两次保存的行程按转速、车速或负荷叠在一起，例如维修前后，明显的差异排在最前。
- 性能：根据车速信号测量 0 到 100 km/h、80 到 120、四分之一英里和制动距离（仅限封闭道路）。
- 蓄电池和发电机：静态电压、启动压降、带负载和不带负载的充电电压，分四步引导完成。

### 检查
- 用通俗的话说明就绪监测项、冻结帧、VIN。
- 也显示本次行驶的就绪状态（PID 41）：哪些自检已在本次行驶中完成、哪些仍在进行、哪些这次被车辆关闭（外面太冷、油箱太空），并与清除以来的状态并列显示。对每个未完成的检测，说明怎样行驶才能完成，需要冷启动的排在最前。
- 模式 06 部件监测，带数值和限值，以及每个气缸的失火次数。
- 来自模式 09 的 ECU 名称、标定 ID 和校验和，按控制单元分别显示。
- 原始 ELM327 终端。

### 适配器测试
- 是正品 ELM327 还是仿制品？它会询问各版本的命令，测量响应时间，并如实说明由此能得出什么结论。
- 能识别 OBDLink 和其他 STN 适配器。
- 绝不向适配器写入任何内容。

![适配器测试](docs/screenshot-adapter.png)

### 每种线缆，每条进入汽车的途径
Caruspex 会自己判断插的是什么、车辆用的是什么协议。

| 接口 | 示例 | 方式 |
|---|---|---|
| 通过 USB、蓝牙、低功耗蓝牙、Wi-Fi 的 ELM327 | 便宜的 ELM327、Vgate、vLinker、Veepeak | 串口、已配对或直连的 BLE、TCP |
| STN 芯片 | OBDLink SX、EX、MX+、CX | 与 ELM327 相同，计时更快 |
| SAE J2534 PassThru | Tactrix OpenPort 2.0、Mongoose、VCX Nano、Scanmatik、Godiag、J2534 模式下的 VAS 5054A | 厂家的 64 位驱动，带 ISO-TP 的 CAN 由 Caruspex 完成 |
| SLCAN / Lawicel | CANable、USBtin、CANUSB | 串口，由自动端口搜索找到；通过 Wi-Fi 提供该接口的板卡，在手机上也可用 |
| candleLight（Windows、macOS） | CANable、CANtact | 直接通过 USB，无需安装驱动 |
| GVRET | Macchina M2 和 A0、ESP32RET | 串口或 Wi-Fi，后者在手机上也可用 |
| SocketCAN（Linux） | PEAK PCAN-USB、Kvaser、带 candleLight 的 CANable、树莓派 CAN 扩展板 | can0 等 |
| KKL 线缆（VAG 409.1） | FTDI 或 CP2102 线缆 | K-Line、KWP1281 和 KWP2000 |
| ENET 线缆或 Wi-Fi 适配器 | F 系列起的宝马和 Mini | 以太网上的 HSFZ，或通过适配器自己的 Wi-Fi，在手机上也可用 |
| DoIP 线缆 | 2016 年前后起的许多车 | 以太网上的 ISO 13400 |

在其中任何一种上，相同的功能都能使用：OBD-II 和基于 UDS 的 OBD、通过 UDS 访问每个控制单元、宝马
寻址、监听广播数据（特斯拉）、录制和回放。

candleLight、GVRET 以及通过 Wi-Fi 的 CAN 和 ENET 目前只用模拟设备试过，还没有用真实设备试过。

![连接](docs/screenshot-connect.png)

### 通过 CAN 访问所有控制单元（UDS）
- 即使只有普通的 ELM327，Caruspex 也会逐个询问每个控制单元：发动机、变速箱、ABS、安全气囊、仪表盘、空调等，大多数 2008 年前后起的车都可以。
- 每个单元各自的故障存储器，带故障类型（短路、断路、不合理……）、零件号、软件和硬件版本。
- 有大众集团、宝马和 Mini、福特、马自达、通用、丰田、日产、现代/起亚、雷诺和 PSA 的地址表；其他品牌则扫描常用地址。
- F 系列起的宝马和 Mini 通过 6F1 使用宝马自己的扩展寻址，并可扫描全部 128 个诊断地址；故障码采用 ISTA 显示的宝马格式（例如 480A10）。
- 按单元清除，并有警告。

![所有控制单元](docs/screenshot-ecus.png)

### 通过 KKL 线缆诊断大众和奥迪（KWP1281 和 KWP2000）
- 节气门体匹配：在测量数据块 060 或 098 中进行真正的基本设定（仅限 KWP1281；KWP2000 和 TP 2.0 暂时关闭，因为没有记载可靠的安全方法）。
- 扫描每个控制单元，包括 ABS、安全气囊、仪表盘和舒适系统，并生成可打印的报告。
- 匹配通道，有意设计为只读；以及执行器测试（会真的驱动部件，确认后才会开始）。

### 厂家数值和自定义数值
- 电动车电池：健康状态、电量、带离散度的单体电压、温度，支持现代 Kona 和 Ioniq、起亚 e-Niro、雷诺 Zoe、日产 Leaf 以及特斯拉 Model 3 和 Y（通过监听 CAN 总线）；每个数值都有文档可查的来源。
- 来自 [OBDb](https://github.com/OBDb) 项目的约 640 款车型的厂家数值（电池、胎压、机油、里程等），会针对识别出的车辆自动提供；每个公式都用 OBDb 自己的解码器核对过。
- 加载你自己的数值，使用广泛的 Torque CSV 格式，并有完整的 Torque 公式求值器。

![电池与充电](docs/screenshot-battery.png)

### 录制和回放
- 把与车的一次会话记录到文件里，之后无需车辆就能回放，排查问题很方便。

### 没有车或适配器也能用
- 内置演示车辆：会行驶、会升温、存有几个故障，并且像真正的 ELM327 一样通过 CAN 通信。
- 所有故障码的离线词典，可按品牌筛选。

### 外观与手感
- 采用 Odysync 风格的全新界面：平静、深色、过渡流畅。
- 分步连接，并自动搜索所有端口；失败时会给出针对该连接类型的简短清单（驱动、配对、点火、比特率、仿制适配器），并附上 Caruspex 已查明的情况。
- 新手模式和专业模式：新手只看到日常页面，修理厂工具（KKL、匹配、原始命令、地址）在专业模式中出现。
- 20 种语言；设置立即生效。
- 自动更新：启动时向 GitHub 询问最新发布版本，仅此而已（不发送任何关于你或车辆的数据）。
  较新的版本从 GitHub 的发布页面下载，只有签名与应用内置的两个密钥之一相符才会安装，然后 Caruspex 重新启动；除非打开了“自动安装更新”，否则会先询问你。两者都可以在设置中关闭。

## 支持的车辆

任何带 OBD-II 或 EOBD 的车辆：在欧洲是 2001 年起的汽油车和 2004 年起的柴油车，在美国是 1996 年起。1990 年前后起的较老款大众、奥迪、西雅特和斯柯达可以通过 KKL 线缆使用。“车辆”页面会告诉你某辆车适合哪种方式。

| 年代 | 总线 | 示例 |
|---|---|---|
| 约 1995 年之前 | 厂家专用 | VAG 通过 2x2 插头用 KKL，其他车只有修理厂工具 |
| 1996 年至约 2003 年 | K-Line（ISO 9141-2、KWP2000） | 奥迪 A2、大众高尔夫 IV、丰田、雷诺 |
| 约 2004 年起 | CAN（ISO 15765-4） | 奥迪 A4 B7、大众高尔夫 V、较新的日系车 |
| 美国约 2005 年之前 | SAE J1850 PWM 和 VPW | 福特、雪佛兰 |
| 最新的车 | 基于 UDS 的 OBD（SAE J1979-2） | 美国自 2027 款起强制要求，部分较新的车已经采用；自动识别并转换 |
| F 系列起的宝马和 Mini | ENET（以太网上的 HSFZ）或带 6F1 寻址的 D-CAN | 每个控制单元 |
| 2016 年前后起的许多车 | 使用 DoIP 线缆的 DoIP（ISO 13400） | 以太网上的 OBD，自动发现 |
| 特斯拉 Model 3 和 Y | 没有 OBD：广播 CAN 帧 | 通过监听获得电池、单体、温度、车速、里程表（需要接到中控台后部的转接线，而不是接在诊断接口上） |

纯电动车不必提供 OBD-II 排放数据。有些车仍会部分应答；对于完全没有应答、但总线上有数据流量的车，Caruspex 会以监听方式连接，并读取内置数据包所了解的内容（目前是特斯拉 Model 3 和 Y）。

## 支持的适配器

- 任何兼容 **ELM327** 的适配器：USB、经典蓝牙（配对后在 Windows 和 Linux 上直接通过 RFCOMM，或通过它的 COM 端口）、**低功耗蓝牙**
  （Vgate iCar Pro BLE、vLinker、OBDLink CX、Veepeak BLE，以及其他带常见 GATT 服务的适配器；通过
  扫描找到，无需配对）或通过 TCP 的 Wi-Fi
- 适用于 F 系列起宝马和 Mini 的 **ENET 线缆**（OBD 转 RJ45）：Caruspex 在网络上找到这辆车
  （HSFZ，端口 6811 和 6801），并通过以太网读取每个控制单元，中间没有适配器芯片。电脑
  需要自动获取的地址（169.254.x.x），在没有 DHCP 应答时，Windows、macOS 和 Linux 会自己分配。
  这里 Caruspex 同样只读取；编码和刷写仍交给 E-Sys、ISTA 或调校工具。
- 任何 **KKL 线缆（VAG 409.1）**。基于 FTDI 或 CP2102 的线缆在 K-Line 上比最便宜的
  仿制品可靠得多；对于 KWP1281，推荐正品 FTDI FT232RL。
  带 OTG 转接头的 Android 手机也可以，仅限读取（0.36 新增，尚未在实车上试过）。
- 开源的 **OpenDIAG 适配器**（ESP32-S3）：经 USB 和低功耗蓝牙的 ELM327，以及其 J2534 驱动。固件见 [opendiag-firmware](https://github.com/maximus64/opendiag-firmware)，板子见 [opendiag-hardware](https://github.com/maximus64/opendiag-hardware)。已通过 USB 和 Bluetooth LE 在汽车上测试，J2534 尚未测试。

Delphi DS150E、Autocom 或 VAS 5054A 等专有接口不受支持，它们不使用 ELM327 的命令。

| 功能 | ELM327 | KKL 409.1 |
|---|---|---|
| 读取和清除发动机故障 | 是 | 是 |
| 实时数据、冻结帧、就绪状态 | 是 | 是 |
| ABS、安全气囊、仪表盘、舒适系统 | 通过 CAN，约 2008 年起 | 是 |
| 厂家测量数据块 | **否** | 是 |
| **节气门体匹配** | **否** | 是 |

这是硬件限制，不是软件限制：KWP1281 是一种数据块协议，每个字节都要
由对方确认。ELM327 固件只能处理完整的请求/响应对。
KKL 线缆把 K-Line 原样透传，所以 Caruspex 可以自己实现这个协议。

### 两种 VAG 协议，自动识别

| 协议 | 典型用于 | 基本设定 |
|---|---|---|
| KWP1281（数据块协议） | 1.4 MPI 发动机 | 专用命令（数据块 0x28） |
| KWP2000（ISO 14230） | 带博世 MED 的 1.6 FSI | 暂时关闭，没有记载可靠的安全方法 |

匹配通道和执行器测试目前在 KWP1281 路径上实现；在 KWP2000 上，
应用会明说这一点，而不是悄悄失败。

2004 年前后至 2012 年前后的大众、奥迪、西雅特和斯柯达通过 CAN 使用 VW TP 2.0。应用可经原始 CAN 接口（J2534、SLCAN、SocketCAN、PCAN、Kvaser）访问这些车辆的所有控制单元。命令行程序（`caruspex_cli tp20`）也可以使用 ELM327 或 STN 适配器，仅限读取。目前只用模拟控制单元测试过，尚未在实车上测试。

## 亮点

- **两套完整的诊断体系**：通过任意 ELM327 适配器进行标准 OBD-II/EOBD 诊断，以及通过原始 KKL K-Line 线缆进行大众/奥迪
  厂家诊断（KWP1281 和 KWP2000）。
- **协议全部从零实现**：KWP1281 要用每个字节的反码来应答每一个字节，
  这是 ELM327 固件做不到的。Caruspex 自己驱动 K-Line，包括 5 波特的唤醒
  地址：通过切换串口 break 信号来逐位发送，并采用基于截止时间的计时，这样操作系统
  的调度抖动就不会在这十个位上累积。
- **自动识别协议**：唤醒之后，ECU 的两个关键字节会说明它使用
  KWP1281 还是 KWP2000（ISO 14230），Caruspex 随之自动切换。
- **模块化的 Rust 工作区**：每个领域一个 crate（适配器连接、协议、网络和 CAN、车辆、数据、
  记录、分析、演示车辆、命令行工具），其上是 Tauri 应用。核心对界面一无所知，
  所以应用和命令行工具运行的是完全相同的代码。
- **无需真车即可测试**：模拟的 ECU（`crates/caruspex-protocols/tests/common/`）重现
  逐字节握手，假网关替代 ENET 和 DoIP，假的 J2534 驱动覆盖 PassThru 路径，
  还有一个 Python 的 ELM327 模拟器，可以对应用做端到端运行。
- **一套翻译**：核心和界面共用 `translations/<code>/` 中的同一批翻译文件，
  共 20 种语言。核心按英文文本查找文本，界面
  用同样的文件生成自己的词库。
- **认得每一辆车**：包含 1,280 个厂家代码的 VIN 解码器，以及 1980 年以来
  超过 8,800 款车型（每一代单独计数）的目录，能告诉你连接的是哪辆车、哪些功能可用。
- **内置演示车辆**：进程内的 ELM327，带有 CAN 上的发动机和变速箱，
  无需硬件就能试用所有功能。
- **数据是生成的，不是手敲的**：约 16,000 个故障码，其中很多由 `tools/gen_dtc.py` 根据规则化的代码族
  （每缸、每排、每个氧传感器）计算得出。

## 技术栈

| 领域 | 技术 |
|---|---|
| 语言 | Rust（edition 2024） |
| 界面 | Tauri 2，搭配 React 19 和 TypeScript，用 Vite 构建 |
| 库 | `serialport`（串口）、`btleplug`（低功耗蓝牙）、`libloading`（J2534 驱动） |
| 本地化 | `translations/` 中一套 JSON 文件，核心和界面共用，20 种语言 |
| 构建 | Cargo 工作区，界面用 npm |
| 测试 | 针对模拟 ECU、假网关和假 J2534 驱动的 `cargo test` |
| 工具 | Python 3（代码和表格生成器、翻译检查、ELM327 模拟器） |
| 平台 | Windows 10 和 11、Linux、macOS、Android |

<!-- tested -->
## 实测情况

如实列出到目前为止真正用 Caruspex 试过的东西。其余一切都按标准编写，并用模拟控制单元、假网关和假驱动测试过，但还没有在真车上测试。

| 车辆 | 接口 | 可用 | 尚待解决 | 版本和报告 |
| --- | --- | --- | --- | --- |
| Acura TL II, 2000, V6 | ELM327 v1.5, Bluetooth | 通过 OBD 读取实时数据、就绪状态和故障（车辆不报告车架号） | 已在 0.34.1 中修改，尚未在车上确认 | 0.34.0、[#414](https://github.com/SenseiIssei/Caruspex/issues/414) |
| Audi A4 B7, 2007, 2.0 TDI | OBDLink EX, USB | • 通过 OBD 读取车架号、就绪状态和故障<br>• 已读取故障：发动机、ABS、安全气囊、空调、仪表盘、防盗系统、舒适系统 | 使用报告者自行构建的版本试过，尚未用正式发布版试过 | 0.40.0、[#615](https://github.com/SenseiIssei/Caruspex/issues/615) |
| Audi A4 B8, 2010, 2.0 TDI (CAHB) | OBD-Diag AGV4000B v1.3 | 通过 OBD 读取车架号、就绪状态和故障 | 逐个控制单元 | 0.29.0、[#137](https://github.com/SenseiIssei/Caruspex/issues/137) |
| Audi A6 C5 Avant, 2001, 1.8T (AWT) | KKL 线、VAG 409.1, FTDI FT232R | • 已读取故障：发动机、ABS、安全气囊、仪表盘<br>• 有应答：防盗系统<br>• 测量数据块 | • 未找到：空调<br>• 已在 0.30.0 中修改，尚未在车上确认 | 0.29.0、[#69](https://github.com/SenseiIssei/Caruspex/issues/69) |
| Audi TT 8N, 1.8T (BAM) | KKL 线、FTDI FT232R | • 已读取故障：发动机、ABS、安全气囊、仪表盘<br>• 有应答：防盗系统<br>• 测量数据块 | • 只是偶尔应答：ABS<br>• 未找到：空调<br>• 已在 0.30.0 中修改，尚未在车上确认 | 0.29.0 ([a2aaf94d](https://github.com/SenseiIssei/Caruspex/commit/a2aaf94d))、[#72](https://github.com/SenseiIssei/Caruspex/issues/72)、[#110](https://github.com/SenseiIssei/Caruspex/issues/110)、[#133](https://github.com/SenseiIssei/Caruspex/issues/133)、附日志 |
| BMW i4 G26 | ENET 网线 | • 28 个控制单元及其故障<br>• 高压电池和里程表 | 通过这根线读取 OBD 数值 | 0.28.0 ([84e3c5b5](https://github.com/SenseiIssei/Caruspex/commit/84e3c5b5))、[#117](https://github.com/SenseiIssei/Caruspex/issues/117)、[#119](https://github.com/SenseiIssei/Caruspex/issues/119)、附日志 |
| Fiat Doblo, 2013, 1.6 Multijet | Vgate iCar Pro 2S, Bluetooth | 通过 OBD 读取实时数据、就绪状态和故障（车辆不报告车架号） | 逐个控制单元 | 0.34.0、[#427](https://github.com/SenseiIssei/Caruspex/issues/427) |
| Ford E-350, 1999, V10 | ELM327 v1.5, Bluetooth | 通过 OBD 读取实时数据、就绪状态和故障（车辆不报告车架号） |  | 0.34.0、[#366](https://github.com/SenseiIssei/Caruspex/issues/366) |
| Ford F-150, 2017, 2.7 EcoBoost | OBDLink MX+, Bluetooth | • 通过 OBD 读取车架号、就绪状态和故障<br>• 15 个控制单元及其故障 |  | 0.41.0、[#713](https://github.com/SenseiIssei/Caruspex/issues/713) |
| Opel Combo E, 2020 | OpenDIAG, USB and Bluetooth LE | • 通过 OBD 读取车架号、就绪状态和故障<br>• 已读取故障：发动机、ABS | 只是偶尔应答：ABS | 0.41.0、[#690](https://github.com/SenseiIssei/Caruspex/issues/690)、[#692](https://github.com/SenseiIssei/Caruspex/issues/692) |
| Opel Zafira B, 2012 | OpenDIAG, USB and Bluetooth LE | 通过 OBD 读取车架号、就绪状态和故障 | 逐个控制单元 | 0.41.0、[#687](https://github.com/SenseiIssei/Caruspex/issues/687)、[#689](https://github.com/SenseiIssei/Caruspex/issues/689) |
| VW Golf IV, 2001, 1.6 (AZD) | KKL 线、VAG 409.1, CH340 | • 已读取故障：发动机、ABS、安全气囊、空调、仪表盘、舒适系统<br>• 已清除故障：发动机、ABS、安全气囊、空调、舒适系统 | • 只是偶尔应答：安全气囊、空调<br>• 使用报告者自行构建的版本试过，尚未用正式发布版试过 | 0.39.0、[#605](https://github.com/SenseiIssei/Caruspex/issues/605) |
| 无，未接车的适配器测试 | 带 STN2232 芯片的 OBDLink | 芯片、固件和命令识别正确 |  |  |
|  | 其他所有适配器和接口 |  | 尚未在真车上测试 |  |

在自己的车上试过 Caruspex？请发送一份[测试报告](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml)：每份报告都会按品牌和接口加入这个列表。
<!-- /tested -->

<!-- help -->
## 你可以如何帮忙

Caruspex 是我利用业余时间开发的个人爱好项目。有些事情我一个人做不到，而每一件都能帮到所有用户：

- **在你的车上试一试。** 除了演示车辆，几乎所有功能到目前为止都只在模拟控制单元上测试过。一份简短的[测试报告](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml)，写明车辆、适配器以及哪些正常、哪些失败，就是最有用的帮助。我特别需要：
  - 带 K-Line 的车，例如约 2005 年以前的大众集团车型或 BMW E 系列，配 KKL 或 OBDLink 线缆；
  - 大众集团的柴油车：发动机控制单元在怠速和行驶中是否允许进入读取碳烟数值所需的扩展诊断会话；
  - 带 DoIP 的较新车型（VW MEB、Volvo、带 MBUX 的 Mercedes）：扫描找到的控制单元列表；
  - 电动车，尤其是 Tesla Model S 和 X、BYD、Xpeng 和 NIO。
- **分享一份记录。** 在应用中录制一次会话，然后使用**分享录制**：它会删除个人数据，并在任何内容离开你的电脑之前向你展示会保留哪些内容。记录能准确显示一辆车如何应答，让我无需车在身边也能支持它。
- **告诉我开放的资料来源。** 厂家专用故障码（例如 BMW、Opel、Renault、PSA 和 Volvo）、OBD 接口的确切位置以及更多车型的信号，只会从可以自由使用的来源（CC0、CC BY、CC BY-SA、MIT 或公有领域）收录。如果你知道这样的来源，请开一个附带链接的 issue。告诉我你自己车上的诊断接口在哪里也很有帮助。
- **改进翻译。** Caruspex 支持 20 种语言，其中大多数还没有母语者检查过。如果你的语言里有读起来别扭的地方，[translations/TRANSLATING.md](translations/TRANSLATING.md) 说明了如何修正。
- **代码。** 欢迎提交 pull request，见 [CONTRIBUTING.md](CONTRIBUTING.md)。
- **请我喝杯咖啡。** Caruspex 免费，并将一直免费。如果它帮你省了一趟修理厂，可以在 [GitHub Sponsors](https://github.com/sponsors/SenseiIssei)、[PayPal](https://paypal.me/DevMercySF) 或 [Ko-fi](https://ko-fi.com/senseiissei) 上支持它。

[![Sponsors](https://senseiissei.github.io/Caruspex/sponsors.svg)](https://github.com/sponsors/SenseiIssei)
<!-- /help -->

## 下载

现成的安装包在 [发布页面](https://github.com/SenseiIssei/Caruspex/releases)：

| 系统 | 文件 | 说明 |
|---|---|---|
| Windows 10 和 11，64 位 | `Caruspex-<version>-windows-x64-setup.exe` | 无需管理员权限即可安装，并可把 `caruspex_cli` 加入搜索路径。它会原地更新已安装的 0.8，并且仅在缺少时才安装 WebView2 运行时 |
| Windows 10 和 11，64 位 | `Caruspex-<version>-windows-x64.zip` | 便携版，解压即用。需要 WebView2 运行时，Windows 10 和 11 已自带 |
| macOS 13 及更新，Apple Silicon | `Caruspex-<version>-macos.dmg` | 把应用拖到“应用程序” |
| Linux，x86_64 | `Caruspex-<version>-linux-x86_64.AppImage` | `chmod +x` 后启动 |
| Debian 和 Ubuntu，64 位 | `Caruspex-<version>-linux-amd64.deb` | 用 `sudo apt install ./Caruspex-<version>-linux-amd64.deb` 安装 |
| Android 8 及更新版本（ARM，64 位） | `Caruspex-<version>-android-arm64.apk` | 打开文件，并允许浏览器安装未知应用（只需一次）。Android 会询问，因为该应用不是来自 Play 商店。 |
| 仅命令行工具 | `caruspex_cli-<version>-windows-x64.zip`、`caruspex_cli-<version>-linux-x86_64.tar.gz`、`caruspex_cli-<version>-macos.tar.gz` | 用于脚本和服务器，没有界面 |

安装包还没有签名，所以系统会询问一次。Windows：“更多信息”，然后“仍要运行”。macOS：第一次尝试打开后，进入系统设置、隐私与安全性，点“仍要打开”。

## 构建

要求：稳定版 Rust 工具链（edition 2024，Rust 1.94 或更新）、带 npm 的 Node 26，以及用于
生成器和翻译检查的 Python 3。在 Linux 上还需要界面和适配器连接所需的系统软件包
（Debian 和 Ubuntu 的包名）：

```bash
sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config
```

Windows 需要 Visual Studio 的 C++ 工具（[Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) 中的“使用 C++ 的桌面开发”工作负载）和 WebView2 运行时（Windows 10 和 11 已自带），macOS 需要 Xcode 命令行工具（`xcode-select --install`）。

先安装一次界面依赖，然后构建命令行工具和应用：

```bash
npm --prefix app ci
```

```bash
cargo build --release -p caruspex-cli
```

```bash
npm --prefix app run tauri -- build
```

`npm --prefix app run dev:app` 会在你开发时以实时重载方式启动应用。只运行
界面、不带 Tauri 窗口，可以在普通浏览器里配合内置演示车辆运行：

```bash
npm --prefix app run dev
```

打开 `http://localhost:5287/?demo` 即可立刻连接演示车辆。`?lang=de` 选择语言，
`?theme=light` 选择浅色主题，例如 `?demo&lang=de&theme=light`。没有 Tauri 外壳就无法
访问适配器，所以浏览器版本只认得演示车辆。

### Linux 上的串口权限

不用 `sudo` 访问适配器：

```bash
sudo usermod -aG dialout $USER
```

然后注销并重新登录。

## 构建产物

| 产物 | 说明 |
|---|---|
| `target/release/caruspex` / `caruspex.exe` | 带 Tauri 界面的应用（`tauri build` 还会把安装程序和安装包写入 `target/release/bundle/`） |
| `target/release/caruspex_cli` / `caruspex_cli.exe` | 基于同一核心、可用脚本调用的命令行工具，见 [命令行工具](#命令行工具) |

### 安装包和发布

`bash tools/package.sh` 会把当前系统的安装包构建到 `dist/`：在
Windows 上是安装程序和两个 zip（安装程序需要 [Inno Setup 6](https://jrsoftware.org/isinfo.php)），在 macOS 上是 dmg 和命令行压缩包，
在 Linux 上是 AppImage、`.deb` 和命令行压缩包。然后 `bash tools/smoke_test.sh` 会像用户那样安装或
打开它们，启动两个程序，再把它们移除。CI 每次运行都会做这两件事。

发布来自一个标签。`bash tools/release.sh <version>` 会在它自己的分支上做好准备，不推送任何东西：
它会设置 `Cargo.toml` 和 `app/package.json` 中的版本，创建 `changelog/<version>.md`（德语和英语），
运行检查、测试、打包和冒烟测试，并刷新 README 截图（`tools/screenshots.sh de` 和
`tools/screenshots.sh en`）。pull request 合并之后，打上标签 `v<version>` 并推送标签。CI 会为全部
三个系统构建，并连同安装包和变更列表一起发布。

CI（`.github/workflows/build.yml`）先在 Linux 上运行格式检查、生成表检查、翻译检查、
界面构建和 clippy，然后对 Windows、Linux 和 macOS 做测试、打包和冒烟测试。
第二个工作流（`.github/workflows/data-check.yml`）每月检查一次上游有没有新的 VIN 代码、车辆和 DBC 文件，
并创建一个 issue 列出新内容。

## 测试

```bash
cargo test --workspace
```

大约 2,000 个测试在几分钟内跑完，全都不需要车。它们覆盖 ELM327 响应解析器、故障码
解码、PID 转换、车型档案和 VIN 解码器、针对演示车辆的 OBD-II 和 UDS 服务、
针对模拟控制单元的完整 KWP1281 和 KWP2000 会话、针对假网关的 ENET（HSFZ）和 DoIP、
针对假设备和假驱动的 SLCAN、GVRET、candleLight 和 J2534 路径、录制和回放，以及分析（健康检查、蓄电池测试、
行车电脑、性能计时器）。命令行测试运行构建好的 `caruspex_cli`，并把它的输出与
`crates/caruspex-cli/tests/golden/` 中的黄金文件比较，这些文件保存了早期 C++ 版本对相同
命令的输出，所以与旧工具的任何差异都会显现出来。

CI 除了测试之外还会运行这些检查：

```bash
cargo fmt --all --check
```

```bash
cargo clippy --workspace --all-targets -- -D warnings
```

```bash
python tools/i18n_rust.py --strict
```

```bash
npm --prefix app run build
```

前两个是格式和 lint。当核心里的某个文本在翻译文件中缺失，或者 20 种语言中某一种缺少翻译时，
`tools/i18n_rust.py --strict` 会失败；设置 `I18N_STRICT=1` 时，界面构建会以同样的方式检查它自己的
文本。运行 `python tools/gen_dtc.py`、`gen_vehicles.py`、`gen_ecus.py` 和
`gen_pids.py` 来刷新生成的表；如果它们与已提交的内容不同，CI 会失败。

## 没有车也能试用

最快的方式是内置演示车辆：在“连接”页面选择“演示车辆”，或者这样启动

```bash
target/release/caruspex --demo --language en
```

`caruspex --help` 会列出应用的所有选项：`--tcp`、`--port`、`--bluetooth`、`--enet`、`--can`、
`--replay`、`--report`、`--language`、`--theme`、`--page`、`--shot` 和 `--size`。

Python 模拟器要么模拟 K-Line 上的奥迪 A2 发动机，要么用 `--can` 模拟一辆带发动机
和变速箱的 CAN 车（报头、ISO-TP、每个控制单元的模式 06 和 09）：

```bash
python tools/mock_elm327.py --can
```

然后连接应用（在 Windows 上可执行文件是 `target/release/caruspex.exe`）：

```bash
target/release/caruspex --tcp 127.0.0.1:35000 --language en
```

命令行工具同样可以对模拟器使用：

```bash
target/release/caruspex_cli read --tcp 127.0.0.1:35000
```

### 命令行工具

`caruspex_cli <command>`，可搭配 `--demo`、`--tcp HOST[:PORT]`、`--port NAME [--baud N]`、`--enet HOST|auto`、
`--can SPEC` 或 `--replay FILE`：

| 命令 | 作用 |
|---|---|
| `read` | 警告灯、就绪状态（清除以来和本次行驶）和故障码，当 VIN 能确定品牌时附带该品牌下的含义 |
| `vin` | VIN、它所表达的信息（厂家、国家、年款、校验位）以及目录中匹配的车 |
| `freeze` | 所有冻结帧，每个已存储的故障一个 |
| `lifetime` | 车辆从新车开始累计的里程、燃油和发动机运行时间，欧盟的新车自 2021 年起必须提供这些数据。尚未确认：应答的格式只在一辆车上核对过 |
| `health` | 健康检查：故障、就绪状态、模式 06 和一段实时序列（`--seconds N`，默认 15） |
| `probe` | 适配器测试：ELM327 究竟是什么、它认得哪些命令、往返时间 |
| `uds` | CAN 上的 UDS：每个控制单元的标识和故障存储器（`--ids A,B,...` 用于你自己的地址） |
| `custom` | 内置数据包（`--pack NAME`）或 Torque CSV（`--csv FILE`）中的厂家和自定义数值，一次 |
| `log` | 以 CSV 输出实时数据，逐行写入文件或标准输出（`--pids 0C,0D`、`--every MS`、`--seconds N`），运行一天后占用的内存和一分钟后一样少 |
| `pids` | 车辆提供的实时数据（模式 01），以 CSV 输出，加 `--json` 则为 JSON。CSV 中没有 VIN |
| `live`、`info`、`clear`、`ecus`、`ports`、`kklcheck` | 实时数据、VIN 和第一个冻结帧、清除、全部按控制单元、串口、KKL 线缆自检 |
| `enet`、`interfaces` | 在网络上查找宝马和 Mini 车辆以及 DoIP 车辆；列出这台电脑的 CAN 接口（J2534 驱动、SocketCAN） |
| `mcp` | MCP 服务器：Claude Desktop、Claude Code、VS Code 或 Cursor 等 AI 程序通过 Caruspex 读取车辆，见 [docs/mcp.md](docs/mcp.md) |
| `version`、`help` | 程序版本，完整的命令和选项列表 |

`--json` 会把 `read`、`clear`、`live`、`vin`、`health`、`probe`、`freeze`、`info`、`ecus`、`uds` 和 `custom` 以 JSON 输出，便于脚本使用，`--record FILE`
会把与适配器的整个会话保存下来供 `--replay` 使用，`--fast-timing` 会把适配器切换到激进的自适应
计时，`-v` 会记录每条适配器命令（与 `--json` 同时使用时输出到 stderr）。`caruspex_cli help` 会列出所有内容。
`--no-can` 让 2003 或 2004 年的丰田 4Runner 不使用 CAN（即使只是尝试，也可能扰乱它的稳定控制系统）。

```bash
target/release/caruspex_cli health --demo --json > health.json
```

本页的截图来自演示车辆，由应用自己拍摄：
`--demo --page faults --shot shot.png --size 1440x920` 会打开一个页面，几秒钟后保存窗口的图片
然后退出（`tools/screenshots.sh` 会拍完整套）。

## 项目结构

```
crates/caruspex-i18n/       语言：德语和英语写在代码里，其余 17 种来自 translations/
crates/caruspex-vehicles/   VIN 解码器和车型目录（品牌、车型、代次、诊断接口、总线）
crates/caruspex-data/       故障码、PID、控制单元地址、故障码到部件的映射
crates/caruspex-link/       通往适配器的途径（串口、TCP、低功耗蓝牙）、ELM327 驱动、适配器测试
crates/caruspex-protocols/  OBD-II、UDS、KWP2000 和 KWP1281（K-Line，逐字节）
crates/caruspex-net/        宝马 ENET（HSFZ）、DoIP、SLCAN、GVRET、candleLight、SocketCAN、J2534 PassThru
crates/caruspex-record/     录制和回放、自定义数值（Torque CSV、PID 数据包）、JSON 写入器
crates/caruspex-analysis/   健康检查、行驶循环指南、行车电脑、性能计时器、蓄电池测试
crates/caruspex-demo/       内置演示车辆：带模拟控制单元的 ELM327
crates/caruspex-local/      本地通道，应用通过它（管道或套接字）把自己的连接借给 caruspex_cli mcp
crates/caruspex-mcp/        面向 AI 程序的 MCP 服务器（caruspex_cli mcp）
crates/caruspex-cli/        命令行工具及其黄金文件测试
app/src/                    界面：React 19 和 TypeScript（页面、外壳、状态、报告、i18n）
app/src-tauri/              Tauri 应用：窗口、命令、更新器、命令行选项
translations/               核心和界面共用的翻译文件，20 种语言
data/                       手工维护的 CSV 车型目录、控制单元和 PID 数据源
tools/                      生成器、翻译检查、打包、发布和截图脚本、ELM327 模拟器
docs/                       README 的截图
packaging/                  Windows 安装脚本、Linux desktop 文件、macOS Info.plist
changelog/                  每个版本的发布说明，德语和英语
```

故障码数据库是生成的：`tools/gen_dtc.py` 会把规则化的 EOBD 代码族和
`tools/dtc/` 中精心整理的列表展开为 `crates/caruspex-data/src/generated/*.rs`。修改数据后重新运行它：

```bash
python tools/gen_dtc.py
```

车型目录的工作方式相同：编辑 `data/vehicles/` 中的 CSV 文件，然后运行

```bash
python tools/gen_vehicles.py
```

控制单元地址和 PID 数据包有 `tools/gen_ecus.py` 和 `tools/gen_pids.py`。翻译的说明在
[translations/TRANSLATING.md](translations/TRANSLATING.md)；在代码中添加文本之后，
`python tools/i18n_rust.py` 会列出还需要翻译的内容。

## 关于清除故障码的说明

OBD 模式 04 会清除故障存储器、冻结帧和就绪监测项。紧接着
车辆在完成数个完整的行驶循环之前都无法通过排放检测，而且如果故障原因
仍然存在，开一小段路之后故障码还会回来。清除不等于修好。

<!-- people -->
## 贡献者

代码、数据和翻译：

<a href="https://github.com/SenseiIssei"><img src="https://github.com/SenseiIssei.png?size=96" width="48" height="48" alt="SenseiIssei" title="SenseiIssei"></a>
<a href="https://github.com/lkusinski"><img src="https://github.com/lkusinski.png?size=96" width="48" height="48" alt="lkusinski" title="lkusinski"></a>
<a href="https://github.com/davidelang"><img src="https://github.com/davidelang.png?size=96" width="48" height="48" alt="davidelang" title="davidelang"></a>
<a href="https://github.com/a0548499477"><img src="https://github.com/a0548499477.png?size=96" width="48" height="48" alt="a0548499477" title="a0548499477"></a>
<a href="https://github.com/iceyy-y"><img src="https://github.com/iceyy-y.png?size=96" width="48" height="48" alt="iceyy-y" title="iceyy-y"></a>
<a href="https://github.com/mhdwasi"><img src="https://github.com/mhdwasi.png?size=96" width="48" height="48" alt="mhdwasi" title="mhdwasi"></a>
<a href="https://github.com/matt2005"><img src="https://github.com/matt2005.png?size=96" width="48" height="48" alt="matt2005" title="matt2005"></a>
<a href="https://github.com/peter9811"><img src="https://github.com/peter9811.png?size=96" width="48" height="48" alt="peter9811" title="peter9811"></a>
<a href="https://github.com/MauroKinjuk"><img src="https://github.com/MauroKinjuk.png?size=96" width="48" height="48" alt="MauroKinjuk" title="MauroKinjuk"></a>
<a href="https://github.com/janokary"><img src="https://github.com/janokary.png?size=96" width="48" height="48" alt="janokary" title="janokary"></a>
<a href="https://github.com/pgibertini"><img src="https://github.com/pgibertini.png?size=96" width="48" height="48" alt="pgibertini" title="pgibertini"></a>

[SenseiIssei](https://github.com/SenseiIssei) · [lkusinski](https://github.com/lkusinski) · [davidelang](https://github.com/davidelang) · [a0548499477](https://github.com/a0548499477) · [iceyy-y](https://github.com/iceyy-y) · [mhdwasi](https://github.com/mhdwasi) · [matt2005](https://github.com/matt2005) · [peter9811](https://github.com/peter9811) · [MauroKinjuk](https://github.com/MauroKinjuk) · [janokary](https://github.com/janokary) · [pgibertini](https://github.com/pgibertini)

来自真实车辆和电脑、并促成修复的反馈：[harrifi](https://github.com/harrifi), [FranzBranntvino](https://github.com/FranzBranntvino), [rb9b45n62s-spec](https://github.com/rb9b45n62s-spec), [San0M](https://github.com/San0M), [tolgakurtuluss](https://github.com/tolgakurtuluss), [xiaolong100](https://github.com/xiaolong100), [Frosty-Teh-Snowman](https://github.com/Frosty-Teh-Snowman), [pgibertini](https://github.com/pgibertini)
<!-- /people -->

<!-- legal -->
## 安全与责任

Caruspex 是一个免费的业余项目，正如 [MIT 许可证](LICENSE) 所述，不提供任何担保。使用风险由你自行承担。

- 切勿在驾驶时操作。请在停车时完成设置；实时数据可以由乘客查看。
- 清除故障、执行器测试和基本设定会让车辆执行某些动作。Caruspex 在每一项之前都会询问；只能在车辆停稳并固定后进行，并且只能用于你有权操作的车辆。
- Caruspex 不能代替修理厂。故障码指出的是症状，不一定是原因。制动、安全气囊、转向以及一切与安全相关的部分都应交给受过培训的专业人员。
- 清除不等于修好。清除的故障和被重置的就绪监测项可能导致排放检测或车辆年检不通过。
- Caruspex 不会修改里程、防盗器、钥匙、排放控制或行驶记录仪，本项目也不接受添加这类功能的贡献。篡改里程表、排放控制或行驶记录仪在许多国家是违法的。

## 商标

汽车厂家、车型、适配器、程序和标准的名称（例如 Volkswagen、Audi、BMW、Mercedes-Benz、Tesla、OBDLink、ELM327、VCDS 或 ISTA）是其各自所有者的商标。提到它们只是为了说明 Caruspex 能配合哪些车辆、适配器和接口使用。Caruspex 是一个独立项目，与任何汽车厂家、适配器厂家或软件供应商均无关联，也未获得其认可或赞助。应用和本仓库不使用这些公司的标志。

## 许可证与来源

代码采用 MIT 许可证，见 [LICENSE](LICENSE)。程序中包含的库及其许可证列在 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) 中；应用在设置中显示它们。内置于程序中的数据：

- 约 640 款车辆的厂家数据，转换自 [OBDb](https://github.com/OBDb)，与 OBDb 一样采用 CC BY-SA 4.0：与代码分开存放在 [data/obdb](data/obdb)，附有许可证和来源列表（[ATTRIBUTION.md](data/obdb/ATTRIBUTION.md)）。
- CAN 信号定义来自 [opendbc](https://github.com/commaai/opendbc)（comma.ai）和 [model3dbc](https://github.com/joshwardell/model3dbc)，MIT 许可证（[data/opendbc](data/opendbc)、[data/tesla](data/tesla)）。
- 现代 Ioniq 和 Kona、起亚 e-Niro、日产 Leaf 及雷诺 Zoe 的电池数值依据 OBDb（CC BY-SA 4.0，这些数据包也采用此许可）、[Open Vehicle Monitoring System](https://github.com/openvehicles/Open-Vehicle-Monitoring-System-3) 和 [evDash](https://github.com/nickn17/evDash)（均为 MIT）：[data/pids](data/pids)（[ATTRIBUTION.md](data/pids/ATTRIBUTION.md)）。
- 发动机代号来自维基百科条目，CC BY-SA 4.0（[data/engines](data/engines)，每行都注明条目和版本）。
- VIN 厂家代码已对照 [NHTSA vPIC](https://vpic.nhtsa.dot.gov)（公有领域）和 [Wikidata](https://www.wikidata.org)（CC0）核实，车型代码和多家共用的代码则对照 [NHTSA 投诉数据](https://www.nhtsa.gov/nhtsa-datasets-and-apis)（公有领域）和荷兰车辆登记机构 RDW（CC0）的统计核实；只有 [维基教科书上的 WMI 列表](https://en.wikibooks.org/wiki/Vehicle_Identification_Numbers_%28VIN_codes%29/World_Manufacturer_Identifier_%28WMI%29) 才有的代码采用 CC BY-SA 4.0，单独存放在 [data/wmi](data/wmi)。由 VIN 得出的车型来自新西兰（NZTA Waka Kotahi）、芬兰（Traficom）、乌克兰（内务部）和西班牙（DGT）公开车辆登记数据的统计，CC BY；日本市场车辆的车架号还来自日本国土交通省 [MLIT](https://www.mlit.go.jp/jidosha/) 的列表，经过编辑，Public Data License 1.0。
- 车辆尺寸来自 [维基数据](https://www.wikidata.org) / [RDW Open Data](https://opendata.rdw.nl)，CC0。
- 品牌和车型的中文、日文和韩文名称来自 [维基数据](https://www.wikidata.org)，CC0；繁体字和简体字的对应关系来自 [Unihan 数据库](https://www.unicode.org/reports/tr38/)，Unicode License V3。
- 采用 SIL Open Font License 1.1 的字体：JetBrains Mono（[OFL.txt](resources/fonts/OFL.txt)）、Inter（[OFL-Inter.txt](resources/fonts/OFL-Inter.txt)）、Plus Jakarta Sans（[OFL-PlusJakartaSans.txt](resources/fonts/OFL-PlusJakartaSans.txt)）。
<!-- /legal -->
