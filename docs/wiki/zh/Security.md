<!-- en: 1dedbbbb -->
# 安全

## 报告安全漏洞

请**不要**发在公开的 issue 里。请使用 GitHub 上的[私密表单](https://github.com/SenseiIssei/Caruspex/security/advisories/new)。只有我能看到。德语和英语都可以。该写什么、之后会发生什么，见[安全策略](../../SECURITY.md)。

汽车或适配器自身的漏洞，应由其厂家处理。

## 什么在保护你

- 只有带两个密钥之一的有效签名，更新才会安装。
- 程序不向网络开放任何端口，也不运行来自文件或互联网的代码。
- 你自己的请求和手动输入的命令要经过一份只放行读取操作的清单。
- 每个发布版本都可以[验证](Updates-and-verifying-downloads.md#checking-a-download-by-hand)。
- 依赖项在每次变动时以及每周都会对照公开的已知漏洞清单检查。

## 你能做什么

- 只从[发布页面](https://github.com/SenseiIssei/Caruspex/releases)下载。
- 只打开你信任的人给的录制文件、数值列表和 3D 模型。
- 用完后拔掉适配器。很多适配器对附近任何人都是开放的。
- 保持 Caruspex 为最新版。只有最新版本会得到修复。

## 《网络韧性法案》（Cyber Resilience Act）

Caruspex 是自由软件，不以此营利，由个人开发。按我对这部欧盟法律的理解，它因此不属于投放市场的产品，其义务也不适用。我还是遵循了其中许多要求。没有 CE 标志，也不承诺提供支持。这不是法律意见。

| 文档 | 内容 |
|---|---|
| [适用范围](../cra/scope.md) | 为什么该法目前不适用 |
| [风险评估](../cra/risk-assessment.md) | 可能出什么问题以及如何应对 |
| [要求](../cra/requirements.md) | 每一项要求及其在代码中的对应位置 |
| [支持](../cra/support.md) | 可以期待什么、不能期待什么 |
| [用户信息](../cra/user-information.md) | 法律要求提供的信息 |
| [应急计划](../cra/incident.md) | 出事时的处理步骤 |
