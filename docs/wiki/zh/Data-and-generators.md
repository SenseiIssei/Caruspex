<!-- en: bbd42c89 -->
# 数据与生成器

Caruspex 的知识存放在文本文件里。Python 脚本把它们转成 Rust 表，编进程序。**绝不要编辑 `generated` 文件夹里的文件**：请修改它的来源并运行生成器。CI 会比对两者。

| 数据 | 来源 | 生成器 |
|---|---|---|
| 故障码、原因、检查方法 | `tools/dtc/` | `tools/gen_dtc.py` |
| 车型、诊断接口位置 | `data/vehicles/`, `data/obd_sockets.csv` | `tools/gen_vehicles.py` |
| 控制单元地址 | `data/ecus/` | `tools/gen_ecus.py` |
| 厂家数值包 | `data/pids/` | `tools/gen_pids.py` |
| 来自 OBDb 和 opendbc 的数值 | `data/obdb/`, `data/opendbc/` | `tools/gen_obdb.py`, `tools/gen_opendbc.py` |
| 发动机代号 | `data/engines/` | `tools/gen_engines.py` |
| VIN 中的厂家代码 | `data/wmi/` | `tools/gen_wmi.py` |
| 尺寸 | `data/dimensions_manual.csv`, `data/wikidata/`, `data/rdw/` | `tools/gen_dimensions.py` |
| 汽车的中文、日文和韩文名称 | `data/names/` | `tools/gen_names.py` |
| 3D 视图用的车身造型 | `data/shapes/` | `tools/gen_shapes.py` |
| 召回 | 主管机构 | `tools/gen_recalls.py` |
| 已测试车辆 | `data/tested.json` | `tools/readme_languages.py` |

每个文件的列说明写在其生成器的开头。

## 数据规则

- **每一行都需要来源**，而且来源必须是自由的：公有领域、CC0、CC BY、CC BY-SA 或宽松许可证。
- 不取用任何来自厂家软件、付费数据库、付费标准、论坛、泄露文档或 GPL 项目的内容。
- 只取事实，不取措辞。文本是 Caruspex 自己写的。
- CC BY-SA 许可的数据放在单独的文件夹里，并附上许可证。
- 错误的公式比没有公式更糟。来源不可靠时，就不要收录这个数值。

所有查阅过的来源，包括不能用的，都列在 [docs/code-sources.md](../code-sources.md) 中。

## 网络

生成器离线工作。只有带 `--fetch` 的会从来源下载到 `.cache` 文件夹。每月有一个工作流到各来源查看更新，并提交一个 issue。
