<!-- en: 54cb7eb3 -->
# 协议

使用 Caruspex 不需要看这一页：它会自己找出协议。这页是给好奇的人和疑难情况准备的。

| 协议 | 谁在用 | Caruspex 用什么方式通信 |
|---|---|---|
| 基于 CAN 的 OBD-II（ISO 15765-4） | 2008 年起的几乎所有车 | 任何适配器 |
| ISO 9141-2、ISO 14230-4（K-Line） | 2008 年以前的许多欧洲和亚洲车 | ELM327、OBDLink |
| SAE J1850 PWM 和 VPW | 老款 Ford 和 GM 车 | ELM327、OBDLink |
| UDS（ISO 14229） | 现代汽车的控制单元 | 任何 CAN 方式、ENET、DoIP |
| KWP1281 |大众集团，大约 1990 到 2004 年 | KKL 线 |
| KWP2000（ISO 14230） |大众集团及其他，大约 2000 到 2008 年 | KKL 线 |
| VW TP 2.0 |大众集团经 CAN，大约 2004 到 2012 年 | ELM327、OBDLink、CAN 接口 |
| DS2、BMW-FAST | BMW E 系列 | 处于 K-Line 档位的 K+DCAN 线 |
| HSFZ | F 系列起的 BMW 和 Mini | ENET 线 |
| DoIP（ISO 13400） | 大约 2016 年起的许多车 | 网线 |
| SAE J1939 | 卡车和客车 | 支持该协议的 ELM327、CAN 接口 |

## 为什么有些很慢

K-Line 每秒传输约 10,000 位，CAN 为 500,000 位。KWP1281 甚至对每一个字节都要等待应答。这是车的问题，不是适配器的问题。

## 不能通过 CAN 询问的车

对 2003 或 2004 年的 Toyota 4Runner，即使只是尝试走 CAN，也可能干扰车身稳定控制系统。在应用中请先在 **连接** 页面选好车型，这样 Caruspex 就会跳过 CAN。在命令行上对它务必始终加 `--no-can`。

代码中协议是如何构建的，见[架构](Architecture.md)。
