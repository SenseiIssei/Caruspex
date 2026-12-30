<!-- en: dc3e4280 -->
# 添加数据和适配器

这里是最常见改动的简要说明。完整说明在 [CONTRIBUTING.md](../../CONTRIBUTING.md#common-changes-step-by-step)。还没有写代码？发一份注明来源的[报告](Reporting-a-problem.md)也一样有帮助。

## 添加车型

1. 在 `data/vehicles/` 中对应的文件里加一行，每一代车型一行，最后一列写明来源。新品牌要先加到 `brands.csv`。
2. 如果你知道诊断接口的确切位置，把它加到 `data/obd_sockets.csv`。
3. 运行生成器和测试：

```bash
python tools/gen_vehicles.py
python tools/gen_shapes.py
python app/scripts/extract-catalog.py
cargo test -p caruspex-vehicles
```

## 添加故障码

1. 通用故障码在 `tools/dtc/generic.py` 和 `extended.csv`，厂家故障码在 `brand_codes.csv` 和 `brands.py`。
2. 写明来源。有两个独立来源的故障码才算 *confirmed*，否则为 *single*，应用也会这样标明。
3. 运行 `python tools/gen_dtc.py`。新文本需要所有语言，见[翻译](Translations.md)。

## 添加控制单元

在 `data/ecus/` 中该品牌的文件里加一行，写上地址、德语和英语名称以及来源。运行 `python tools/gen_ecus.py`。如果向该单元发请求可能触发车辆报警器，请在 `alarm` 列中标记。

## 添加厂家数值

在 `data/pids/` 中放一个 CSV，格式同应用 Torque，另外多几列。每个数值都要注明来源。运行 `python tools/gen_pids.py`，然后在一段录制上试用这个数据包：

```bash
cargo run -p caruspex-cli -- custom --replay session.jsonl --pack <id>
```

`data/obdb/` 和 `data/opendbc/` 中的数值来自其他项目，请到那里去修正。

## 添加适配器

1. 通向 ELM327 的新方式，在 `caruspex-link` 中实现 `Transport`。K-Line 线缆实现 `ByteStream`。网络接口或 CAN 接口放进 `caruspex-net`，最终要表现得像一个 ELM327 那样应答。
2. 用该设备的模拟实现进行测试。
3. 在 worker 中添加任务，加一个命令，并在“连接”页面加上选项。
4. 在网站和本 wiki 中写好文档，并把它加到测试报告表单里。

## 添加已测试车辆

在 `data/tested.json` 中加一条，写上公开报告的编号。然后运行 `python tools/readme_languages.py`。
