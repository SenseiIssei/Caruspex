<!-- en: df928ceb -->
# Caruspex

**Caruspex 读取车里存储的信息，并用大白话解释给你听。** 它是一款免费的诊断软件，适用于汽车、摩托车和卡车：把适配器插到诊断接口上，连接，就能看到故障、故障的含义、紧急程度以及下一步该做什么。它运行在 Windows、Linux、macOS 和 Android 上，支持 20 种语言，不需要账号，没有广告，也不需要联网。iPhone 版应用正在测试中。

本 wiki 对应版本 **{{version}}**。

<img src="../screenshot-overview.png" alt="Caruspex 的起始页，显示演示车辆" width="800">

## 适合谁用

- **车主**：想在开去修理厂之前弄明白某个警告灯是什么意思。
- **买二手车的人**：想看看刚清除过的故障存储器背后藏着什么。
- **动手修车的爱好者**：需要实时数据、所有控制单元，以及老款大众集团车型的测量数据块。
- **开发者**：想要一个用 Rust 编写的开源诊断核心、一个命令行工具，或者免费的汽车数据。

## 从哪里开始

| 我想…… | 页面 |
|---|---|
| 安装软件 | [安装](Installation.md) |
| 知道该买哪个适配器 | [选择适配器](Choosing-an-adapter.md) |
| 第一次连接我的车 | [首次连接](First-connection.md) |
| 不用真车先看看 | [演示车辆](Demo-car.md) |
| 弄懂一个故障码 | [故障与处理办法](Faults-and-what-to-do.md) |
| 知道我的车是否受支持 | [车型与支持范围](Vehicles-and-coverage.md) |
| 解决连不上的问题 | [故障排查](Troubleshooting.md) |
| 在脚本里使用 | [命令行](Command-line.md) |
| 构建或修改它 | [构建与测试](Building-and-testing.md) |

## 本 wiki 的全部内容

{{map}}

## 请先读这里

- **目前只在少数几辆真车上试过。** Caruspex 的大部分功能是用模拟的控制单元测试的。真正试过的车都列在[已测试车辆](Tested-cars.md)里，你从自己车上发来的报告会很有帮助。
- **Caruspex 以读取为主。** 它能在车上改什么、哪些事绝对不做，见[安全与限制](Safety-and-limits.md)。
- **开车时绝对不要操作。** 请在停车状态下设置好。

## 其他去处

- [下载最新版本](https://github.com/SenseiIssei/Caruspex/releases/latest)
- [文档网站](https://senseiissei.github.io/Caruspex/en/index.html)，有 18 种语言
- [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html)，适用于 Chrome 和 Edge 的原型版，无需安装
- [故障码数据库](https://senseiissei.github.io/Caruspex/en/dtc/index.html)，每个通用故障码一页
- 有问题：[在讨论区提问](https://github.com/SenseiIssei/Caruspex/discussions/new?category=questions-and-help)，或写邮件到 [dev@senseiissei.dev](mailto:dev@senseiissei.dev)
