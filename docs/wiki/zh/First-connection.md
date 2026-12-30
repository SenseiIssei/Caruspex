<!-- en: a5958fdc -->
# 首次连接

你需要车、一个[适配器](Choosing-an-adapter.md)和大约五分钟。手边没有车？用[演示车辆](Demo-car.md)。

## 一步一步来

1. **找到诊断接口。** 它在驾驶员够得着的地方，通常在仪表台下方靠近转向柱处。设置向导会显示示意图；对 {{sockets}} 个车型代际，它知道确切位置。
2. **插上适配器。**
3. **打开点火开关。** 发动机可以着车，但不是必须的。
4. 在 Caruspex 中打开 **连接**，按 **查找适配器**。Caruspex 会列出在 USB 和蓝牙上找到的设备。
5. **点击你的适配器。** Caruspex 会逐个尝试汽车的各种协议。

<img src="../screenshot-connect.png" alt="连接页面" width="700">

首次启动时，向导会带你走同样的步骤。每一步都可以跳过，向导也可以从设置和“连接”页面再次打开。

## 按适配器类型

| 适配器 | 怎么做 |
|---|---|
| USB | 插到电脑上；端口保持自动。 |
| 低功耗蓝牙 | 搜索并选中它。不需要配对，有两个例外：OBDLink CX 只在插上后的头五分钟内接受新设备，[WiCAN](Adapters-and-systems.md#wican-and-wican-pro) 会要求输入六位数字。 |
| 经典蓝牙 | 在电脑上先在系统设置里配对，PIN 码通常是 `1234` 或 `0000`。在 iPhone 上只有 OBDLink MX+ 可以这样用，见[手机和平板](Phones-and-tablets.md#iphone-and-ipad)。 |
| WLAN | 先加入适配器的网络。大多数使用地址 `192.168.0.10` 和端口 `35000`，这两项已预先填好。保持原样，Caruspex 还会尝试这个网络中的其他已知地址。 |
| ENET 或 DoIP | 接上线缆，最多等一分钟让系统获得自动地址，选择 **网线**，地址栏留空。 |
| 自带 WLAN 的 ENET | 加入它的网络。在手机上选择 **通过 WLAN 的 ENET**，在电脑上选择 **网线**。在 iPhone 上要手动输入车辆的地址。 |
| CAN 接口 | 选择 **CAN 接口**，选中设备和 500 kbit/s。[有些适配棒](Adapters-and-systems.md#can-sticks-listen-first)会先监听，并采用车辆的比特率。 |
| 带 WLAN 的 CAN 接口 | 加入它的网络，选择 **通过 WLAN 的 CAN 接口** 并检查地址。大多数使用 `192.168.4.1:23`。 |
| KKL 线 | 在专业模式下有单独的页面，见[老款 VW 和 BMW](Older-VW-and-BMW-cars.md)。 |

如果 Caruspex 不认识某个蓝牙设备的名称，它会问这是不是你的 OBD 适配器。只有确实是插在接口上的那个，才回答“是”。附近的灯和打印机也可能出现在列表里。

## 连接之后

Caruspex 读取 VIN 并告诉你这是哪辆车。如果有多个车型匹配，它会询问你。这辆车会在[车库](Garage-and-backup.md)里建立条目，[没有 VIN](Garage-and-backup.md#cars-without-a-vin) 也一样，Caruspex 会记住适配器、端口和协议，下次连接更快。

然后在起始页按 **全部读取**。它依次读取车辆、故障和每个控制单元。只读取，不改变任何东西。如果某一步得不到应答，过一会儿就继续下一步。最后你可以生成测试报告，其中不含 VIN 和车牌号。

## 接下来可以看

- [故障与处理办法](Faults-and-what-to-do.md)
- [健康检查](Health-check.md)
- [界面导览](Finding-your-way-around.md)

## 如果连不上

Caruspex 会显示一个简短的检查清单，列出它已经查明的情况。最常见的原因是点火开关没打开、缺少 USB 驱动，或另一个程序占着适配器。更多内容见[故障排查](Troubleshooting.md)。
