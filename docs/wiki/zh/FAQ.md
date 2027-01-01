<!-- en: 269796c5 -->
# 常见问题

### Caruspex 要花钱吗？

不收费。它是采用 MIT 许可证的自由软件，没有广告，无需账号，也没有付费附加功能。

### 我该买哪个适配器？

对大多数人来说，带 FTDI 或 CH340 芯片的 USB ELM327，或者一个 OBDLink。用 iPhone 的话必须是低功耗蓝牙、Wi-Fi 或 OBDLink MX+。见[选择适配器](Choosing-an-adapter.md)。

### 我的车能用吗？

几乎所有带 OBD-II 的车都能用。怎样进一步确认，见[车型与支持范围](Vehicles-and-coverage.md)。

### 在我的车上测试过吗？

很可能还没有。真正试过的车都列在[已测试车辆](Tested-cars.md)里。

### Caruspex 会弄坏我的车吗？

读取不会改变任何东西。少数会改变东西的操作会先询问，见[安全与限制](Safety-and-limits.md)。

### 它能编码、刷写、改里程或者匹配钥匙吗？

这个版本不能编码。刷写、改里程和匹配钥匙：绝不，见[它绝不做的事](Safety-and-limits.md#what-it-never-does)。

### 有 iPhone 版应用吗？

正在测试中，还没有上架 App Store。见[手机和平板](Phones-and-tablets.md#iphone-and-ipad)。

### 需要联网吗？

不需要。故障文本、车型目录和召回信息都已内置。只有检查更新会用到互联网，而且要在你回答“是”之后。问题报告只有在你发送时才会发出。只有在行车电脑中选择了国家，才会获取平均油价。

### Caruspex 会把我的数据发到别处吗？

它自己不会，见[隐私](Privacy.md)。

### AI 能读取我的车吗？

能，前提是你自己设置好。它能做什么、答案发给谁，见 [AI 程序](AI-programs.md)。

### 为什么我的适配器显示 2.1 版，却还是不行？

很多便宜适配器声称的版本比实际的新。**适配器** 页面会显示你的适配器到底能做什么。

### 为什么清除后故障又出现了？

因为原因还在。清除不等于修好，见[故障与处理办法](Faults-and-what-to-do.md#clearing-faults)。

### 适配器可以一直插着吗？

最好不要。很多适配器一直在耗电，可能把 12 V 蓄电池耗光，而且开放的蓝牙或 Wi-Fi 适配器可能被附近的人使用。

### 有浏览器版吗？

[Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html) 是适用于 Chrome 和 Edge 的原型版，可以读取和清除故障码。

### 我能在我的修理厂或自己的程序里使用 Caruspex 吗？

可以，MIT 许可证允许。部分数据有自己的许可证，见[数据来源与许可证](Data-sources-and-licences.md)。

### 我能帮什么忙？

发一份[测试报告](Tested-cars.md#add-your-car)、改进[翻译](Translations.md)、提交[错误报告](Reporting-a-problem.md)或者贡献[代码](Building-and-testing.md)。
