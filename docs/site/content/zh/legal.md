# 安全、商标与许可证

## 安全与责任

Caruspex 是一个免费的业余项目，正如 [MIT 许可证](https://github.com/SenseiIssei/Caruspex/blob/main/LICENSE) 所述，不提供任何担保。使用风险由你自行承担。

- 切勿在驾驶时操作。请在停车时完成设置；实时数据可以由乘客查看。
- 清除故障、执行器测试和基本设定会让车辆执行某些动作。Caruspex 在每一项之前都会询问；只能在车辆停稳并固定后进行，并且只能用于你有权操作的车辆。
- Caruspex 不能代替修理厂。故障码指出的是症状，不一定是原因。制动、安全气囊、转向以及一切与安全相关的部分都应交给受过培训的专业人员。
- 清除不等于修好。清除的故障和被重置的就绪监测项可能导致排放检测或车辆年检不通过。
- Caruspex 不会修改里程、防盗器、钥匙、排放控制或行驶记录仪，本项目也不接受添加这类功能的贡献。篡改里程表、排放控制或行驶记录仪在许多国家是违法的。

## 商标

汽车厂家、车型、适配器、程序和标准的名称（例如 Volkswagen、Audi、BMW、Mercedes-Benz、Tesla、OBDLink、ELM327、VCDS 或 ISTA）是其各自所有者的商标。提到它们只是为了说明 Caruspex 能配合哪些车辆、适配器和接口使用。Caruspex 是一个独立项目，与任何汽车厂家、适配器厂家或软件供应商均无关联，也未获得其认可或赞助。应用和本仓库不使用这些公司的标志。

## 许可证与来源

代码采用 MIT 许可证，见 [LICENSE](https://github.com/SenseiIssei/Caruspex/blob/main/LICENSE)。程序中包含的库及其许可证列在 [THIRD_PARTY_NOTICES.md](https://github.com/SenseiIssei/Caruspex/blob/main/THIRD_PARTY_NOTICES.md) 中；应用在设置中显示它们。内置于程序中的数据：

- 约 640 款车辆的厂家数据，转换自 [OBDb](https://github.com/OBDb)，与 OBDb 一样采用 CC BY-SA 4.0：与代码分开存放在 [data/obdb](https://github.com/SenseiIssei/Caruspex/blob/main/data/obdb)，附有许可证和来源列表（[ATTRIBUTION.md](https://github.com/SenseiIssei/Caruspex/blob/main/data/obdb/ATTRIBUTION.md)）。
- CAN 信号定义来自 [opendbc](https://github.com/commaai/opendbc)（comma.ai）和 [model3dbc](https://github.com/joshwardell/model3dbc)，MIT 许可证（[data/opendbc](https://github.com/SenseiIssei/Caruspex/blob/main/data/opendbc)、[data/tesla](https://github.com/SenseiIssei/Caruspex/blob/main/data/tesla)）。
- 现代 Ioniq 和 Kona、起亚 e-Niro、日产 Leaf 及雷诺 Zoe 的电池数值依据 OBDb（CC BY-SA 4.0，这些数据包也采用此许可）、[Open Vehicle Monitoring System](https://github.com/openvehicles/Open-Vehicle-Monitoring-System-3) 和 [evDash](https://github.com/nickn17/evDash)（均为 MIT）：[data/pids](https://github.com/SenseiIssei/Caruspex/blob/main/data/pids)（[ATTRIBUTION.md](https://github.com/SenseiIssei/Caruspex/blob/main/data/pids/ATTRIBUTION.md)）。
- 发动机代号来自维基百科条目，CC BY-SA 4.0（[data/engines](https://github.com/SenseiIssei/Caruspex/blob/main/data/engines)，每行都注明条目和版本）。
- VIN 厂家代码已对照 [NHTSA vPIC](https://vpic.nhtsa.dot.gov)（公有领域）和 [Wikidata](https://www.wikidata.org)（CC0）核实；只有 [维基教科书上的 WMI 列表](https://en.wikibooks.org/wiki/Vehicle_Identification_Numbers_%28VIN_codes%29/World_Manufacturer_Identifier_%28WMI%29) 才有的代码采用 CC BY-SA 4.0，单独存放在 [data/wmi](https://github.com/SenseiIssei/Caruspex/blob/main/data/wmi)。
- 车辆尺寸来自 [维基数据](https://www.wikidata.org) / [RDW Open Data](https://opendata.rdw.nl)，CC0。
- 品牌和车型的中文、日文和韩文名称来自 [维基数据](https://www.wikidata.org)，CC0；繁体字和简体字的对应关系来自 [Unihan 数据库](https://www.unicode.org/reports/tr38/)，Unicode License V3。
- 采用 SIL Open Font License 1.1 的字体：JetBrains Mono（[OFL.txt](https://github.com/SenseiIssei/Caruspex/blob/main/resources/fonts/OFL.txt)）、Inter（[OFL-Inter.txt](https://github.com/SenseiIssei/Caruspex/blob/main/resources/fonts/OFL-Inter.txt)）、Plus Jakarta Sans（[OFL-PlusJakartaSans.txt](https://github.com/SenseiIssei/Caruspex/blob/main/resources/fonts/OFL-PlusJakartaSans.txt)）。
