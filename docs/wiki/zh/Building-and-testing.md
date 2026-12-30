<!-- en: 210e3d1b -->
# 构建与测试

完整指南在 [CONTRIBUTING.md](../../CONTRIBUTING.md)。本页帮你上手。

## 需要准备什么

- Rust {{rust}} 或更新版本，带 `rustfmt` 和 `clippy`
- Node 26 和 npm
- 工具脚本需要 Python 3.12（只用标准库）；在 Windows 上请用 `py -I` 代替 `python`
- Linux：`sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config`
- Windows：WebView2 运行时，Windows 10 和 11 自带

## 第一次构建

```bash
git clone https://github.com/SenseiIssei/Caruspex.git
cd Caruspex
npm --prefix app ci
npm --prefix app run build
cargo run -p caruspex-app -- --demo
```

界面会编进应用里，所以在第一次运行 `cargo` 命令之前，以及改过 `app/src` 之后，都要先构建界面。

## 开发过程中

| 命令 | 得到什么 |
|---|---|
| `npm --prefix app run dev:app` | 带热重载的应用 |
| `npm --prefix app run dev` | 只有界面，在浏览器中打开 `http://localhost:5287/?demo` |
| `cargo run -p caruspex-cli -- read --demo` | 连接演示车辆的命令行工具 |
| `python tools/mock_elm327.py --can` | 位于 `127.0.0.1:35000` 的模拟适配器 |

测试时请用单独的车库，免得弄乱你自己的：把 `CARUSPEX_GARAGE` 设为一个文件，或把 `CARUSPEX_PROFILE_DIR` 设为一个文件夹。

## 测试

任何测试都不需要汽车或适配器。

```bash
cargo test --workspace
npm --prefix app test
```

pull request 必须通过的所有检查，用一条命令就能离线运行：

```bash
bash tools/check_all.sh
```

某项失败后它会继续执行，最后把所有失败项列出来。CI 在 Windows、Linux 和 macOS 上运行同样的检查，并构建安装包。

## 你的 pull request

1. 一个修复或一个功能，目标分支为 `main`。
2. 说明改了什么、为什么改、怎么测试的：演示车辆、录制文件还是真车。
3. 遵守[代码风格与安全规则](Code-style-and-safety-rules.md)。
4. 你的贡献以 MIT 许可证发布。
