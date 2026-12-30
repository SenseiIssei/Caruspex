<!-- en: 0492ee84 -->
# 架构

Caruspex 是一个 Rust 的 Cargo 工作区，上面是 Tauri 应用。界面用 React 和 TypeScript 编写，运行在系统自带的 web view 里。完整的结构图在 [docs/ARCHITECTURE.md](../ARCHITECTURE.md)，这里是概览。

```mermaid
flowchart TD
  page["页面<br/>app/src"] -- 命令 --> tauri["Tauri 命令"]
  tauri -- 任务 --> worker["工作线程"]
  worker --> protocol["协议"]
  protocol --> transport["传输层"]
  transport --> adapter["适配器"]
  adapter --> car["车辆"]
  worker -- 事件 --> page
```

## 基本思路

- **连接只归一个线程管。** 工作线程一个接一个地处理任务。界面永远不会等着车。
- **一切都像 ELM327。** 网线、CAN 接口、演示车辆和录制文件，最终都表现得像一个 ELM327 那样应答。上层的协议不关心下面是什么。
- **不需要真车。** 演示车辆和录制文件就是普通的传输层，所以所有测试都能在没有硬件的情况下运行。

## 各个 crate

| Crate | 内容 |
|---|---|
| `caruspex-link` | 连接适配器的方式：串口、TCP、蓝牙、K-Line、ELM327 驱动 |
| `caruspex-net` | ENET、DoIP 和原始 CAN 接口，带自己的传输协议 |
| `caruspex-j2534` | J2534 驱动，以及给 32 位驱动用的辅助程序 |
| `caruspex-protocols` | OBD-II、UDS、KWP1281、KWP2000、TP 2.0、BMW K-Line、J1939 |
| `caruspex-data` | 故障码、PID、控制单元地址 |
| `caruspex-vehicles` | VIN、车型目录、诊断接口、尺寸、召回 |
| `caruspex-record` | 录制、回放、厂家数值包、问题报告 |
| `caruspex-analysis`, `caruspex-advice` | 健康检查、二手车检查、电池测试；该怎么办 |
| `caruspex-demo` | 演示轿车和卡车 |
| `caruspex-tune` | 调校模拟器，没有任何通向汽车的途径 |
| `caruspex-pdf` | 一个小型 PDF 生成器 |
| `caruspex-i18n` | 19 种语言 |
| `caruspex-mcp`, `caruspex-local` | 供 AI 程序使用的服务器，以及它与打开的应用之间的连接 |
| `caruspex-cli`, `caruspex-dtc`, `caruspex-web` | 命令行工具、故障码查询、浏览器版 |
| `app/src-tauri` | 应用本体：窗口、工作线程、设置、车库、更新器 |

Rust 代码的约定见 [crates/README.md](../../crates/README.md)。

## 追踪一次点击

“读取故障存储器”从 `FaultsPage.tsx` 出发，经过 `commands.rs` 中的命令 `read_faults`，作为任务交给工作线程，再经 `caruspex_protocols::Obd2` 和 ELM327 驱动到达适配器。应答以事件 `faults` 的形式返回。每个命令和事件都在 `app/src/api/contract.ts` 中声明。在普通浏览器里，由一个模拟后端代替 Rust。

## 小而快

实测数字、基准测试和防护测试见 [docs/performance.md](../performance.md)。
