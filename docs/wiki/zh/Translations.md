<!-- en: 0da638ac -->
# 翻译

Caruspex 支持 20 种语言：阿拉伯语、希伯来语、中文（简体和繁体）、捷克语、荷兰语、英语、法语、德语、印地语、印度尼西亚语、意大利语、日语、韩语、波兰语、葡萄牙语、俄语、西班牙语、土耳其语和乌克兰语。如果你的语言里某段文字听起来别扭，请告诉我。不需要是开发者。

## 修改一段文字

1. 在 `translations/<code>/` 中找到它。相同 id 的英语原文在 `translations/source/` 中。
2. 界面较新的文本在 `app/src/i18n/new-texts/`，同一段文本的所有语言放在一起。
3. 只改文字，不要改 id，然后提交 pull request。或者[提交 issue](Reporting-a-problem.md)，附上旧文本和更好的文本。

繁体中文没有单独的文件夹：构建时用 `translations/zh-Hant.txt` 里的词语对照，从简体文本生成。如果某个词不对，请在那里改正对应的一对。

## 规则

- 保留 `%1` 和 `%n` 之类的占位符、换行、故障码，以及 OBD、ELM327、UDS 之类的名称。
- 用你们国家维修师傅会用的说法，朴实、友好。
- 不用长破折号。用逗号、冒号或普通连字符。

完整指南是 [TRANSLATING.md](../../translations/TRANSLATING.md)。

## 给开发者

德语和英语直接写在代码里，Rust 中写成 `l("German", "English")`。英语文本就是键，所以改动它会丢失它的译文。

```bash
python tools/i18n_rust.py              # 缺哪些文本
python tools/i18n_rust.py --strict     # 只要有语言缺文本就失败
```

## 网站和 wiki

网站在 `docs/site/content/<code>/`，本 wiki 在 `docs/wiki/<code>/`，见[编辑本 wiki](Editing-this-wiki.md)。新增一种语言会牵涉很多地方，所以请先提交一个 issue。
