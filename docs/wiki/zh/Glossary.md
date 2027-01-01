<!-- en: f85ff12c -->
# 术语表

应用里也有术语表，在 **知识库** 下面。

## 故障

| 词语 | 含义 |
|---|---|
| DTC | *Diagnostic trouble code*（诊断故障码）：例如 P0301 这样的故障码。首字母代表区域：P 动力系统，C 底盘，B 车身，U 网络。 |
| Pending fault | 待定故障：出现过一次但尚未确认。警告灯还没亮。 |
| Permanent fault | 永久故障：无法手动清除。车辆自检重新通过后才会移除它。 |
| MIL | *Malfunction indicator lamp*（故障指示灯）：即发动机故障灯。 |
| Freeze frame | 冻结帧：故障出现那一瞬间的各项数值。 |
| Readiness monitors | 就绪监测项：排放相关部件的自检。清除后会重新开始，需要开一段时间才能完成。 |
| Drive cycle | 行驶循环：一次能让车辆完成自检的行驶。 |
| Mode 06 | 车辆自带部件测试的结果及其限值。 |
| Misfire | 失火：某个气缸里的混合气没有燃烧。发动机故障灯闪烁就是在警告失火，因为失火会损坏三元催化器。 |

## 数值

| 词语 | 含义 |
|---|---|
| PID | *Parameter ID*（参数编号）：实时数据的编号，例如 0C 表示发动机转速。 |
| STFT, LTFT | 短期和长期*燃油修正（fuel trim）*：发动机对混合气修正了多少，用百分比表示。 |
| Lambda | 空气与燃油的比值。对汽油机来说 1 是理想值。 |
| SOC | 电池的*荷电状态（State of charge）*。 |
| SOH | *健康状态（State of health）*：电池原始容量还剩多少，由车辆估算。 |

## 车辆与网络

| 词语 | 含义 |
|---|---|
| ECU | *Electronic control unit*（电子控制单元）：车里众多小电脑中的一个。 |
| VIN | *Vehicle identification number*（车辆识别代号，即车架号），17 个字符。 |
| OBD-II, EOBD | 所有较新汽车都必须遵守的诊断标准，以及它的欧洲版本。 |
| CAN | 连接各控制单元的网络。 |
| CAN FD | 更快、报文更长的 CAN。 |
| K-line | K-Line：老车上用于诊断的一根低速单线。 |
| Gateway | 网关：位于诊断接口与其他网络之间的控制单元。 |
| UDS | *Unified Diagnostic Services*（统一诊断服务）：现代控制单元使用的语言。 |
| KWP1281, KWP2000 | 较老的诊断语言，主要用于大众集团。 |
| J1939 | 卡车和客车的网络标准。 |
| DoIP | 通过网线进行的诊断。 |

## 适配器

| 词语 | 含义 |
|---|---|
| ELM327 | 大多数便宜适配器里的芯片，或它的众多仿制品。 |
| STN | OBDLink 适配器里的芯片，能理解的比 ELM327 更多。 |
| KKL cable | KKL 线：直接连到 K-Line 的 USB 线缆，也叫 VAG 409.1。 |
| ENET cable | ENET 线：用于 BMW 和 Mini 的网线。 |
| J2534, PassThru | Windows 上专业诊断接口驱动的标准。 |
| Bluetooth LE | *Low Energy*（低功耗蓝牙）：较新的蓝牙，无需配对，也是 iPhone 唯一向所有应用开放的蓝牙。 |

## 修理厂

| 词语 | 含义 |
|---|---|
| Basic setting | 基本设定：控制单元学习某个部件的极限位置，例如节气门。 |
| Adaptation | 适配值（匹配值）：控制单元中存储的修正值。这个版本的 Caruspex 只读取它。 |
| Output test | 执行器测试：控制单元依次驱动其部件，让你能听到或看到它们。 |
| Coding, flashing | 编码、刷写：改变控制单元的设置或程序。这个版本不能编码，而刷写 Caruspex 绝不会做。 |
