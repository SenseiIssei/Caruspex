<!-- en: 7be16d1a -->
# 发布流程

版本只由我，也就是维护者来发布。本页说明过程，好让你知道安装包是从哪里来的。

1. `bash tools/release.sh <version>` 准备一个分支：版本号、德语和英语的更新日志、全部检查、安装包、冒烟测试和新截图。它不发布任何东西。
2. 这个分支像其他改动一样变成 pull request。
3. 合并之后我推送标签 `v<version>`。只有标签才会启动发布。
4. CI 在 Windows、Linux 和 macOS 上构建安装包，逐个安装并启动。
5. 发布任务会等待依赖审计和各种 sanitizer。它检查版本号、给更新包签名，并连同校验和、构建来源证明和物料清单一起发布全部内容。
6. Android 应用在单独的任务中签名。iPhone 应用提交到 TestFlight。

pull request 和分叉仓库永远看不到签名密钥。

## 用户由此得到什么

- 更新器只接受用内置于应用的两个密钥之一签名的安装包。
- 任何人都可以验证文件，见[更新与验证下载](Updates-and-verifying-downloads.md)。

所有版本的更新日志在 [changelog](../../changelog)，检查清单在 [docs/cra/release-checklist.md](../cra/release-checklist.md)。
