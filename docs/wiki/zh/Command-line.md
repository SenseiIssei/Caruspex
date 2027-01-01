<!-- en: cfdd6d38 -->
# 命令行

`caruspex_cli` 不开窗口就能完成应用在窗口里做的事：适合脚本、服务器和喜欢用终端的人。它随 Windows 安装程序一起提供，也有面向 Windows、Linux 和 macOS 的独立压缩包。

## 入门示例

```bash
# 不用真车
caruspex_cli read --demo

# 先找端口，再读取故障和就绪状态
caruspex_cli ports
caruspex_cli read --port COM5

# Wi-Fi 适配器，以及用网线连接的 BMW
caruspex_cli read --tcp 192.168.0.10
caruspex_cli ecus --enet auto

# 生成德语的 PDF 报告
caruspex_cli report --port COM5 --lang de report.pdf
```

在 Linux 上端口叫 `/dev/ttyUSB0`，在 macOS 上叫 `/dev/cu.usbserial-...`。

## 更多示例

```bash
# 实时数据存为 CSV：发动机转速、车速和冷却液温度，每秒两次，持续一分钟
caruspex_cli log --port COM5 --pids 0C,0D,05 --every 500 --seconds 60 drive.csv

# 供其他程序使用
caruspex_cli read --port COM5 --json

# 不接车测试 KKL 线，然后扫描一辆老款大众
caruspex_cli kklcheck --port COM3
caruspex_cli kkl --port COM3
caruspex_cli kkl --port COM3 --address 01 --groups 1,2,3

# 某款车型的厂家数值
caruspex_cli custom --pack "obdb:toyota prius 2018"

# 录制一次会话，以后回放
caruspex_cli read --port COM5 --record session.jsonl
caruspex_cli read --replay session.jsonl

# 把录制文件变成演示用的车
caruspex_cli pack-from-recording session.jsonl -o mycar.json
caruspex_cli read --demo-pack mycar.json

# 问题报告，或包含问题报告的 issue 正文
caruspex_cli read-report issue.txt
caruspex_cli read-report issue.txt -o case.jsonl

# 卡车
caruspex_cli j1939 --port COM5
```

## 全部命令和选项

以下是 `caruspex_cli help` 的输出：

```text
{{cli-usage}}
```

## 须知

- `clear` 和 `j1939 --clear` 只有在您回答 `y` 之后才会清除故障存储器。在脚本中可用 `--yes` 跳过询问。请先阅读[清除会有什么后果](Faults-and-what-to-do.md#clearing-faults)。其他所有命令都只读取；使用 `mcp` 时，清除必须事先获得允许。
- `caruspex_cli mcp` 是给 [AI 程序](AI-programs.md)用的。在终端里它只会等待。
- 当 `status` 和 `misfires` 无法读取时，`ecus --json` 会为它们给出 `null` 并附上原因。
- `-v` 会隐藏 VIN、序列号和地址，所以它输出的行可以直接贴出来。加上 `--include-vin` 则全部显示。
- `log` 从不覆盖已有文件。
- 当标准输出上是 `--json` 或 CSV 时，`-v` 的信息行会输出到错误输出。
- `--did` 需要配合 `--ids`，`--groups` 需要配合 `--address`。

## 退出码

| 代码 | 含义 |
|---|---|
| 0 | 一切正常 |
| 1 | 命令或选项错误，或 `log` 的目标文件已存在 |
| 2 | 无法打开端口或建立连接 |
| 3 | 适配器或控制单元没有应答，或者扫描时没能问到所有单元 |
| 4 | 车辆对这个请求没有给出答复 |
| 5 | `log` 因连接丢失而结束，或报告无法写入 |

## 应用的启动选项

应用本身也有选项。`caruspex --help` 会列出它们。

| 选项 | 作用 |
|---|---|
| `--demo` | 连接演示车辆 |
| `--port <port\|auto>`, `--tcp <host:port>`, `--bluetooth <address\|auto>`, `--enet <address\|auto>`, `--can <spec>` | 启动时连接 |
| `--replay <file.jsonl>` | 回放一段录制 |
| `--report <file>` | 连接后生成报告，然后退出 |
| `--page <name>` | 打开指定页面，例如 `faults` 或 `live` |
| `--mode <beginner\|pro>`, `--language <code>`, `--theme <dark\|light>` | 仅对本次运行生效 |
| `--shot <file.png>`, `--size <WxH>` | 保存窗口截图，然后退出 |
