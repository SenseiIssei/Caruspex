<!-- en: c79a2a32 -->
# 编辑本 wiki

本 wiki 由仓库中的 [docs/wiki](../wiki) 文件夹生成。**不要在网页界面中编辑**：下次更新会覆盖你的修改。请改为提交 pull request，或者[告诉我](Reporting-a-problem.md)哪里不对。

## 页面怎么写

- 文件名就是标题：`Health-check.md` 变成 "Health check"。第一行以标题形式重复它。
- 链接用相对路径：`Glossary.md#adapters` 指向页面，`../ARCHITECTURE.md` 指向文档，`../screenshot-live.png` 指向图片。
- 别处已有的数字不要手工录入。用双大括号的占位符从源码中取值，见 [tools/wiki.py](../../tools/wiki.py) 中的 `FACTS`。
- 每个页面都要列在 `_Sidebar.md` 中。
- 描述已发布的版本，只写属实的内容，并说明哪些没有测试过。

## 其他语言

每种语言有一个文件夹，文件名相同，例如 `docs/wiki/de/Health-check.md`。这些页面的标题相同、顺序一致，链接与英文页面完全一样，锚点也包括在内。第一行保存所依据的英文页面的指纹：

```bash
python tools/wiki.py --stamp de/Health-check.md
```

之后英文页面一旦改动，译文顶部就会出现提示，直到有人更新它。

## 检查

```bash
python tools/wiki.py --check
python tools/wiki.py --out target/wiki
```

第一条命令查找死链接、缺失页面和错误名称。第二条把成品页面写出来供你查看。合并之后，工作流 [wiki.yml](../../.github/workflows/wiki.yml) 会把它们复制到这里。
