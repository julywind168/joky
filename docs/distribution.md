# 发行包安装与打包

## 用户：安装完整发行包

在 [Releases](https://github.com/julywind168/joky/releases) 选择与操作系统和 CPU 架构匹配的
`joky-<version>-<target>.tar.gz` 与对应 `.sha256` 文件。没有附件时，按
[README](../README.md#安装与产物) 从源码安装。

将这两个文件放在同一个目录，先运行 `shasum -a 256 -c <下载文件名>.sha256`，
确认结果为 `OK` 后解压。macOS arm64 的 target 为 `aarch64-apple-darwin`，
Linux x86_64 为 `x86_64-unknown-linux-gnu`；Linux 包不是静态 musl 包，
发行说明应注明构建系统与最低运行环境。

将解压后的整个目录放到你选择的固定位置，并把其中的 `bin` 加入 PATH。
例如目录放在 `~/.local/opt/joky` 后：

```sh
export PATH="$HOME/.local/opt/joky/bin:$PATH"
joky --version --verbose
```

不要只移动 `bin/joky`：AOT 链接需要旁边安装布局中的 `lib/joky/libjoky.a`。
可选的 `bin/protoc-gen-joky` 支持 Joky 和 Godot 4 输出。使用生成器时安装系统 `protoc`，在 Python 3 虚拟环境中安装包内的 `share/joky/protoc-gen-joky/requirements.txt`。安装与生成命令见[插件说明](../tools/protoc-gen-joky/README.md)。
包内还有 `include/joky/`、`share/licenses/joky/` 和
`share/doc/joky/`（示例、离线 HTML）。在终端保存一个 `hello.jk`：

```joky
fn main() {
    println("Hello, world!")
}
```

执行安装自检：

```sh
joky run hello.jk
joky run --interpreter hello.jk
joky build hello.jk -o hello
./hello
```

三次运行均应输出 `Hello, world!`。`build` 需要系统 `cc`；macOS 可安装 Xcode Command Line Tools，
Linux 可安装发行版的 C 编译器和链接工具。缺少 runtime 时请恢复完整目录，或用
`JOKY_RUNTIME` 指向同版本 `libjoky.a`。`joky: command not found` 时检查 PATH 并重开终端。

升级前先看[更新记录](../CHANGELOG.md)与[兼容政策](compatibility.md)，尤其是源码、CLI 与嵌入 API 的迁移事项。
升级时解压到新目录，完成自检后更新 PATH／编辑器路径；CLI、runtime 与头文件一起更新，保留旧目录即可回退。
卸载时删除专用安装目录并移除对应 PATH 设置，不要删除整个 `~/.local`。
安装失败可通过[问题反馈入口](../SUPPORT.md)提交版本、平台与完整错误。

## 维护者：发布官网与在线标准库

[官网](https://julywind168.github.io/joky/)与[标准库文档](https://julywind168.github.io/joky/std/)
由 [GitHub Pages 工作流](https://github.com/julywind168/joky/actions/workflows/pages.yml)发布。
推送到 `main` 或手动运行工作流时，用 Rust 1.99.0 构建 Debug CLI，执行
`joky doc -o target/site`，再上传静态产物；此流程不运行全量测试或 Release 验收。
首页源文件位于 `sites/joky-home/public/`，标准库页面从同一提交内嵌的源码生成。

本地预览可执行 `cargo run --locked -- doc -o target/site`，然后用静态服务器打开
`target/site/`。链接使用相对路径，适配 GitHub Pages 的 `/joky/` 项目路径与离线文档。
首次部署需在仓库 Settings → Pages 中选择 **GitHub Actions** 作为构建来源；
发布结果与地址以工作流的 `github-pages` deployment 为准。

## 维护者：生成与验证发行包

日常平台证据来自 [CLI smoke](https://github.com/julywind168/joky/actions/workflows/ci.yml)：
macOS arm64 和 Linux x86_64 以 Debug 完整安装工具链，在仓库外执行初始化、检查、格式化与三后端冒烟流程，
保留环境日志与 job summary。该工作流不运行全量测试，也不代替下面的 Release 打包与发布验收。
相同的有限检查可对已安装工具链调用 `scripts/smoke-toolchain.sh /absolute/path/to/joky`。

VS Code 扩展单独分发为 `joky-<version>.vsix`，安装步骤见[扩展说明](../editors/vscode/README.md)。
**VS Code extension** 工作流在相关 push / PR 和手动运行时打包并保存 `joky-vscode` artifact；
已发布 GitHub Release 会触发同一工作流，把对应源码版本的 VSIX 与 `joky-vscode-SHA256SUMS` 附加到该 Release。
首次运行前下载入口可能没有产物。该工作流不创建 Release，也不发布 Marketplace。

从仓库任意位置调用 `scripts/package.sh`（仓库外使用脚本的完整路径），
它使用当前 host target、锁定的 Cargo 依赖和 Release 构建，输出到 `target/dist/`。
打包还需要 Python 3，用于收集锁定的生产与构建依赖许可文本，保存为
`share/licenses/joky/THIRD_PARTY_NOTICES.txt`；开发测试依赖不包含在这份清单中。
可传入输出目录；已有同名包时拒绝覆盖。

```sh
./scripts/package.sh
```

开发中验证安装与打包逻辑，使用 Debug，包名带 `-debug`：

```sh
./scripts/package.sh --debug /tmp/joky-packages
```

包内 CLI 和 runtime 来自同一次构建，包含 SHA-256 校验文件。脚本不上传、不创建 Release。
GitHub 的 **Build distributions** 手动工作流在 macOS arm64 和 Linux x86_64
生成 Release 包，校验解包后的三种运行路径，然后保存为 Actions artifacts。
上传前还执行浮点到窄整数转换、GCC AOT 字符串互操作及信号管道关闭回归，
并各重复 20 次信号订阅和 Reactor 同步测试；这两组平台回归不替代完整发布验收。
Runner 标签与架构按 [GitHub 官方列表](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)选择。
这些 artifacts 需下载并经过发布验收后，才能作为 GitHub Release 附件发布。
工作流尚未执行时，不把目标平台列为本次发行已验证。

本地下载 Artifacts 较慢时，可在创建 tag 和草稿 Release 后，手动运行
[Attach release assets](https://github.com/julywind168/joky/actions/workflows/release-assets.yml)，
填写 tag 与 **Build distributions** 的运行 ID。工作流只接受相同提交且已成功的构建，
校验两平台包的 SHA-256，并对解包后的 Linux Release 工具链执行版本检查和安装冒烟，
然后把四个 CLI 包／校验文件附加到草稿。它不会创建或公开 Release；发布验收完成后再发布草稿。

打包与 smoke 检查不替代发布验收。按 [AGENTS.md](../AGENTS.md#按改动范围验证)
执行明确要求的 Release 验收，并在发布说明记录版本、commit、工具链、平台和验证范围。
第三方依赖保留各自许可证；发布前还需核对随二进制分发的依赖许可与 notices。
