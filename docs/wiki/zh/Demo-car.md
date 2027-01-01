<!-- en: 26a48e48 -->
# 演示车辆

演示车辆内置于 Caruspex。它是一个模拟适配器，背后是一辆模拟汽车，因此无需汽车、适配器或互联网就能试用每个页面。

## 启动方法

- 在应用中：**连接**，然后选 **演示车辆**。
- 在终端中：`caruspex --demo`，或用命令行工具 `caruspex_cli read --demo`。

## 模拟了什么

- 一辆现代 CAN 总线汽油车：启动、怠速暖机，然后反复跑一段行程：加速、巡航、制动、停车。
- 发动机和变速箱控制单元，带已存储和待定故障、冻结帧、就绪状态和部件测试。
- ABS、安全气囊、组合仪表和空调，它们和真车一样只通过 UDS 应答。
- 清除故障：故障消失，准备就绪监测项从零开始，和现实中一样。
- 一辆带五个控制单元、使用 SAE J1939 的卡车。
- 针对 KKL 和 BMW 页面，端口列表中有模拟车辆：Audi A2、BMW E46 和 BMW E60。

这辆车是虚构的。它的故障和数值不代表任何真实车型。

## 给开发者

| 开关 | 作用 |
|---|---|
| `CARUSPEX_DEMO_ADAPTER=obdlink-mx` 或 `obdlink-ex` | 演示适配器像带额外网络的 OBDLink 那样应答 |
| `CARUSPEX_DEMO_UNPLUG=<seconds>` | 经过这段时间后拔掉线缆，看看连接丢失是什么样子 |

真实会话也可以用同样的方式回放，见[记录](Reports-and-recordings.md#recordings)。

## 车辆包

演示模式可以不用内置的车，而是加载一个车辆包。车辆包是一个描述一辆车的 JSON 文件：协议、控制单元、数值、VIN 和故障。它是给测试 Caruspex 或在它基础上开发的人用的。

在 **连接** 页面选择演示车，再在下面的列表里选车辆包。**种子** 字段可以填一个数字或 `random`。同一个种子会重现同一次运行。

| 内置车辆包 | 内容 |
|---|---|
| `j1850-pwm-no-vin` | J1850 PWM，没有 VIN，油位只能通过厂家自己的请求读到 |
| `j1850-vpw` | J1850 VPW，带 VIN 和油位 |
| `iso9141-no-vin` | ISO 9141-2，没有 VIN，只有少数几个数值 |
| `can29-two-units` | 29 位 CAN，两个单元应答同一个请求 |
| `kwp-fast` | 快速初始化的 KWP2000 |
| `multi-ecu-legacy` | J1850 VPW，两个单元的应答会冲突 |
| `refuel-and-disconnect` | 在固定时间给油箱加油，并且连接断开 |
| `intermittent-faults` | 随机出现的故障和无应答 |
| `wrong-fuel-sender` | CAN，实际油量为 50 % 时显示 75 % 的燃油传感器，带有晃动，并在 015E 提供燃油消耗率 |
| `random-drive-car` | CAN，行驶路线和物理计算均为随机并以公式编写的汽车 |
| `tank-sim-random-van` | J1850 PWM，油箱和加油过程随机的厢式车，带有真实感噪声；燃油液位仅通过 2216C1 提供 |
| `tank-sim-random-van-low-noise` | J1850 PWM，同一辆厢式车，低噪声 |

### 不通过页面启动车辆包

| 命令行 | 应用 | 作用 |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | 加载内置车辆包或一个文件 |
| `--demo-variant <name>` | | 应用包的命名变体（可重复指定） |
| `--demo-seed <number or random>` | `CARUSPEX_DEMO_SEED=<number or random>` | 设定种子 |
| `--accept-pack-problems` | `CARUSPEX_DEMO_PACK_ACCEPT_PROBLEMS=1` | 修复车辆包里的小错误，并列出来 |

### 用自己的记录做车辆包

`caruspex_cli pack-from-recording <recording> -o <pack.json>` 把一份[记录](Reports-and-recordings.md#recordings)变成一个车辆包，它会像记录下来的那辆车一样应答。

- VIN、序列号、维修厂代码和地址会换成编造的值。加上 `--include-vin` 则保留原值。
- 摘要会把每个被替换的值和原值并排显示。请自己保管，不要外传。
- 只有加上 `--force` 才会覆盖已有文件。记录文件本身绝不会被改动。

### 编写车辆包

- **数值** 可以固定不变，可以跟随内置的行驶过程，也可以是斜坡、曲线、阶梯、序列或噪声。`sequence` 每读一次前进一步；`repeat` 为 false 时停在最后一个值。
- **事件** 可以在固定时间（`at_s`）、在若干次请求之后（`at_request`）或随机（`chance_per_request`、`rate_per_minute`，受 `cooldown_s`、`max_times`、`after_s` 和 `before_s` 限制）发生。事件会断开连接、让某个单元不应答或改变它的故障。
- **冲突**：`collision` 让应答以 `data_error`、`garbled` 或 `duplicate` 的形式到达。
- 因事件造成的**中断之后**，重新连接会接着同一次运行继续。如果是你自己断开连接，或换了车辆包或种子，就从头开始。
- **重现一次运行**：按时间触发的事件，在较慢的电脑上可能落在另一个请求上。
- **备注（`note`）**：车辆包中的每个对象都可以有一个字符串 `"note"`，作为给阅读该包的人看的注释。它不会被保存，在包运行时不改变任何东西，不会显示在应用中，也不会被翻译。其他未知字段仍会被指出。
- 按照惯例，不属于汽车所报告内容的中间信号命名为 `tmp_<部分>_...`，其中 `<部分>` 表示它们所属的车辆包部分，例如 `tmp_trip_`、`tmp_tank_` 或 `tmp_noise_`，每个部分的信号在文件中放在一起。只被一个公式读取的中间信号，会在加载车辆包时并入该公式。
- 在 `random-drive-car` 中，`starts`（到目前为止的发动机启动次数）和 `litres_used`（自本次运行开始以来使用的燃油，单位升）是供测试时查看的；包中没有任何地方读取它们。
- **限制**：一个文件最大 1 MB。未知字段、互相循环引用的数值以及超过 16 个数值的链都会被拒绝。每个错误都会指出位置，例如 `signals.fuel.then[1].clamp`。
