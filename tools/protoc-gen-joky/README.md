# Protobuf 代码生成

给标准 `protoc` 提供 `protoc-gen-joky` 插件。生成 Joky 源码需要使用含 `joky/protobuf` 的编译器。可选的 Godot 4 后端生成 GDScript。运行生成后的程序只用对应语言运行时。插件采用 Google 的描述符和插件协议。[线格式规范](https://protobuf.dev/programming-guides/encoding/)

## 从 .proto 生成代码

安装 `protoc` 和 Python 3。下例假设工具链解压在 `~/.local/opt/joky`。激活虚拟环境后，将工具链的 `bin` 加入 PATH。

```sh
toolchain="$HOME/.local/opt/joky"
python3 -m venv ~/.venvs/joky-protobuf
. ~/.venvs/joky-protobuf/bin/activate
python -m pip install -r "$toolchain/share/joky/protoc-gen-joky/requirements.txt"
export PATH="$toolchain/bin:$PATH"
```

使用源码检出时，在同一虚拟环境中安装 `tools/protoc-gen-joky/requirements.txt`，将源码里的 `tools/protoc-gen-joky` 目录加入 PATH。然后在包含协议文件的业务项目目录中生成代码。

```sh
mkdir -p generated/server generated/client
protoc -I proto --joky_out=generated/server proto/zone.proto
protoc -I proto --joky_out=godot:generated/client proto/zone.proto
```

每个输入文件生成一个同名模块。Godot 目标还会在同一目录生成共用的 `protobuf_wire.gd`。
Joky 的记录用公开字段构造，`value.encode()` 返回 `Array<UInt8>`，`Message.decode(&bytes[..])` 返回 `Option<Message>`。GDScript 用 `Schema.Message.new()` 构造，解码失败返回 `null`。消息编号和 TCP 分帧由应用协议定义。

## 模式与兼容性

- 支持 proto3 顶层消息、隐式存在性的单值标量（包括字符串与字节串）和枚举。顶层枚举值生成常量，字段按带符号的 32 位整数存储以保留未知枚举值。模块路径各段使用标识符。
- 字段缺省值按 proto3 规则省略。解码接受乱序、重复标量（取末值）以及未知字段（跳过并丢弃）。检查 varint 溢出、读越界、长度前缀、非法标签和 UTF-8。未知 group 的嵌套深度上限为 64。
- Godot 的整数是有符号 64 位数，`uint64` 保留同一组 64 位。写入 32 位字段时应使用该字段类型的数值范围。Godot 的 `String` 无法往返嵌入的 U+0000，遇到这种文本解码会失败。需要传任意字节时用 `bytes`。
- 当前生成器对消息类型字段、嵌套声明、`repeated`、`map`、`oneof`、显式 `optional` 和服务定义报错。Joky 记录仍受编译器的类型与函数规模限制。

在 Joky 仓库运行 `python tools/protoc-gen-joky/tests/test_plugin.py` 可用官方 `protoc` 编码的样本核对两种生成目标，覆盖标量边界、截断、未知字段和不支持的模式。设置 `JOKY` 和 `GODOT_BIN` 可指定可执行文件，默认从 PATH 查找 `joky` 和 `godot`。
