# 语言与内置模块

本文描述已实现的语言子集。运行命令见 [README](../README.md)，
嵌入与 ABI 约束见 [架构说明](architecture.md)。
目标语法和完整类型系统另见 [语法与类型系统设计草案](syntax.md)，
其中尚未实现的规则不改变本文描述的当前行为。

## 声明属性与效果标注

| 形式 | 作用 | 示例 |
| --- | --- | --- |
| `#name` / `#name(...)` | 放在声明前，指定派生、状态、调度或布局等属性 | `#derive(Clone)`、`#state`、`#every(1s)`、`#repr(C)` |
| `@name` | 放在函数签名中，标注挂起效果或借用约束 | `@suspends`、`@noescape` |

属性只允许用于各自支持的声明；`#` 与 `@` 不能互换。普通和非 pub 函数的挂起效果仍须显式标注。

## 注释

源码使用 UTF-8。文件开头可有一个 BOM，词法分析跳过它，诊断的字节范围仍相对于原文件。
LF、CRLF 和单独的 CR 都算一次换行，用于结束行注释、分隔表达式和定位错误。`fmt` 保留 BOM 和原有换行符的风格。
代码、注释及字面量中直接出现 Unicode 双向控制字符（`Bidi_Control`）会报错。需要相应的运行时字符时，在普通字符串或字符字面量中使用 Unicode 转义，例如 `"\u{202E}"`。
垂直制表符（U+000B）、换页符（U+000C）、NEL（U+0085）、行分隔符（U+2028）和段落分隔符（U+2029）在代码和注释中会报错。
这些字符在字符串文本中可作为数据，插值表达式内遵循代码规则。诊断摘录把上述控制字符显示为可见的转义。

`//` 注释延续到行尾；`/* ... */` 块注释可以跨行并支持嵌套。
块注释中的引号、花括号和 `//` 都是普通文本，只有 `/*` 和 `*/` 改变嵌套深度。
注释分隔前后 token，不会拼接标识符或运算符；其中的换行仍参与现有的表达式分隔规则。
字符串和字符字面量内的注释标记按字面量文本处理，字符串插值表达式内则支持正常注释。
未闭合块注释报错，诊断从最外层 `/*` 开始。

`//!` 是模块文档，放在首个代码 token（通常为 import）之前；`///` 是声明文档，
紧邻函数、类型、trait、impl、常量、公开字段或枚举成员之前，也可放在声明属性之前。
连续文档行按原顺序连接；空文档行写成 `///` 或 `//!`。普通注释会中断声明文档的附着。
这些注释不改变编译语义；`////`、块注释和字符串中的同形文本不会成为文档。

## 标准库文档

```sh
joky doc
joky doc --open
joky doc -o target/site
joky doc --std
```

默认生成完整离线站点，入口为 `target/doc/index.html`，复用 `sites/joky-home/public/` 的
首页和静态资源，标准库位于 `std/index.html`。首页与标准库使用相对链接，可直接离线打开，
也可把整个输出目录部署到网站的根路径或子路径。首页资源和标准库源码均内嵌到编译器，
安装后的命令不依赖源码目录。

`--std` 仅生成标准库，默认入口保持为 `target/doc/std/index.html`；
`-o` / `--output` 指定当前生成模式的输出目录。`--open` 在生成成功后调用系统默认浏览器，
完整站点打开首页，`--std` 打开模块索引；打开失败会保留产物并报告错误。
独立 std 文档不显示首页链接；在已生成的完整站点中重新生成 std 会保留首页导航。

CSS、脚本和标准库内部链接均为相对路径，离线阅读不依赖网络。
首页的 GitHub、安装说明、教程与发行包入口需要联网。生成过程只解析当前版本的标准库，
不编译或执行示例，不需要运行时静态库或 C 编译器。
输出目录以 `.joky-doc` 标记归属，拒绝覆盖非空的非生成目录；原先包含生成的 `std/`
且没有同名首页资源的目录可升级为完整站点。重复生成会覆盖生成文件，但不删除额外文件。
不要把手写文件放进生成目录。生成器拒绝输出文件及模块目录本身为符号链接。

标准库与用户模块均使用显式 `pub` 导出；未标记的辅助声明不会出现在公开 API 或生成文档中。
`joky/internal/*` 模块仅供受信任标准库导入，不能由用户源码直接访问。
`joky/internal/*`、宿主 extern 声明、下划线开头的内部名称和测试函数不展示。
签名保留泛型、借用、效果标注、关联类型约束与常量值，去掉函数体和编译器 `#intrinsic` 元数据。
模块目录按类型、函数、常量和实现分组。struct 的公开字段和 enum 的成员集中显示在对应类型下，
每行可链接到单独的字段或成员，签名与说明并列展示。
导入列表仅展示源码 import，不把它们误认为自动重导出的 API。

当前文档文本支持一个小型 Markdown 子集：段落、一级至三级标题、`-` 列表、行内反引号和
三个反引号围栏代码块；代码示例保留原始缩进，HTML 文本会转义。
API 签名、导入列表，以及标为 `joky` / `jk` 或未标语言的代码块会在生成时添加语法高亮，
采用与 VS Code 插件对应的分类，支持浅色、深色主题，无需浏览器脚本或联网。
其他语言和词法不完整的片段按纯文本展示。暂不支持 Markdown 链接、
表格、完整符号交叉引用、用户项目文档生成或自动执行文档示例。
标准库模块页列出公开声明及其说明。trait 的实现成员可复用 trait 声明中的契约。

## 类型与函数

类型包括 `Int8` / `Int16` / `Int32` / `Int64`、`UInt8` / `UInt16` / `UInt32` / `UInt64`、`Float32` / `Float64`、Unicode 标量 `Rune`、`Bool`、`Unit`、不透明 C 对象指针 `Ptr`、不可变 UTF-8 `String`、名义记录、枚举、结构化元组、动态数组 `Array<T>`、无序字典 `Map<K, V>` 、注册过的宿主 opaque 类型和非 Copy 外部资源类型。
Unit 的类型写作 `Unit`，显式给出它的值时写 `()`，例如 `Ok(())`。空块也产生 Unit，因此空的 `else` 分支直接写 `else {}`。
函数正常结束时最后一个表达式决定返回值，也可用 `return` 提前返回；不写返回注解时为 Unit。
普通函数不能调用 `@suspends` 函数。
`extern fn` 声明宿主实现，完整签名和挂起约定必须匹配注册信息。
String 是非 Copy 的不可变 UTF-8 拥有值；字面量和 clone 在任务预算内分配，按值传参、赋值及返回移动所有权。文本组合使用 concat、join、StringBuilder 或 `"{value}"` 插值（普通字符串字面量默认插值），尚无 `+`。
函数参数和调用实参之间必须写逗号，允许尾随逗号，例如 `fn f(x: Int32,)` 和 `f(42,)`；
空列表仍写 `()`，不允许开头逗号或连续逗号。换行和注释不能替代列表逗号。

参数默认是不可变绑定；`fn increment(var value: Int32) -> Int32 { value += 1; value }`
使函数内部的 `value` 可重新赋值，也可按已有借用规则取得 `&mut value`。
`var` 不属于参数类型或函数签名，不改变传参方式：Copy 值仍复制，拥有值仍移动，
调用方不必使用可变绑定。要修改调用方对象仍需 `&mut T`；`var value: &T` 不会把共享引用变成可变引用。
具名函数、泛型函数、方法及闭包参数均可使用 `var`，如 `|var value: Int32| { value += 1; value }`；
方法的按值接收者可写 `var self`，借用接收者仍写 `&self` / `&mut self`。
trait 方法声明和 extern 声明中的 `var` 不增加调用方约束，也不要求实现使用相同的绑定可变性。

宿主可注册独立资源类型（例如 Socket）。资源没有语言构造器，不能复制或从整数/Ptr
转换；按值赋值、参数和返回转移所有权。它可进入 Result、记录、元组和拥有元素容器，
无引用资源聚合可跨语言挂起并存入 State，退出和取消自动释放。
宿主创建入口使用注册的同步 `(UInt64) -> Resource` 或异步
`(UInt64) @suspends -> Resource` 工厂；普通 extern/C ABI
不能传递资源。资源类型并不自动提供网络方法，网络模块进度见
[网络运行时计划](network-runtime.md)。

宿主还可通过 `register_resource_io` 注册两种有界字节原语：读接收
`(&mut Resource, UInt64)` 并异步返回 `Array<UInt8>`；写接收
`(&mut Resource, Array<UInt8>)` 并异步返回已写入的 `UInt64` 字节数。
发送消费数组并创建宿主快照。单次最多 1 MiB，读上限必须为正；空读取表示 EOF，
写允许部分成功，非空写零进度为失败。整个 Pending 期间保持资源独占借用，stop 后归还
权限。注册的 Resource 局部或拥有记录中的 Resource 字段可按此规则跨挂起借用；
局部视图仍不能逃逸或存入容器，同一拥有记录字段借用仍保守地借用整个拥有者。
这些是嵌入层原语；普通脚本使用下文的 [TCP 模块](#内置-tcp-模块-jokytcp)，
由统一 Mio 驱动等待，并通过 `Result` 处理业务 I/O 错误。

## 同步 C 借用接口

```joky
#repr(C)
struct CPoint { x: Int32, y: Int64 }
unsafe extern "C" fn update(point: &mut CPoint)
unsafe extern "C" fn inspect(point: &CPoint) -> Int64

fn run() -> Int64 {
    var point = CPoint { x: 19, y: 20 }
    unsafe {
        update(&mut point)
        inspect(&point)
    }
}
```

- `#repr(C)` 位于 struct/pub 之前，保证字段按声明顺序使用目标 C 字节布局；普通记录不自动兼容 C。
  记录必须非空、无类型参数，字段可以是八种定宽整数、Float32 / Float64、其他 `#repr(C)` 记录，
  或递归包含这些类型的非空 `FixedArray`，
  透明别名按目标处理。浮点字段按 IEEE binary32 / binary64 与 C 布局逐项核对。
  不接受 Bool、Unit、String、Ptr、引用、元组、枚举、packed、union 或位域。
- C 导入写成 `unsafe extern "C" fn`，接受合计零到四个引用或 Ptr 参数，结果为数值、Ptr 或 Unit。
  引用所指类型可以是定宽整数、浮点、C 记录或兼容固定数组；不接受其他按值输入、返回引用、变参、泛型或 @suspends 导入。
  数组及含数组记录不能按值传入或返回；`register_c_fn` 当前结果仍限整数、Ptr 或 Unit。
- 调用必须处于词法 `unsafe { ... }` 块内。块保留普通块的类型、返回、局部作用域和借用规则；
  允许 arena 对象、同步局部值及其字段，不能绕过共享/独占冲突、移动和局部逃逸检查。
- C 调用本身同步完成，可位于 @suspends 函数的挂起点之间；不允许 C 保留引用实参的地址（包括作为 Ptr 返回）、释放/重分配借用对象、
  越界、跨边界 unwind 或以回调重入制造借用冲突。C const 不能证明这些保证，由绑定者承担 unsafe 契约。
- Rust 嵌入用 `VmEngine::register_c_fn(name, signature, ptr, owner)`，与旧 direct/CPS 注册分开校验。
  记录引用及数组内记录的注册签名使用实际记录名，导入记录用规范名称；加载时递归解析名字，
  核对元素名义身份、各维长度、可变性及完整签名，不以总字节数代替类型匹配。
  可用 `joky::ffi::c_header(&module)` 生成本机目标的 C11 声明和 sizeof/align/offset 断言，
  数组额外断言各维长度与元素步长。
  AOT 的 C 导入保持原生符号名，由链接器提供实现，不随 Joky symbol_prefix 改名。
- `unsafe` 已是保留字；`@` 仍用于函数效果，`#` 用于声明属性。当前开放 `#repr(C)`、[Clone 派生](#显式复制与-clone-派生)、[Eq／Hash 派生](#key-协议)与 [JSON 派生](#struct-与类型化-json)的 `#derive(...)`、[域根声明](#when-状态域操作)的 `#state` 与[周期声明](#周期声明-every)的 `#every(...)`，以及[原生测试](#原生测试)的无参数 `#test`，
  允许尾随逗号；未知属性、重复属性或错误使用位置报错。通用属性及属性宏尚未实现；异步借用见下节。

布局和注册细节见 [FFI 设计](arena-borrowing-ffi.md#5-ffic-布局与引用参数)。

### 固定数组与 C 指针适配

C 兼容数组要求每一维 N>0，元素为非零大小的兼容类型。语言内合法的空数组、Unit 数组，
以及 Bool、Rune、String、普通枚举、Ptr、引用、动态容器等元素都不能借此进入 C 布局。
普通泛型记录不会因字段兼容而获得 `#repr(C)` 身份。

| Joky 类型位置 | C 声明 |
| --- | --- |
| 字段 `data: FixedArray<UInt8,16>` | `uint8_t data[16]` |
| 字段 `matrix: FixedArray<FixedArray<Int32,3>,2>` | `int32_t matrix[2][3]` |
| 参数 `values: &FixedArray<Int32,4>` | `const int32_t (*values)[4]` |
| 参数 `values: &mut FixedArray<Int32,4>` | `int32_t (*values)[4]` |

数组引用直接指向已初始化的原存储，不分配动态 Array 包装，不复制元素。
C 的 `int32_t values[4]` 参数会调整为首元素指针，不能替代上表的 pointer-to-array 原型。
真实 API 若接受 `int32_t *` / `const int32_t *`，应提供 C 包装，在包装内用 `*values`
显式取得首元素指针；不得强转函数指针来掩盖原型差异。
包装负责检查有效长度不超过容量，再转成真实 API 的长度类型。

[读写包装 fixture](../tests/fixtures/fixed_array_f4.c) 的 `cfa_read` / `cfa_write` 接受
容量为 4 的数组引用和 UInt64 长度引用，先检查上限，再调用接受 `size_t` 的首元素指针 API。
写入要求独占借用；C 返回错误状态不会回滚已经合法完成的写入，调用结束后借用正常结束。
地址只能在本次同步调用内使用，不能跨 Pending 保留。

UInt8 数组仅表示字节。容量、有效字节数、文本编码分别约定；不能自动视为 String 或越界寻找 NUL。
[字节示例](../tests/fixtures/fixed_array_f4.jk) 使用容量 8、有效长度 5 的 UTF-8 `é中`，
检查有效长度后只复制有效前缀到 Array，再用 `string.from_utf8` 校验并转换；超长和截断编码分别拒绝。
此转换是显式文本处理，C 数组调用本身不执行该复制，也不扩展 TextFfiV1。

可运行的 [Rust 嵌入示例](../examples/fixed_array_ffi.rs) 使用 `Type::FixedArray` 与
`FixedArrayType { element, length: ConstArgument::Value(N) }` 构造注册签名，分别运行 JIT/解释器：

```sh
cargo run --example fixed_array_ffi
cargo run --example fixed_array_ffi -- /tmp/joky-fixed-array
```

第二条还生成 `bindings.h` 与 `fixed_array.o`，可与 [C 示例](../examples/fixed_array_ffi.c)
及同一 Debug `libjoky.a` 联编。独立 AOT 联编执行由 `fixed_array_f5_c_embedding_example_executes`
回归覆盖；Rust 示例和 C 示例共用[调用源码](../examples/fixed_array_ffi.jk)。

### 异步宿主借用

```joky
#repr(C) struct Sample { value: Int32 }
extern fn read_sample(sample: &mut Sample) @suspends
extern fn timeout() @suspends

fn run() @suspends -> Int32 {
    let sample = alloc(Sample { value: 0 })
    race { read_sample(sample), timeout() }
    sample.value = 42
    sample.value
}
```

- `@suspends` extern 的引用参数选择独立的借用协议 v1。接受 1–4 个定宽整数、浮点或
  `#repr(C)` 记录的共享/独占引用，结果限整数或 Unit。
  不接受固定数组或含数组记录，也无 Ptr/String/引用聚合输入，不返回引用；可借用稳定的局部或容器元素位置。
- Rust 通过 unsafe `register_borrowing_suspending_fn(name, signature, BorrowingHostV1, owner)` 注册；
  源码调用受普通借用与挂起效果检查。旧 `register_suspending_fn` 不能注册这种签名。
- 描述符版本为 1，提供 poll 和强制 stop 回调。poll 返回 0 完成、1 Pending、其他值失败。
  运行时在成功、失败或取消时执行 `stop(frame, reason)`，停止所有外部访问并清理操作状态后才继续；
  reason 分别为 `STOP_COMPLETED`、`STOP_FAILED`、`STOP_CANCELLED`。未启动分支不调用 stop，已启动操作只收尾一次。
- 宿主可以跨 Pending 保存对象地址，不能保存 frame/slots 地址、改变 slots 大小、释放/重分配借用对象或越权访问。
  `host_context` 可存放操作状态，stop 负责清理；stop 必须同步、幂等、不 unwind。无法同步停止的 I/O 不支持。
- 上例中 timeout 胜出时，read_sample 的 stop 返回后，父任务才获得 sample 的写权限。
  任务失败、调度器取消和关闭同样先停止访问，再释放 arena；重载或 VM drop 不破坏独立 continuation 的保活。
- AOT 导入 `__joky_cps_borrow_v1_<symbol>` 常量描述符，C 接口见 `include/joky_cps.h`。
  symbol 带配置的 AOT 前缀，旧 CPS 函数不能代替描述符；本功能不附带 I/O 驱动或自动就绪调度。

### 不透明指针 Ptr

`Ptr` 是内置、无类型参数、可复制的 C 对象指针；用来接收 C 返回的地址并原样传回 C：

```joky
unsafe extern "C" fn resource_create() -> Ptr
unsafe extern "C" fn resource_update(resource: Ptr)
unsafe extern "C" fn resource_destroy(resource: Ptr)

fn run() -> Bool {
    let resource = unsafe { resource_create() }
    if Ptr.is_null(resource) { return false }
    unsafe {
        resource_update(resource)
        resource_destroy(resource)
    }
    true
}
```

- `Ptr.null() -> Ptr` 创建空指针；`Ptr.is_null(value: Ptr) -> Bool` 判空。两者是无类型参数的安全内建操作。
- Ptr 可作为别名目标、泛型实参、普通记录/元组字段和枚举载荷，也可保存在 arena 中或跨 Joky 挂起点传递。
  保存和复制只保留地址，外部对象及其所属库的寿命由绑定和调用方保证。
- Ptr 不可解引用、访问字段、进行算术/比较或与整数及 Joky 引用互转；不表示函数指针。
  `*p / *p = next` 不能接收 Ptr 来读写外部对象，但可通过 `&Ptr` / `&mut Ptr` 读写 Joky 自己保存的指针值。
- Rust 注册使用 `Type::Ptr`；C 头文件和调用 ABI 映射为 `void *`。只能经 `register_c_fn` 跨外部接口，
  旧 direct/CPS 注册、`#repr(C)` 字段及 C 的 `&Ptr` 参数暂不开放。
- Ptr 不记录分配器或拥有权，没有自动释放、重复释放检查或释放后的副本失效；
  正常退出、失败和取消都不会代调 C 释放函数。unsafe 调用方负责满足外部 API 的类型、空值、寿命、别名及释放契约。

## 任务 arena 与引用

同步根调用或挂起任务在需要时自动创建 arena；用户用内建函数分配，无需创建或传递分配器：

```joky
struct Point { x: Int32, y: Int32 }
fn make_point() -> &mut Point { alloc(Point { x: 1, y: 2 }) }
fn move_point(p: &mut Point) { p.x = p.x + 1 }
fn sum(p: &Point) -> Int32 { p.x + p.y }
fn run() -> Int32 {
    let p = make_point()
    move_point(p)
    move_point(p)            // 调用自动重借用，调用后 p 仍可使用
    let view: &Point = p
    let value = sum(view)
    p.y = value             // view 的最后一次使用已结束，可恢复写入
    p.x + p.y
}
```

| 操作 | 当前规则 |
| --- | --- |
| `alloc(value)` | 返回 `&mut T`；先求值，再分配并完整初始化；追加分配不移动已有对象 |
| `&*reference` / `&mut *reference` | 显式共享/独占重借用；独占重借用要求原引用可写；注解、参数或返回位置也可把 `&mut T` 收窄为 `&T` |
| `*reference` | 复制整个所指 Copy 值；支持标量、记录、枚举、元组和 Unit |
| `*reference = value` | 要求 `&mut T`，替换所指 Copy 或拥有型值，清理旧拥有值，返回 Unit |
| `mem.replace(reference, value)` | 要求 `&mut T`，放入新值并返回旧值；支持 Copy 与拥有型值 |
| `mem.swap(left, right)` | 两个同类型且不重叠的 `&mut T`，交换整值，不析构，返回 Unit |
| `mem.drop(value)` | 消费一个值，立即结束其清理责任；Copy 值或共享引用不销毁被引用对象；独占引用被消费后不能再次使用 |
| `reference.field` / 字段赋值 | 自动解引用，支持嵌套记录；共享引用不能写入 |

`joky/mem` 通过 `import joky/mem` 导入；也支持模块别名和选择导入。
`mem.replace(&mut T, T) -> T` 是通用机制，支持数组、拥有型记录、元组和任意枚举。
目标地址先求值并保留，再完整求值新值；借用检查通过后才交换内容，交换本身不释放拥有值。
返回的旧值归调用方所有，新值由原存储负责清理。旧值最后使用后可移动或释放原容器，
但仍存活的目标载荷借用会阻止替换。两侧类型必须相同，类型由引用目标推导，也支持 `mem.replace::<T>` / `mem.swap::<T>` 显式类型参数。
拥有型替换可以在挂起函数中使用，目标仍须满足借用与稳定存储规则；arena Copy 值也可在挂起函数中替换。

```joky
import joky/mem
fn take<T>(value: &mut Option<T>) -> Option<T> {
    mem.replace(value, None)
}
```

标准库 `Option.take()` 使用上述机制。也可将 `Array.borrow_mut_ref(index)` 或
拥有字段的 `&mut` 作为目标；父记录保持完整初始化。
新值求值或交换准备失败时，两侧仍保持各自的清理责任；正常退出、失败与取消均恰好清理一次。
示例见 [memory_replace.jk](../examples/memory_replace.jk)。

`mem.swap` 保留两个位置的完整初始化状态和清理责任，支持 Copy、String、数组、拥有记录、元组与枚举。
Copy 局部记录的不同字段可以分别借用后交换；拥有记录字段仍沿用整拥有者冲突检查；同一数组的元素仍按整数组检查借用，使用 `Array.swap(i, j)`。
`mem.drop` 消费值并释放其拥有字段和宿主资源；移动闭包也会释放捕获的拥有值。
消费参数后，该拥有值不能再次使用。

`*p` 只复制 Copy 值，不能从借用中移出拥有者。`*p = next` 在右侧成功求值后提交替换并析构旧值；
需要保留旧值时使用 `mem.replace`。`&*p` / `&mut *p` 只借用位置，不读取或移动所指值，
因此也能重借用 dyn 视图；不能通过视图按值读取、赋值或交换被擦除的目标。`(*p).field` 支持字段读写，
`&(*p).field` / `&mut (*p).field` 沿用隐私、来源和重叠路径检查。
`Ptr` 仍是不透明的外部地址，不能用 `*` 访问外部存储。
完整表达式后的换行会分隔下一表达式，因此 `let p = &mut value` 后可直接换行写 `*p = 42`。
旧的 `memory.read/write/replace` 和全局 `share` 内建已删除，没有兼容入口。

- 分配目标支持八种定宽整数、Float32 / Float64、Rune、Bool、Unit、Ptr，以及含这些值和共享引用字段的 Copy 记录、枚举和元组。
  暂不允许 String、opaque 句柄、独占引用字段或直接分配引用本身；零大小对象也有独立分配身份。
- `let` / `var` 控制绑定是否可重新赋值，与所指对象是否可写分开。
  `let p = alloc(...)` 可以修改对象；`p = other` 表示替换绑定，要求 var。
- `&mut T` 不可复制：`let q = p` 移动独占引用，此后不能使用 p。
  普通调用自动重借用；返回值携带借用时，输入的冻结延长到结果最后使用。
  `&T` 可以复制，仍受任务生命周期约束，不能反向转换为 `&mut T`。
- 共享视图存活期间不能写入或移动原独占引用；独占重借用存活期间不能通过原引用读写。
  单次赋值先保留目标地址，再求 RHS；`p.x = p.x + 1` 和
  `*p = *p + 1` 合法，最终写入时检查活动借用。
- 分支和循环进行保守的来源、移动及最后使用分析；arena 对象仍按整对象检查冲突，局部字段规则见下节。
  跨函数按签名合并引用输入的依赖，不分析被调函数体来放宽权限。
  循环重复执行同一分配点可能保守合并来源；分析超出预算会报编译错误。
- 可定义 `type View = &Point` 或 `fn read<T: Copy>(p: &T) -> T`。
  普通 `&T` 可以作为 Copy 类型实参、元组元素、记录字段或枚举载荷；`&mut T` 不可以。
  数组视图 `&Array<Int32>` 另有不可存储限制，见[动态数组](#动态数组)。
  仍不支持引用到引用，如 `&&T` 或 `&mut &T`。
- 带引用参数或返回值（含聚合内引用）的函数只作为 Joky 内部 helper，允许跨源码模块调用；不导出为
  Rust VM / C 任务入口。旧宿主注册及原生回调不接受这些引用，宿主引用结果仍不开放；
  同步 C 引用输入和挂起宿主引用输入分别通过独立 FFI 契约开放。
- 同步及 `@suspends` 函数都可分配、读写、传递和返回 arena 引用，
  包括带共享引用的 Copy 聚合和已封存图。挂起只保留对象，不解除已有借用限制。
  `join` 分支可以接收受检任务 arena 引用，共享读取同一对象或独占访问不同对象；显式 arena 与局部值借用见下节；同步 C 和异步宿主借用接口见前节。
- 根任务正常结束、提前返回、运行时失败、取消或 continuation 丢弃时释放全部对象；
  Pending、分支/join 完成及 break/continue 本身不会释放根任务的隐式分配。终态 continuation 即使仍被调度器保存，也不继续占有 arena。
- 在本地执行中，编译器可以为同步的直接调用建立临时区域。调用链只做普通值运算和受检内存访问，
  入参和结果都不携带 arena 引用，且没有向外保留引用的路径时，区域内的隐式分配在该调用返回或失败时一起回收。
  例如循环调用 `work(i)`，而 `work` 返回 `sum(make_point(i))` 的整数结果，点会活到 `work` 返回；
  单独调用返回引用的 `make_point` 时，点留在调用方的 arena。
  间接调用、宿主调用、挂起、Parallel 存储及无法证明安全的调用链沿用原有分配寿命。
  直接在循环体中反复 `alloc` 仍可能耗尽预算；需要指定每批回收时可用[显式 arena](#显式-arena-与请求级回收)。
- 调用临时区域与根任务共用同一计费预算，释放立即退还额度。
  当前每次分配使用独立稳定存储，尚未做分块优化。每根任务固定 64 MiB 计费预算，
  包括对齐后的对象大小、零大小占位和逐项管理成本，不等同于进程实际内存上限。
  预算耗尽、布局溢出或分配失败经运行时错误通道传播，不产生空引用；尚无 free/reset。

`alloc` 是保留的内建函数名，`mut` 是保留字。示例见
[arena.jk](../examples/arena.jk)，JIT、解释器与 AOT 输出均为 13、16。
后续规划见 [Arena 设计](arena-borrowing-ffi.md)。

### 显式 arena 与请求级回收

需要按循环、批次或局部作用域提前释放普通对象时，可显式导入 `joky/arena`：

```joky
import joky/arena.{type Arena}

fn make(arena: &Arena, value: Int32) -> &mut Int32 {
    arena.alloc(value)
}

fn run() -> Int32 {
    let arena = Arena.new()
    let first = make(&arena, 20)
    let second = arena.alloc(22)
    (*first) + (*second)
}
```

`Arena.new()` 创建非 Copy 的拥有者；`arena.alloc(value)` 在指定 arena 中分配，返回新的 `&mut T`。
载荷沿用 `alloc` 的 Copy 限制，支持标量、记录、枚举、元组及受检共享引用字段；不接收 String、Array 或其他拥有型值。
对象地址稳定，多次分配不独占整个 arena，已有对象可以同时保持独占引用。

- 拥有者退出词法作用域、提前 return、break/continue 或运行时失败时整体回收；`mem.drop(arena)` 可主动提前回收。
  无活动借用时可移动拥有者；已有引用仍有效时不能移动、销毁或替换它。
- `&Arena` helper 可返回新分配对象的引用，返回值依赖传入的 arena。
  局部创建的 arena 引用不能通过块结果、函数返回值或含引用聚合逃逸，也不能存入任务 arena。
- 较短寿命 arena 可以保存较长寿命对象的共享引用，保存的借用持续到目标 arena 释放。
  因此内层 arena 释放后，可以恢复对外层对象的独占访问；反向存储被拒绝。
- Local 下显式 arena 的控制块和对象与隐式 task arena 共用 64 MiB 总额度，释放立即退还额度。
  每次 `Arena.new()` 不会获得新的独立任务额度。
- Arena 拥有者、`&Arena` 能力及其依赖引用可以跨同一任务调用链的语言挂起点；恢复后对象地址保持不变。
  同步或挂起 helper 都可接受 `&Arena`，返回的引用继续依赖该区域；按值传入 Arena 会转移清理责任。
  失败和取消先同步停止仍借用对象的宿主操作，再清理区域。解释器内部时间片不会重放分配。
  Arena 不能作为聚合字段、普通泛型实参、闭包捕获或持久状态，也不能由用户函数按值返回；创建使用 `Arena.new()`。
  不提供 `&mut Arena`、reset 或逐对象 free，也不能将 Arena 擦除为拥有型 dyn 对象。

Parallel worker 可以在同步区段创建、使用和释放显式 Arena，并调用同步 `&Arena` helper。
Arena 及其依赖引用始终留在所属 worker，不开放跨 worker 参数／结果或 branch 捕获。各区域共享任务根预算，退出区域立即释放其载荷与分配表；
空分片头可由任务根复用。三后端并行用例见 [parallel_explicit_arena.jk](../tests/fixtures/parallel_explicit_arena.jk)。

显式 Arena 存活期间不能进入 `join`、`race`、动态分支或可能进入这些操作的 helper；限制沿调用链传播，
包括递归调用。未知挂起函数值、动态挂起方法按可能进入并发处理；本阶段不开放区域能力的并发共享。
请求自身可以是一个分支，但区域必须在分支内创建，不从外部捕获或传入。

```joky
import joky/arena.{type Arena}
import joky/task

fn request() @suspends -> Int32 {
    let arena = Arena.new()
    let value = arena.alloc(40)
    task.sleep(1ms)
    (*value) = (*value) + 2
    *value
} // Returning the value releases the region and its objects.

fn main() @suspends { assert_eq(request(), 42) }
```

显式分配不改变 `alloc(value)` 的目标，也不会把 helper 内的 String、Array 等分配重定向到该 arena。
三后端共享用例见 [explicit_arena.jk](../tests/fixtures/explicit_arena.jk) 与 [suspending_arena.jk](../tests/fixtures/suspending_arena.jk)；可运行示例见 [request_arena.jk](../examples/request_arena.jk)。

### 局部值借用

函数可以直接借用局部值，把修改结果留在原变量中，不需要先调用 `alloc`：

```joky
struct Point { x: Int32 }
fn increase(p: &mut Point) { p.x = p.x + 1 }
fn inspect(p: &Point) -> Int32 { p.x }
fn run() -> Int32 {
    var point = Point { x: 41 }
    increase(&mut point)
    inspect(&point)
}
```

- `&local` 产生共享只读引用；`&mut local` 产生独占可变引用，要求原绑定是 `var`。
  `let`、按值参数、解构绑定和 match 载荷均可共享借用；未标记 `var` 的参数和 match 载荷绑定不可变。
- Copy 局部目标包括定宽整数、浮点、Rune、Bool、Unit 和不含引用的 Copy 记录、枚举、元组；
  不支持 opaque 句柄、引用本身或含引用的聚合。泛型按具体实例检查；String 使用后文的拥有值借用规则。
- 引用沿用自动重借用、共享化和最后使用规则；通过原变量读写或修改字段也检查冲突。
  局部对象中明确不重叠的字段可独立借用；已有视图最后使用后，原位置可恢复相应访问权限。
- 引用不能超过原绑定的词法作用域，不能返回指向本函数局部值或按值参数的引用。
  普通 helper 可以把引用参数的视图返回给调用者；Copy 聚合中的引用同样保留来源和有效范围。
- 局部引用不能存进任务 arena；传给具有 arena 分配能力的 helper 时，编译器必须证明对应参数
  不会保存借用（可由函数体推导或显式 `@noescape` 保证）。返回借用仍跟踪来源。
  仅使用局部借用不会获得 arena 分配能力。
- 接受整个局部标识符及其内联记录字段或元组元素，如 `&point.x`、`&mut player.position.x`、`&pair.0`。
  Copy 根目标必须不含引用；也可通过引用绑定投影字段，如 `&view.x`、`&mut view.position.x`，权限不超过根引用。
  临时值 `&42` 及显式解引用表达式上的字段借用仍不支持。
  借用得到的引用仍可通过字段访问及 *p / *p = next 操作，不增加引用算术。
- `@suspends` 函数中的 Copy 局部引用可跨挂起调用、join/race、branch 注册和 scope join，
  也可传给满足不保留借用契约的挂起函数或受检异步 FFI。借用期间原位置保持稳定，
  原绑定必须活到调用完成或取消，冲突访问仍被拒绝。统一规则见下文[跨挂起借用](#跨挂起借用)。
- 局部存储由函数调用拥有，原生同步函数使用稳定栈位置，挂起函数使用 CPS 帧的固定存储，
  解释器使用独立的帧属存储，内部时间片暂停也保持有效。循环再次进入
  同一声明时重新初始化并复用存储，不累积任务 arena 分配。

#### 独立字段与重叠位置

```joky
struct Player { hp: Int32, mp: Int32 }
fn increase(value: &mut Int32) {
    *value = *value + 1
}
fn run() -> Int32 {
    var player = Player { hp: 20, mp: 20 }
    let hp = &mut player.hp
    player.mp = player.mp + 1
    increase(hp)
    player.hp + player.mp
}
```

这里 hp 借用只约束 player.hp；player.mp 仍可读取、写入或单独取借用。
`&mut player.hp` 和 `&mut player.mp` 也可同时传给一个 helper。

- 同一字段、整对象与任意字段、父字段与子字段都属于重叠位置；重叠访问中有独占权限时拒绝冲突。
  例如 `&mut player.position` 与 `&player.position.x` 不能同时有效，而 position.x 与 position.y 可独立借用。
- 判断依据是对象来源和字段路径，不是字节地址不同；零大小字段仍有各自的逻辑位置。
- 原变量的字段读取、字段赋值、整值读取和整体赋值使用同一套冲突规则。
  写目标先预留，右侧可只读访问该位置并操作其他独立字段；最终写入时不能留下冲突借用。
- 复制、聚合包装、分支合并、循环和 helper 返回会保留字段来源。有函数体的调用按返回记录字段、
  元组元素及嵌套引用分别追踪输入来源；只保留第二个字段时，不会继续借用仅供第一个字段使用的输入。
  分支和递归合并每个返回引用的所有可能来源；同一来源的别名仍冲突。宿主、函数指针等未知实现按签名保守合并。
- 字段引用不能超出整个根局部值的词法寿命，不能返回本函数局部字段的引用或将其存入任务 arena。

#### 被借用局部存储的编译器限额

当前编译器为每个具体函数的稳定局部存储设定 **64 KiB（65,536 字节）** 的编译期限额。
借用冲突按字段路径判断，存储预算按根对象计算。例如，`&player.hp` 只借用 `hp`，
但为使它的地址稳定，编译器会为整个 `player` 预留空间。给 `Player` 增加一个内联字段，
也可能让这次借用触及限额。

同一根对象的多个字段共用这份存储。需要稳定地址的不同声明分别计入函数总额，
包括零大小值的占位和对齐余量。泛型函数按具体实例检查。
超限时报 `resource_limit`，列出本次所需字节数和此前已预留的字节数。
对于能定位到的局部借用，主位置指向借用处，附加位置标出根对象的声明。
编译器生成的临时存储则在创建位置报告类型和所需字节数。
具体预算算法见[架构说明](architecture.md#局部值借用)。

### 跨挂起保留对象

```joky
extern fn wait_tick() @suspends
struct SkillState { damage: Int32 }
fn prepare() -> &mut SkillState { alloc(SkillState { damage: 41 }) }
fn execute_skill() @suspends -> Int32 {
    let state = prepare()
    wait_tick()
    state.damage = state.damage + 1
    state.damage
}
```

宿主通过 `VmEngine::call_async` 启动任务，再调用 continuation 的 `resume`；
使用内置定时器、主动让出、登记的 I/O 或外部唤醒的标量任务可交给
`runtime::driver::block_on`，优先传入 `prepare_async` 的未轮询根；CLI 也支持挂起 main。
等待期间及恢复后使用同一对象；多次 Pending 不重放 prepare、分配或实参副作用。
同一调用链的同步 / 挂起 helper 共享任务 arena，子函数返回引用不会使对象失效。
模块重载或 VM 丢弃不影响仍存活的旧 continuation；其代码与 arena 一起保活到任务终止。
上例没有把 state 传给宿主；宿主保留对象地址须使用独立的异步宿主借用 v1，不能使用旧 CPS 注册。

### join 分支借用

`race` 沿用本节的参数和借用冲突规则；它的普通分支借用在获胜分支完成、其余分支取消后结束。
分支实际保留的任务期存储借用不因取消提前结束。

```joky
struct Counter { value: Int32 }
extern fn wait_tick() @suspends
fn increase(counter: &mut Counter) @suspends {
    wait_tick()
    counter.value = counter.value + 1
}
fn update_pair() @suspends -> Int32 {
    let left = alloc(Counter { value: 20 })
    let right = alloc(Counter { value: 20 })
    join { increase(left), increase(right) }
    left.value + right.value
}
```

- 分支可以共享读取同一对象，也可以像上例一样独占修改不同对象；同一对象的独占/独占或独占/共享
  分支会在编译时被拒绝，即使运行时是单线程。`join { increase(left), increase(left) }` 不合法。
- 参数按分支顺序从左到右求值，全部准备好后才开始分支。先前参数的借用在后续参数求值和挂起时
  已经生效；不能在后续参数中冲突地读写或移动其对象。
- 普通分支借用持续到整个 join 的所有分支完成，包括多次 Pending；单个分支提前完成不缩短借用。
  join 后可恢复原引用的权限，如上例读取 left/right；含共享引用的聚合、泛型和嵌套 join 使用相同规则。
- 如果分支具有分配能力（包括间接调用和嵌套 join），沿用任务期存储契约：全部引用实参的借用
  保守保留到根任务结束，包含独占实参及返回 Unit 的分支；不能仅因 join 已完成就恢复冲突访问。
- 所有分支共享根任务的 arena 和 64 MiB 计费预算。分支可自行分配，但分支或 join 结束不回收这些对象；
  根任务成功、失败或取消时统一释放。外部异步保留地址另受宿主借用 v1 的停止协议约束。

## 共享引用字段与只读对象图

记录、枚举和元组可以保存共享引用。允许经过 `&` 的递归类型；对象仍由当前任务统一释放：

```joky
struct Node { value: Int32, next: Option<&Node> }
fn push(head: Option<&Node>, value: Int32) -> &Node {
    (&*(alloc(Node { value: value, next: head })))
}
fn sum(head: Option<&Node>) -> Int32 {
    match head {
        None => 0
        Some(node) => node.value + sum(node.next)
    }
}
fn run() -> Int32 {
    let a = push(None, 20)
    let b = push(Some(a), 22)
    sum(Some(b)) // 42
}
```

- `Option<&Node>`、`Result<&Node, Int32>`、引用元组及参数化记录均可用；复制、解构、match、
  泛型函数、固有方法和跨模块调用都会保留借用依赖。`None` 的未选载荷没有实际对象来源。
- 含引用对象的 `alloc` 结果是**构造期** `&mut T`，可在当前函数内填充或替换字段。
  首次 `&*p` 或隐式收窄为 `&T` 时立即封存，原独占能力失效；共享视图最后使用后也不恢复。
  封存覆盖整个对象，包括非引用字段。无引用的 Point 继续遵循上一节的临时借用规则。
- 构造期 `&mut T`（T 含引用）不能作为函数参数或返回值；先封存，再传递 `&T`。
  该限制同样检查具体泛型实例。当前没有独立的 seal 函数，`&*p` 就完成这一步。
- 引用保存到任务 arena 对象后，其借用保留至任务结束，即使存储结果被丢弃、字段被覆盖，或变量已经不用。
  仅保存在普通局部 Copy 聚合里的引用则仍按最后使用结束；两者按实际存储操作区分。
- 调用可分配的函数时，所有含普通引用的实参都按可能被保存处理，包括 Unit 返回的函数和间接调用链。
  分配能力随调用图传播，不根据函数是否恰好保存某个参数来放宽规则；只读、无分配 helper 不延长到任务结束。
  返回依赖仍按签名合并。存入任务对象的引用必须来自当前隐式任务 arena；局部引用和显式子 arena 引用被拒绝。
  显式 arena 的存储及提前结束借用规则见[显式 arena 与请求级回收](#显式-arena-与请求级回收)。
- 当前可构造链表、树及共享子节点的无环图；自环和循环共享图使用下一节的受检构图块。
  不允许独占引用字段或可变循环图。直接内联递归布局仍拒绝。

示例见 [arena_graphs.jk](../examples/arena_graphs.jk)，三后端均输出 42、42。
可变双向链表见下一节；共享只读对象图仍使用上述引用规则和 graph 构造契约。

## 可变 List

显式导入 `joky/list.{type List}` 使用 `List<T>`；未加入默认 prelude。
容器是非 Copy 拥有者，作用域退出自动清理，也可调用 `release()` 提前释放。构造方法写
`List.new::<T>()`、`List.with_capacity::<T>(n)`。实现见 [list.jk](../src/stdlib/list.jk)。

T 沿用 Array 的存储资格：Copy 数据、普通共享引用及含共享引用的 Copy 聚合，
以及 String、拥有记录和递归无引用的拥有型聚合、嵌套容器。不需要 Eq / Hash 协议。
栈引用、独占引用和含引用的拥有型聚合仍不能作为元素存储；移出共享引用后保留其实际来源。

所有 index 均为 UInt64，表示从首节点起的零基逻辑位置。插入或删除会改变后续位置；
位置不能作为稳定节点身份。内部三个数组保存紧凑载荷、反向索引及双向连接，字段与槽号均私有。
搬迁载荷不改变逻辑顺序，不提供公开节点句柄、稳定地址或连续逻辑切片。

| 方法 | 行为 |
| --- | --- |
| `new()` / `with_capacity(n)` | 空表；预留至少 n 个活动元素的容量 |
| `len()` / `capacity()` / `is_empty()` | 活动长度、三组数组容量的最小值、是否为空 |
| `push_front(value)` / `push_back(value)` | 消费 value，加入相应端点 |
| `pop_front()` / `pop_back()` | 移出相应端点的 Option<T>；空表返回 None |
| `insert(index, value) -> Bool` | 支持 index == len；越界返回 false，并消费、清理 value |
| `remove(index) -> Option<T>` | 命中则移出；越界返回 None，原表不变 |
| `replace(index, value) -> Option<T>` | 命中移出旧值并存入新值；越界返回 None，并清理 value |
| `get_ref(index)` | 按逻辑位置借用元素，越界返回 None |
| `get(index)` / `front()` / `back()` | Copy T 的 Option<T> 读取；拥有型 T 编译拒绝 |
| `borrow(index)` / `borrow_mut(index)` | Copy T 的共享/独占 Element 视图，可用 element.read/write；支持边界沿用 Array |
| `borrow_ref(index)` / `borrow_mut_ref(index)` | 无引用 Copy 或拥有型 T 的 &T / &mut T，沿用 Array 的边界 |
| `iter_shared()` | 返回 `list.SharedIter<T>`，按链的逻辑顺序借用元素，元素类型为 `&T`，适用范围同 `borrow_ref` |
| `reverse()` | 翻转连接及首尾；不重排、复制或析构元素 |
| `reserve(additional)` | 检查 len + additional，使三组容量满足目标；空闲槽计入可复用空间 |
| `clear()` / `release()` | clear 清理全部元素及连接、保留容量；release 消费整个容器 |
| `List.from_array(values)` | 消费 Array<T>，保持数组顺序 |
| `extend(values)` | 消费 Array<T>，按输入顺序追加至尾部 |
| `into_array()` | 消费 List，按链的逻辑顺序移出为 Array<T> |
| `append(&mut other)` | 按 other 的链顺序移入尾部；正常返回后 other 为空且保留容量 |

借用越界产生带源码调用位置的终止性 RuntimeError。元素视图约束整个 List；
存活期间拒绝冲突增删、替换、扩容、反转、移动与释放，最后使用后恢复权限。
append 的两参数不能别名同一 List。拥有型元素可通过直接引用借用，替换整个拥有值用 mem.replace；
不允许从借用记录中移走拥有字段。接口、泛型包装及模块别名保留这些来源和权限规则。

首尾增删及首尾 Copy 查询的节点操作为 O(1)，插入可能扩容；按位置定位从较近的一端开始，
为 O(min(index, n - 1 - index))。reverse、clear 和批量转移为线性节点/元素操作，
append 的节点转移次数对源元素数量线性；扩容还可能搬迁目标中的既有载荷。
复杂度不包含分配器、运行时资源清理成本。
同步只读遍历用 `for word in &words`。从头节点沿链接每步访问一个元素，完整遍历为 O(n)，
游标状态为 O(1)。循环提前退出后，只要元素引用和游标都已结束使用，就能继续修改原表。
需要显式推进或组合时，`words.iter_shared()` 可接入
[共享遍历组合器](#共享遍历组合器)。共享迭代状态沿用该协议的挂起限制。
消费式遍历可以反复 pop_front 或使用 into_array。
删除复用空闲槽，存储可能反映历史峰值，不提供 shrink 或槽位压缩。

分配和移出后失败都按各数组及局部拥有值完成清理，保留首个错误，
不依赖活动链仍完整；不承诺操作失败后的可继续执行状态或按逻辑次序释放元素。
无引用元素的 List 及其元素视图可跨语言挂起，取消和旧代码重载继续遵循任务清理规则；
完整元素树无引用、无未获资格资源的 List 可作为同树并行任务包；宿主入口还要求无 dyn，使用
`TaskValue::List` 按逻辑顺序转换；普通函数的容器宿主 ABI 尚未开放。
示例见 [lists.jk](../examples/lists.jk)，三后端输出 last、0、last、before、extra、tail。
阶段证据见 [L1–L4 验收记录](list-set-storage-ownership.md#52-l1l4-验收记录)。

## 无序 Set

默认 prelude 提供 `Set` 类型名；关闭 prelude 时可显式导入 `joky/set.{type Set}`。Set 是非 Copy 拥有者，
由私有 `Map<T, Unit>` 保存元素；模块函数和方法共用 [set.jk](../src/stdlib/set.jk) 的算法。
T 沿用 Map key 的存储准入：递归无引用的 Copy 值、String、拥有型记录或枚举；
构造不要求相等/哈希协议，插入、查询、批量导入、关系及集合运算要求 `Eq + Hash`。
Copy 与拥有型元素使用同一套借用协议。相等元素须具有相同哈希，驻留期间协议结果须稳定。

| 方法（模块函数增加首个 Set 参数） | 行为 |
| --- | --- |
| `Set.new::<T>()` / `Set.with_capacity::<T>(n)` | 空集合；至少容纳 n 个不同元素 |
| `len()` / `capacity()` / `is_empty()` | 不同元素数、容量及是否为空 |
| `reserve(additional)` | 保证 len + additional 的空间，沿用 Map 的容量及删除标记整理规则 |
| `insert(value: T) -> Bool` | 消费 value；新增 true，重复 false，保留原实例并清理新传入实例 |
| `contains(value: &T) -> Bool` | 借用查询；不消费或克隆查询元素 |
| `remove(value: &T) -> Bool` | 命中则清理驻留元素并返回 true，查询元素仍归调用者；未命中 false |
| `pop() -> Option<T>` | 移出任意元素，空集合 None；不调用 Hash/Eq |
| `elements() -> &Slice<T>` | 全部元素的只读视图，不提供可变元素接口 |
| `clear()` / `release()` | clear 清理内容、保留容量；release 消费拥有者并回收存储 |
| `Set.from_array(values)` / `extend(values)` | 消费 Array<T>，按输入次序处理，保留首次驻留实例 |
| `into_array() -> Array<T>` | 消费集合并移出所有元素，输出顺序未指定 |
| `is_subset(other: &Self)` / `is_disjoint(other: &Self)` | 只读查询，允许与自身比较 |
| `union(other: Self) -> Self` | 消费两边，重复元素保留左侧实例 |
| `intersection(other: &Self) -> Self` | 消费左侧，保留右侧也包含的左侧元素；右侧不变 |
| `difference(other: &Self) -> Self` | 消费左侧，保留右侧不包含的左侧元素；右侧不变 |
| `symmetric_difference(other: Self) -> Self` | 消费两边，保留仅属一边的元素，重复双方实例均清理 |

contains/remove 的 `@noescape(value)` 契约经过方法、模块函数和用户包装保持；
适用时可直接传入拥有值表达式，由调用隐式借用。查询结束后可替换或释放查询 String。
pop 与导出转移元素所有权；移出的拥有值在容器释放后仍可用。

元素视图约束整个 Set；最后使用前阻止冲突修改、移动和释放，不能逃逸局部容器；无引用元素视图可跨语言挂起。
拥有元素用 slice.borrow_ref 读取，Copy 元素也可用 slice.get；驻留元素不可变借用。
消费式运算不能同时消费或借用同一个拥有者；交集/差集结果不依赖右侧借用。

Set 不保证遍历、导出或清理次序，也不提供稳定元素地址、节点句柄或查询式移出 take。
复用 Map 的哈希探测、重建与失败边界；均匀哈希时关系查询和集合运算为线性期望成本，
极端碰撞沿用 Map 的最坏成本。批量与集合运算可能分配、同时持有输入和输出，不承诺原地零分配。
分配、容量上限或 Hash/Eq 失败均为终止性错误，保留首错并完成清理，不保证失败后恢复容器。
实现仅调用公开 Map/Array 接口，没有新增 ABI 或存储原语。
满足[任务包准入](#任务执行模式)的 Set 可跨并行任务传递，宿主使用只读 TaskSet 快照。

示例见 [sets.jk](../examples/sets.jk)，三后端输出 2、true、3、true、true、3；
验证范围见 [S1–S3 与联合验收记录](list-set-storage-ownership.md#53-s1s3-与-ls1-验收记录)。

## 无序 Map

默认 prelude 提供 `Map<K, V>`；关闭 prelude 时可显式导入 `joky/map.{type Map}`。容器是非 Copy 拥有者，
作用域退出自动清理，也可消费式 `release`。实现全部在 [map.jk](../src/stdlib/map.jk)，
复用 Array 的受检存储和所有权规则；字段、桶类型和算法 helper 均私有。
满足[任务包准入](#任务执行模式)的 Map 可跨并行任务传递，宿主使用只读 TaskMap 快照。

K 必须可存储且递归无引用，支持 Copy 数据、String 和无引用拥有型记录/枚举。
构造与 insert 实例化时检查真实存储资格；协议本身不会赋予存储权限。
插入与查询使用 `K: Eq + Hash`，统一借用 Copy 与拥有型 key。
空表构造、长度、容量、reserve、clear、release、切片视图、pop 和 into_entries 不要求协议。
直接/嵌套引用 key 被拒绝；元组 key 可先用名义记录包装。
V 支持普通 Copy 数据、普通共享引用及含共享引用的 Copy 记录/枚举/元组，
以及 String 和无引用拥有型记录/枚举（含 StringBuilder、Array、Map、拥有型 Option/元组）。
共享引用存入后沿用 Array 的任务期来源保留；栈引用、独占引用和含引用的拥有型聚合不能存入。

```joky
import joky/map.{type Map}
fn example() -> Int32 {
    var scores = Map.new::<Int32, Int32>()
    scores.insert(1, 20)
    let old = scores.insert(1, 22)
    old.unwrap_or(0) + scores.remove(1).unwrap_or(0)
}
```

构造方法写 `Map.new::<K, V>()` 或 `Map.with_capacity::<K, V>(n)`，实例方法按签名自动借用接收者。

| 方法 | 行为 |
| --- | --- |
| `Map.new::<K, V>()` | 长度和容量为零 |
| `Map.with_capacity::<K, V>(n)` | 至少容纳 n 项 |
| `len() -> UInt64` / `is_empty() -> Bool` | entry 数与是否为空 |
| `capacity() -> UInt64` | 桶负载和全部载荷容量共同允许的 entry 数 |
| `contains_key(key: &K) -> Bool` | 是否存在 |
| `get(key: &K) -> Option<V>` | 仅 Copy V；未命中 None，拥有型 V 拒绝复制读取 |
| `get_ref(key: &K) -> Option<&V>` | 借用 value；未命中返回 None |
| `insert(key: K, value: V) -> Option<V>` | 新增 None；替换保留原 key，返回 Some(old)，旧值归调用方 |
| `remove(key: &K) -> Option<V>` | 命中移出 value；未命中 None；内部顺序可改变 |
| `borrow(key: &K) -> &Element<V>` | Copy V 的只读元素视图；用 `element.read` 读取 |
| `borrow_mut(key: &K) -> &mut Element<V>` | Copy V 的独占元素视图；用 `element.read/write` 读写 |
| `borrow_ref(key: &K) -> &V` | 无引用 Copy 或拥有型 V 的共享引用，可读取字段或访问嵌套容器 |
| `borrow_mut_ref(key: &K) -> &mut V` | 无引用 Copy 或拥有型 V 的独占引用；Copy 用 `*p = next`，拥有者可用 `mem.replace` 返回旧值 |
| `iter() -> &Iter<K, V>` / `iter_mut() -> &mut Iter<K, V>` | 成对借用游标；for 每轮绑定 Entry 视图，键始终只读 |
| `keys() -> &Slice<K>` | 全部 key 的只读切片，不提供 keys_mut |
| `values() -> &Slice<V>` / `values_mut() -> &mut Slice<V>` | 全部 value 的只读/独占切片 |
| `pop() -> Option<(K, V)>` | 移出任意一项；空表 None，不调用 Hash/Eq |
| `into_entries() -> Array<(K, V)>` | 消费 Map，逐项移出，导出顺序未指定 |
| `Map.from_entries(entries)` | 消费输入并构造 Map |
| `extend(Array<(K, V)>)` | 消费输入并合并，重复 key 保留原 key、最后 value 生效 |
| `reserve(additional: UInt64)` | 保证 len + additional 的 entry 空间 |
| `clear()` | 清理内容，保留容量 |
| `release()` | 消费拥有者，回收存储及任务预算 |

insert 消费 key；重复时保留驻留旧 key，清理新 key，并返回旧 value。remove 清理被移除 key；
pop/into_entries 移交 key 和 value，clear/release 清理两者。
查询和删除都借用同类型的 key，参数为 `&K`。命名键可显式传 `&key`，字面量等表达式可自动借用。
`@noescape(key)` 保证查询键不成为返回引用的来源：一次查询后可以释放 String 键，而继续使用从表取得的引用。
`get` 复制值，`get_ref` 借用值，两者都用 None 表示缺键；`borrow_ref` 和 `borrow_mut_ref` 要求命中。

旧调用迁移：`contains_key_by_ref`、`get_by_ref`、`remove_by_ref` 分别改为
`contains_key`、`get`、`remove`；`value_ref`、`value_mut` 改为
`borrow_ref`、`borrow_mut_ref`。模块函数和方法使用同一组名称。

替换已有 key 不增长、不重建，不承诺拥有值清理快照零临时分配。
成功 reserve 后，在没有删除等中间修改时，接下来 additional 次新增无需分配容器缓冲区；
这不包含用户协议自己的分配或后端清理快照。删除标记可能使后续新增在 len < capacity 时重建索引，
同时保留新旧索引的峰值内存仍计入预算。
Hash/Eq 在相关查找完成、修改开始前调用；重建只用缓存哈希。
每次探测有桶数上限；协议违规可能查不到或重复逻辑 key，不能产生无界探测。
容量加法、布局上限或桶倍增失败产生 `Map capacity exceeds the supported limit` 终止性错误；
分配失败和用户 Hash/Eq 失败沿用首错保留及完整清理，不承诺错误后继续使用旧 Map。
Map 无稳定顺序、元素地址或业务可依赖的析构顺序。

四种要求命中的元素借用方法需要 `K: Eq + Hash`，未命中产生 `Map key not found` 终止性错误；
保留标准库检查位置及实际 Map 调用位置。解释器提供调用轨迹，JIT 提供源码调用点，
独立 AOT 程序输出来源 ID 和字节范围。查询 Hash/Eq 失败同样传播并清理拥有者。
无引用 Copy V 可使用 Element 或直接引用接口；含普通共享引用的 Copy V 使用 Element。
拥有型 V 使用 get_ref、borrow_ref 或 borrow_mut_ref。

普通 `&Map` / `&mut Map`、元素视图及切片均依赖整个 Map；共享视图允许其他共享读取，
独占视图阻止冲突读取与写入，活动视图阻止结构修改、移动和释放；最后一次使用后恢复权限。
不同 key 的元素也不能同时独占借用。Element 和 Slice 视图不能放入 Option/记录/元组或交给宿主。
`get_ref` 返回的 `Option<&V>` 在最后一次使用前同样借用 Map。
无引用元素视图可跨语言挂起；helper、泛型函数、别名及跨模块返回视图沿用同一来源规则。
`get`、`remove`、`insert` 返回的旧值及 `element.read` 复制出的普通共享引用依赖实际内容来源，
不依赖 Map 的存储；Map 移动/释放后仍可读取，原来源的冲突修改直到任务结束仍被拒绝。

keys/values 的相同下标在借用期间对应同一项；顺序未指定，不承诺插入顺序或稳定遍历顺序。
无引用元素可使用 `slice.iter(table.keys())`、`slice.iter(table.values())` 或
`slice.iter_mut(table.values_mut())` 配合 for 遍历，见下文 [Slice 与 Map 单列遍历](#slice-与-map-单列遍历)。
Copy value 也可用 get/set 或 Element；含引用的 Copy value 仍使用这些接口配合 while。
拥有型 value 用 borrow_ref/borrow_mut_ref，可原地修改或 mem.replace，不能用 get/set 复制读取或替换。
切片使用既有视图头分配及预算规则，不复制载荷。没有公开桶下标或可变 key 切片；
Map.iter/iter_mut 提供独立的成对借用游标，见 [Map 成对借用遍历](#map-成对借用遍历)；
Map 本身不实现普通 Iterator 协议。

from_entries/extend 按原输入顺序处理；每次替换的旧 value 在处理下一项之前清理。
它们以输入长度为 reserve 上界，即使大量 key 重复也不承诺只按最终大小分配；
容量运算受检，分配或协议失败按终止性错误清理 Map、当前项及剩余输入。
into_entries 消费 Map 并移动各项到新数组；pop/导出得到的拥有值和普通共享引用可继续使用。
输入数组、已导出的 Map 均不可复用；普通共享引用的实际来源保留沿用 Array 规则。
无引用存储树的 Map 拥有者与借用视图可跨语言挂起；含引用元素仍受既有挂起资格限制。
Map 不能隐式复制或部分移出字段。示例 [maps.jk](../examples/maps.jk) 与 [map_batches.jk](../examples/map_batches.jk)
覆盖频次统计、自定义 key、嵌套拥有值、借用修改、共享引用及批量导入/遍历/导出；
两个示例在三个后端合计输出六行 42。

## key 协议

显式导入 `joky/eq.{type Eq}`、`joky/hash.{type Hash}` 可使用普通静态 trait：

```joky
pub trait Eq { fn eq(&self, other: &Self) @noescape -> Bool }
pub trait Hash { fn hash(&self) @noescape -> UInt64 }
```

两个协议都只借用输入，不消费、不隐式 clone；Copy 与拥有型记录/枚举使用同一套实现形式。
实现继承 trait 的 noescape 约束，编译器检查返回、存储及转交调用的引用来源。
泛型可写 `K: Eq + Hash`；只有实际复制值的代码才额外要求 Copy。
模块/成员别名、条件 impl 和固定 trait 方法选择沿用普通语言规则。
旧 BorrowEq／BorrowHash 和 eq_ref／hash_ref 已移除；旧按值实现需改为共享引用签名。
实现标准 Eq 后，记录与有载荷枚举可直接使用 `==`／`!=`。
`a == b` 静态选择标准 `joky/eq.Eq.eq`，`a != b` 将同一次调用的结果取反，不能独立覆盖。
两侧底层类型必须相同，按从左到右各求值一次；比较只借用，支持拥有值、共享/独占引用、字段、
下标及临时值，比较后拥有值仍可使用。左侧借用持续到调用结束，右侧不能移动或修改被借用的位置。
泛型比较需要 `T: Eq`；同名固有方法、用户自定义 Eq trait 或导入别名不改变标准协议身份。
调用处无需导入 Eq，也不依赖 prelude；实现或声明泛型约束时仍需导入该 trait。
数值、Bool、Rune 和 String 保留内置比较；无载荷枚举优先使用显式 Eq 实现，否则按变体标签比较。

Eq 表示支持相等比较，不单独承诺数学等价关系。标准实现覆盖所有整数宽度、Float32、Float64、
Bool、Rune、Unit、String，以及 Duration、Timestamp、Uuid。
浮点沿用 IEEE `==`：NaN 不等于自身，正负零相等；String 按 UTF-8 字节比较，不做规范化。
Array.contains 和 assert_eq/assert_ne 使用该协议，因此浮点比较与直接比较保持一致。

Hash 标准实现覆盖 Int32、Int64、UInt32、UInt64、Bool、Unit、String 与 Uuid；
原始浮点不提供 Hash，不能直接作为 Map/Set 的 key。
作为 Map/Set key 时，Eq 必须构成等价关系，相等 key 必须有相同 hash，驻留期间两者结果必须稳定；
这些代数契约由实现者保证。协议不改变 Copy、引用分类或真实存储资格。

整数继续使用 UInt64 wrapping 混合，Int32 符号扩展、UInt32 零扩展；Bool 输入为 0/1，Unit 为 0。
String 继续使用 64 位 FNV-1a wrapping hash。哈希输出不作为持久化格式，不承诺抗碰撞攻击。
实现见 [eq.jk](../src/stdlib/eq.jk)、[hash.jk](../src/stdlib/hash.jk)。

`#derive(Eq, Hash)` 支持命名字段 struct 和 enum，可以单独派生其中一个，也可与 Clone、
struct 的 ToJson／FromJson 组合；无需手动导入派生协议，用户同名 trait 不改变标准协议身份。

```joky
#derive(Eq, Hash)
struct Key<T> { value: T, code: Int32 }
#derive(Eq, Hash)
enum Label { Empty, Text(String), Number(Int32) }
```

- Eq 按字段声明顺序借用比较，遇到不等立即返回 false；空记录相等。enum 先匹配变体，
  仅同变体比较载荷，无载荷的同变体相等。
- Hash 按声明顺序组合各字段的标准 Hash 结果，enum 在载荷前混入变体编号；空记录返回固定哈希。
  组合采用 UInt64 wrapping 运算，不承诺哈希数值跨版本稳定。
- 每个字段或载荷类型须实现对应协议，泛型约束根据实际字段和已有条件 impl 推导，
  未使用的类型参数不额外要求 Eq／Hash。派生不会给嵌套类型、元组或容器隐式增加协议实现。
- 含浮点字段的类型可派生 Eq，仍保留 IEEE 行为；由于浮点无 Hash，不能派生 Hash。
  派生不替代 Map/Set key 的等价性契约。
- const 泛型暂不支持；重复派生、同一协议的手写与派生重叠均拒绝。

## 数组字面值

`[a, b, c]` 从左到右求值各元素一次，允许尾随逗号；所有元素必须同型。
局部注解、形参、返回类型、聚合字段和构造器载荷提供上下文：

```joky
import joky/array.{type Array}
import joky/fixed_array.{type FixedArray}

var dynamic = [1, 2, 3]                    // Array<Int32>
dynamic.push(4)
let bytes: Array<UInt8> = [1, 255]
let fixed: FixedArray<Int32, 3> = [1, 2, 3]
let empty: Array<String> = []
let matrix: FixedArray<FixedArray<Int32, 2>, 2> = [[1, 2], [3, 4]]
```

无容器上下文时选择 `Array<T>`；先从元素的已有类型推导 T，再使用数值字面量默认类型。
空数组必须能从上下文确定 T，不根据后续 push 反推。固长上下文检查字面值项数等于 N，
固长形参中的常量参数也可由字面值项数推导。`let` / `var` 只控制绑定可变性，不选择容器类型。
已经定型的 Array 与 FixedArray 不隐式互转；也没有隐式复制拥有元素或数值类型转换。

字面值通过编译器私有别名引入数组库，关闭 prelude 后仍可使用。此时若要写 `Array<T>` 类型注解，需显式导入类型名。动态构造逐项移动拥有值，必要时扩容，
中途返回、失败和取消清理已初始化内容；元素表达式可按普通规则挂起，恢复不重放副作用。
固长构造复用受检初始化令牌，仅在完整初始化后发布值；支持下述普通拥有元素及跨挂起使用。
数组项中的 `..expr` 展开一个序列，可在任意位置出现多次：

```joky
let tail = [2, 3]
let values = [1, ..tail, 4]                // 消费 tail，得到 [1, 2, 3, 4]
let copy = [..&values]                    // 复制 Copy 元素，values 仍可用
let fixed: FixedArray<Int32, 2> = [20, 22]
let joined: FixedArray<Int32, 5> = [..fixed, 0, ..&fixed]
```

| 展开表达式的类型 | 行为 |
| --- | --- |
| `Array<T>` | 消费数组并移动元素；即使 T 是 Copy 或数组为空，源绑定也不可再用 |
| `FixedArray<T, N>` | 仅允许 Copy 元素，复制后源绑定仍可用 |
| `&Array<T>`、`&FixedArray<T, N>`、`&Slice<T>` 及其独占引用 | 仅允许 Copy 元素；独占引用按重借用处理 |

展开不会隐式 clone；例如 `[..&names]` 在 names 为 `Array<String>` 时被拒绝。
展开源表达式只求值一次，复制或移动完它的全部元素后才求值下一项，整体保留从左到右的顺序。
失败、提前返回或取消均清理部分构造的目标和尚未转移的源元素，拥有值不会重复析构。
默认目标仍是 Array；FixedArray 目标要求每个展开源都是具有具体长度的 FixedArray 或其引用，
展开后总长度必须等于目标长度，也可用于推导固长形参的常量参数。
Array 和 Slice 的运行期长度不能参与固长构造，即使源写作 `..[1, 2]` 也不例外。
借用展开保留所复制引用的来源约束；复制容器不会延长被引用对象的生命周期。

重复构造 `[x; n]` 尚未实现；下标访问见下节。

## 数组与切片下标

`Array<T>`、`FixedArray<T, N>` 及其引用、`&Slice<T>` / `&mut Slice<T>` 支持 `values[index]`。
下标为 `UInt64`；整数常量按上下文定型，负数、浮点、Bool 和其他已定型整数不隐式转换。
每次访问均检查初始化长度，切片下标相对当前切片。越界终止当前任务并报告下标表达式的源码范围，
包括空数组和零大小元素；JIT/解释器 CLI 展示文件与行，独立 AOT 程序沿用源码字节范围诊断。
需要显式处理越界时使用 `get` 等返回 Option 的 API。

```joky
var values = [20, 22]
let sum = values[0] + values[1]
values[0] = values[1] + 20
values[1] += 1
let item = &mut values[0]
*item = 42
```

- 值位置的 `values[i]` 复制 Copy 元素，包括固长数组；拥有元素不能隐式移出，
  使用 `&values[i]` 读取，或用 `remove` / `pop` 取得所有权。借用接收者的方法可自动借用下标位置。
- `&values[i]` / `&mut values[i]` 返回元素引用；独占访问要求可变数组绑定或独占容器引用。
  动态下标不建立不重叠证明，即使下标是不同常量，两个独占元素借用也不能同时存活。
  元素借用仍阻止冲突写入、扩容、移动及释放原数组，不允许逃逸局部存储；无引用目标可跨语言挂起。
- `values[i] = next` 返回 Unit，替换 Copy 或拥有元素。拥有替换转交新值并清理旧值；
  RHS 失败或提前返回时保留旧值的清理责任，取消也不重复释放或遗失新值。
- 数组表达式、下标、右值从左到右各求值一次；边界检查在右值之前。
  赋值预留目标位置，允许右侧共享读取，禁止冲突修改或使存储失效。
  `+=` 等复合赋值先保存旧元素再求值右侧，沿用普通数值运算和溢出检查。
  元素地址在赋值右侧及其挂起期间保持有效；恢复后写回同一位置。
- 支持嵌套下标、元素字段和临时数组的 Copy 读取，例如 `matrix[0][1]`、`points[i].x`、`[42][0]`。
  左方括号不隐式续接上一行；下标内部可换行，仍只接受一个索引表达式，不支持区间索引。
- 含共享引用的 Copy 元素可读写；复制出的引用保留原始对象来源，数组释放不撤销它。
  不开放对含引用元素存储的显式借用，避免暴露可修改引用来源的元素视图。

完整行为和清理回归见 [indexing.jk](../tests/fixtures/indexing.jk) 与
[indexing_cleanup.jk](../tests/fixtures/indexing_cleanup.jk)。

## 容器查询接口约定

日常容器操作使用方法。仍公开的独立模块函数可在 `joky doc --std` 中查阅。
`len()` / `is_empty()` 在 Array、Slice、Map、List、Set 上均可使用。

| 容器 | 复制读取 / 存在性 | 元素借用 | 消费取出 |
| --- | --- | --- | --- |
| Array | `get(index)` 返回 Copy 元素的 Option | `get_ref(index)` 返回 `Option<&T>`；`get_mut_ref(index)` 返回 `Option<&mut T>`；`borrow_ref` / `borrow_mut_ref` 要求命中 | `remove` / `pop` 返回 Option |
| Slice | `get(index)` 返回 Copy 元素的 Option | `get_ref(index)` 返回 `Option<&T>`； `borrow_ref` / `borrow_mut_ref`；缺失失败 | 不转移底层元素所有权 |
| Map | `get(&key)` 返回 Copy value 的 Option；`contains_key(&key)` 查询存在性 | `get_ref(&key)` 返回 `Option<&V>`；`get_mut_ref(&key)` 返回 `Option<&mut V>`；`borrow_ref` / `borrow_mut_ref` 要求命中 | `remove(&key)` 返回 Option |
| List | `get` / `front` / `back` 返回 Copy 元素的 Option | `get_ref(index)` 返回 `Option<&T>`；`borrow_ref` / `borrow_mut_ref` 要求命中 | `remove` / `pop_front` / `pop_back` 返回 Option |
| FixedArray | `get(index)` 返回 Copy 元素的 Option | `get_ref(index)` 返回 `Option<&T>`；`borrow_ref` / `borrow_mut_ref` 要求命中 | 长度固定 |
| Set | `contains` 返回 Bool | 不提供元素借用查询入口 | `pop` 返回 Option；`into_array` 消费整个集合；`remove` 返回是否删除 |

`borrow` / `borrow_mut` 的 Element 视图入口继续保留，按各容器的元素准入使用。
Slice 还提供 `set`、`slice` / `slice_mut` 方法；与同名模块函数具有相同的返回值、
越界行为和来源约束。Slice 方法由标准库定义，用户不能通过 Slice 或其透明别名添加 impl。

### 可失败的共享借用查询

Array、Slice、List、FixedArray 的 `get_ref(index)` 和 Map 的 `get_ref(&key)` 命中返回 `Some(&value)`，
未命中返回 None；不复制、移动或克隆元素。拥有 String、拥有记录和嵌套容器均适用。
Map key 仅在查询期间借用，结果依赖 Map 的存储。临时 key 可自动借用，查询后可立即释放命名 key。

共享拥有者引用可放进局部 Option、Result、记录或元组，也可通过泛型 helper 传递，
包括 Copy 约束；Copy 只允许复制，不授予保存借用的权限。每个引用继续保留来源：活动结果阻止容器的修改、释放、移动与替换，
最后使用后恢复权限；不能返回局部或按值拥有者的借用，不能把借用存进 Array、
任务 arena、显式 arena 或持久状态。复制仍保留每个引用的来源；存储资格另行检查。
拥有型枚举可携带受检共享借用，例如 `Result<&String, String>`，其嵌套包装也保留引用来源；
这不授予容器存储或跨 worker 转移资格。共享游标和切片视图仍受各自的聚合规则约束。
独占 Iter 的局部转移包是受限例外，见[独占流水线方法](#独占流水线方法)。

对普通缺失使用 get_ref；已知存在且缺失应终止任务时使用 borrow_ref。
Copy 元素需要独立值时使用 get；需要转移所有权时使用 remove / pop。
引用元素本身仍沿用既有借用限制，不由 get_ref 开放嵌套引用。

### 可失败的可变借用查询

`Array.get_mut_ref(index)` 和 `Map.get_mut_ref(&key)` 命中时返回 `Some`，其中的独占引用直接指向容器元素。数组越界或 Map 缺键时返回 `None`。Map 只查找一次，返回值的生命期来自 Map，查询完成后即可释放 key。

```joky
fn hit(entities: &mut Map<UInt64, Int32>, id: UInt64) {
    if let Some(hp) = entities.get_mut_ref(&id) {
        *hp -= 5
    } else {
        entities.insert(id, 48);
    }
}
```

`Option<&mut T>` 可以保存在局部变量中、按值传给函数，或从借入的参数返回。
`is_some()` 和 `is_none()` 借用结果查看标签，按值匹配或 `!` 提取独占引用并消费结果。
活跃的独占引用阻止对来源容器的冲突读写、移动和释放。按值匹配的 `None` 分支可立即扩容或插入。
元素沿用容器的元素借用限制。`Option<&mut T>` 不满足 `Copy`，不能保存到容器、arena 或闭包环境中。
普通挂起仍按载荷类型检查。例如，持有 `Option<&mut String>` 时，必须在挂起前结束对该结果的使用。

## 动态数组

默认 prelude 提供 `Array<T>`；关闭 prelude 时可显式导入 `joky/array.{type Array}`。元素支持八种定宽整数、Float32 / Float64、Rune、Bool、Unit、Ptr，
普通共享引用，以及由这些类型组成的 Copy 记录、元组和枚举；还支持 String 与递归无引用的拥有型聚合和嵌套容器；
长度、容量和索引为 UInt64；方法调用和下标访问均不需要 unsafe 指针操作。
数组不加入 prelude，关闭默认 prelude 后也可单独导入使用。
构造函数写 `Array.new::<T>()` / `Array.with_capacity::<T>(n)`，实例支持 `values.push(x)`、`values.get(i)` 等方法。
`Array.new` 等泛型调用可从明确的绑定类型、函数返回类型和已知形参类型推导结果中的参数；
例如 `let values: Array<Int32> = Array.new()`。不从后续 push 等写入反推；其他方法仍可从接收者推导 T。
数组字面值的上下文定型见上节。
零大小元素仍受逻辑长度/容量检查，但不分配元素载荷；数组自身始终不是 Copy。

```joky
import joky/array.{type Array}

fn answer() -> Int32 {
    var values: Array<Int32> = Array.new::<Int32>()
    values.push(20)
    let view = &values
    let first = view.get(0).unwrap_or(0)
    values.push(22) // view 最后使用后恢复修改权限。
    let moved = values       // 移动；之后不能再使用 values。
    let result = first + moved.get(1).unwrap_or(0)
    moved.release()     // 消费拥有者，立即回收数组存储；result 仍可使用。
    result
}
```

实例方法按 `&self` / `&mut self` 自动借用接收者，`values.release()` 消费拥有者。

| 方法或模块函数 | 行为 |
| --- | --- |
| `Array.new::<T>() -> Array<T>` | 新建长度和容量均为 0 的数组 |
| `Array.with_capacity::<T>(UInt64) -> Array<T>` | 指定容量，长度仍为 0 |
| `release()` | 消费无活动借用的拥有者，立即释放当前载荷和控制块并退还任务预算 |
| `len() -> UInt64` | 已初始化元素数 |
| `capacity() -> UInt64` | 当前容量 |
| `is_empty() -> Bool` | 是否没有元素 |
| `get(UInt64) -> Option<T>` | 复制元素，越界返回 None |
| `first() -> Option<&T>` / `last() -> Option<&T>` | 借用首项 / 末项；空数组为 None，无需 Copy |
| `any(predicate) -> Bool` | 按顺序查询，首次 true 即返回 true；空数组为 false |
| `all(predicate) -> Bool` | 按顺序查询，首次 false 即返回 false；空数组为 true |
| `find(predicate) -> Option<&T>` | 借用第一个满足谓词的元素；未命中为 None |
| `position(predicate) -> Option<UInt64>` | 第一个满足谓词的元素下标；未命中为 None |
| `set(UInt64, T) -> Bool` | 替换已有元素，越界返回 false 且不修改数组 |
| `push(T)` | 必要时扩容，追加元素 |
| `append()` | 按原顺序将源元素移入目标尾部，源数组清空并保留容量 |
| `extend<T: Copy>(&Slice<T>)` | 按原顺序复制切片元素到数组尾部，源切片仍可读取 |
| `array.extend_bytes(&mut Array<UInt8>, &Slice<UInt8>, start: UInt64, end: UInt64)` | 批量追加半开区间 [start, end) 的字节，必要时扩容；只提供模块函数 |
| `pop() -> Option<T>` | 移出末元素；空数组返回 None，不缩小容量 |
| `into_iter() -> IntoIter<T>` | 消费数组，按原下标正序逐项移出 T；无需 Copy |
| `iter() -> &Iter<T>` | 按正序借用为 &T，数组保留所有权 |
| `iter_mut() -> &mut Iter<T>` | 按正序独占借用为 &mut T，数组保留所有权 |
| `replace(UInt64, T) -> Option<T>` | 替换有效下标并返回 Some(old)，长度、容量及其他元素不变；越界返回 None 并消费/清理 next |
| `swap_remove(UInt64) -> Option<T>` | 移出指定元素，以末元素补位；成功时长度减少、容量不变且不保序；越界返回 None，不修改数组 |
| `remove(UInt64) -> Option<T>` | 移出指定元素并保留其他元素顺序；越界返回 None，不修改数组；容量不变 |
| `insert(UInt64, T) -> Bool` | 在 index <= len 处插入并保序，必要时扩容；index > len 返回 false，不修改数组 |
| `reserve(UInt64)` | 参数是额外元素数；保证容量至少为 len + additional，长度不变 |
| `truncate(UInt64)` | 保留指定长度的前缀，逆序析构尾部；长度不增加，容量不变 |
| `clear()` | 清空所有元素，保留容量 |
| `retain(predicate)` | 原地保留谓词为 true 的元素，保持原顺序和容量，销毁被删除的元素，返回 Unit |
| `dedup()` | T 实现 Eq 时，删除相邻重复项，保留每组第一项；保序、容量不变，返回 Unit |
| `Array<String>.join(&separator) -> String` | 借用数组与分隔符拼接成独立字符串，等价于 `string.join(&parts, &separator)` |
| `swap(UInt64, UInt64) -> Bool` | 交换两个有效位置，长度/容量不变；任一索引越界返回 false，不修改数组 |
| `sort()` | T 实现 Ord 时，按自然顺序稳定升序排列 |
| `sort_by(compare)` | 按同步比较器的顺序稳定排列，比较器借用两个元素 |

`dst.append(&mut src)` 支持 String 等拥有元素。两个参数都要求独占借用。目标先按需扩容，
然后一次转移源数组的已初始化元素。源数组为空时两边的长度和容量保持原值。
`dst.extend(&src[start..end])` 按需扩容后批量复制，空切片保留目标的长度和容量。
目标不能与源切片冲突借用，Copy 元素携带的共享引用保留其原始来源。

`any`、`all`、`find`、`position` 接受 `Fn(&T) @noescape -> Bool`，支持函数和只读捕获闭包，
同步借用元素，不消费或复制元素，不要求 T: Copy。四者按原顺序短路，不再调用后续元素的谓词。
`first`、`last`、`find` 的返回引用依赖原数组；引用最后使用前不能释放或冲突修改数组。
find 的谓词捕获值不成为返回引用的来源，查询结束后可释放捕获的查询值，或让其所在内层作用域结束。

`retain` 接受 `Fn(&T) @noescape -> Bool`，独占借用数组，按原顺序对每个元素调用一次谓词；
空数组不调用谓词。谓词只读借用元素，支持函数和只读捕获闭包，调用结束后捕获借用结束。
支持 String 等拥有型元素，不要求 Copy 或 Clone。实现以 O(n) 时间和 O(1) 辅助空间交换压紧
保留项，最后截断并销毁淘汰项；不分配新数组，不缩小容量，不保证淘汰项的析构顺序。
谓词报错会终止任务，不回滚已完成的交换；数组始终保持完整初始化，错误与取消路径正常清理所有元素。

`dedup` 借用比较候选项与最后保留项，只合并相邻相等项，不执行排序或全局去重。
实现沿用交换压紧与尾部截断，O(n) 次比较、O(1) 辅助空间；支持拥有型元素，无需 Copy / Clone。
重复项在截断阶段销毁，析构顺序未指定；比较失败不回滚交换，任务清理仍覆盖所有元素。

两种排序都修改原数组并返回 Unit，保留长度和容量。比较结果为负数、零、正数分别表示左项在前、
两项等价、右项在前；等价项保留输入次序。比较器应给出一致的顺序。
`sort_by` 接受 `Fn(&T, &T) @noescape -> Int32`，支持函数和只读捕获闭包，元素沿用
`borrow_ref` 的资格。默认的 `sort()` 使用 `joky/ord.Ord` 的
`cmp(&self, other: &Self) @noescape -> Int32`。八种整数按数值排序，String 按 UTF-8 字节字典序排序，
公共前缀相同则较短的字符串在前。用户类型可实现 Ord；浮点数使用 `sort_by` 自行指定 NaN 的顺序。

排序先对下标做稳定归并，再按排列交换元素。最坏比较次数为 O(n log n)，辅助下标空间为 O(n)，
元素交换次数为 O(n)，无需 Clone 或 Copy。比较器报错时原数组仍保持排序前的顺序。

- `extend_bytes` 要求 start <= end <= 源切片长度，非法范围终止任务并报告运行时错误；
  空区间不改变长度。源保持只读，源切片不能同时借用目标数组；借用检查器拒绝冲突。
  扩容沿用普通 Array 的容量和峰值预算，复制不建立持久切片或保留源借用。
- 拥有者不是 Copy；绑定、赋值、按值传参和返回均执行移动。`var` 可在移动后重新赋值，
  只有可变绑定能取 `&mut`；独占视图可在同步 helper 中继续重借用。
- `&Array<T>` 是可在局部复制的共享视图，`&mut Array<T>` 是独占视图。
  有效视图阻止冲突修改、移动及覆盖；视图最后使用后恢复权限。
  返回视图保留实际输入来源的依赖，未知实现按签名保守检查；不能返回局部或按值参数拥有者的视图。
- get/pop 返回 T 的复制值，不借用数组控制块；含引用结果仍保留其指向对象的来源和权限。
  即使数组随后扩容、pop、移动或离开作用域，复制出的共享引用仍可读取。先读取所需元素，再传给 push；
  `array.push(&mut values, array.get(&values, 0).unwrap_or(0))` 因实参求值期间借用冲突而拒绝。
- 数组拥有者可存入下述拥有记录；共享拥有者引用可组成局部借用聚合，见下文。
  拥有者仍不满足 Copy；共享拥有者引用可满足 Copy，但两者均不能进入 alloc/graph，
  也不能通过 *p / *p = next、Ptr 或宿主 ABI 访问控制块。
  元素存储树不含引用的 `Array<T>` 拥有者可以直接作为 `@suspends` 的参数、返回值和中间值；
  该能力也覆盖无引用拥有记录、枚举和元组。整个拥有对象的共享/独占引用
  可作为内部挂起参数并进入结构化并发；无引用元素的 Element、Slice 及直接元素引用同样支持，含引用元素仍受限制。
  挂起函数也可在两次挂起之间直接创建、使用含引用元素的数组，但必须在下一挂起点前移动消费或退出其作用域；
  仅仅不再读取数组还不够，隐式析构也计入生命周期。解释器内部时间片、取消、VM 重载及丢弃都保留正确存储寿命。
- 创建和扩容使用当前任务 arena。数组视图不可被任务期对象保存，因此即使 helper 分配，
  无借用返回值时也会在调用后归还数组权限；普通引用输入仍遵守原来的任务期保留规则。
- push/set 等存储不能保存局部栈借用；写入的共享引用保留至根任务结束，pop、覆盖及丢弃数组都不释放该借用。
  带有含引用元素的可写数组输入（拥有者或独占视图）的 helper 对普通引用实参施加这一契约，即使不分配或索引越界。
  规则按签名、泛型实例和规范化别名判定；不分析被调函数体来放宽条件。泛型推导不隐式收窄独占引用，使用 (&*(alloc(...))) 创建共享元素。
- 对只按值访问的普通标量枚举，编译器可以压缩动态数组的元素。比如四个变体各带一个 Int32，
  当整个同步编译单元能证明布局一致时，每个元素占 8 字节。`let x = xs[i]` 按值读取。来自这种数组的切片和子切片也支持下标读取、`get` 及可变切片的 `set`。
  数组和可变切片的整元素赋值 `xs[i] = expr` 也支持紧凑布局。先检查下标并保存写入位置，再计算右侧表达式。越界时右侧不会执行。
  取元素引用（如 `&xs[i]` 或 `&mut xs[i]`）或借用迭代会让该枚举回到普通布局。FixedArray 切片、并行任务和持久状态等边界也可能使整个编译单元沿用普通布局。
  元素步长取决于编译器的判断，程序不能把它作为 ABI 约定。
- 控制块、载荷及分配记录计入根任务的 64 MiB 预算。扩容迁移期间同时计费新旧存储，
  成功替换后立即回收旧载荷与临时源头部。`array.release(values)` 消费拥有者并立即释放当前载荷和头部、退还预算。
  release 前必须结束所有存储借用；调用后不能再次使用 values。复制出的共享元素引用仍可使用，已保留的共享借用仍持续到任务结束。
  pop 不缩容量；拥有者离开作用域或被覆盖时自动释放，移动转移清理责任；切片头部仍由根任务兜底回收。
  容量溢出、地址范围溢出和分配失败终止任务并报告运行时错误；get/set 越界是正常返回值。

`values.replace(index, next)` 支持 Copy、拥有型及共享引用元素，沿用 Array 存储规则。
有效替换将旧值交给调用者，不析构 old 或 next，不增长或新建元素缓冲区；拥有参数清理快照仍可能需要临时内存，耗尽时终止并完整清理。
越界时原数组不变，拥有型 next 恰好清理一次。

`values.swap_remove(index)` 支持 Copy 与拥有型元素，索引按调用实参顺序求值一次。
索引有效时返回原位置的完整元素并转移其清理责任，末元素移动到该位置，不释放元素；
删除末元素时无需补位。空数组、index >= len（包括 UInt64.MAX）返回 None，不改变元素、
长度或容量。复杂度相对于数组长度为 O(1)，存储交换工作与元素大小成正比。
最后使用完元素/切片视图后才允许删除；返回的共享内容引用沿用任务期保留契约。
算法和交换原语不分配，但拥有型返回值的局部存储或清理快照仍可能分配失败并终止任务。
示例见 [array_management.jk](../examples/array_management.jk) 的 `unordered_removal`，依次输出 20、22、2、true。

remove / insert 同时支持 Copy 与拥有型元素，方法与模块函数写法均可用。
`remove(index)` 将后续元素依次向前移动，返回被移出值，不释放元素；
空数组或 index >= len（包括 UInt64.MAX）返回 None，容量不变。
`insert(index, value)` 在 index <= len 时消费 value 并插入，index == len 等同追加。
它先完成扩容和追加，再把新元素向前交换到目标位置，保留原元素顺序。
index > len 时返回 false，不扩容、不修改数组，传入的拥有值仍会按参数退出规则析构；
所有实参从左到右求值一次，
即使索引无效也会求值 value；value 求值失败发生在插入之前。

两个保序操作相对于被移动的元素数为 O(n)，复用整元素交换，交换期间不分配或释放拥有值；
有效插入的扩容可能分配，拥有型返回值仍可能需要局部存储和清理快照。
数组元素/切片借用活跃时禁止这些操作，最后使用后恢复权限；内容引用仍沿用任务期保留契约。
不可恢复分配失败及解释器内部取消沿用任务清理路径，所有已构造资源恰好清理一次。
示例见 [array_management.jk](../examples/array_management.jk) 的 `ordered_removal`，依次输出 21、22、20、false。

`truncate`、`clear` 和 `swap` 方法支持 Copy 与拥有型元素。
`truncate(length)` 只在 length < len 时删除尾部；length >= len（包括 UInt64.MAX）
不修改数组。删除按索引逆序释放拥有值 并清理子拥有者，容量及外层数组存储保留。
`clear()` 等价于 truncate(0)，清空后可继续 push/insert 并复用容量。
已删除元素拥有的子缓冲区会立即回收并退还预算，Copy 共享内容引用所指对象仍存活，
此前任务期保留的借用不会因清空解除。任务退出再清理保留的前缀，不重复清理已删除元素。
Copy 元素没有析构逻辑，截断只更新长度；拥有型元素的清理工作与删除数量及其子资源成正比。

`swap(first, second)` 在两个索引均小于 len 时交换完整元素并返回 true；
相同且有效的索引返回 true，无需移动。任一索引越界（包括空数组）返回 false，
长度、容量及元素均不变。交换不分配、不释放拥有值，不移出任何资源，
工作与元素大小成正比、与数组长度无关。两个索引仍按实参顺序各求值一次。

三种操作要求数组独占访问，活跃元素/切片视图阻止冲突操作，最后使用后恢复权限；
这些操作可在挂起函数中调用，无引用元素视图也可跨挂起保留。完整示例见
[array_management.jk](../examples/array_management.jk) 的 `capacity_and_reuse`，依次输出 22、1、4、42、false。

共享引用元素示例：

```joky
import joky/array

fn answer() -> Int32 {
    var values = array.new::<&Int32>()
    array.push(&mut values, (&*(alloc(42))))
    let copied = array.get(&values, 0)
    array.pop(&mut values); // copied 借用原对象，不借用数组载荷。
    match copied { None => 0, Some(value) => (*value) }
}
```

### 拥有型数组元素

`Array<T>` 也支持 String 及无引用内容的拥有型记录、枚举、元组，包括 StringBuilder、数组本身、混合字段和多拥有字段记录。
`Array<String>`、`Array<StringBuilder>` 和嵌套 `Array<Array<String>>` 可用；元素的底层数组内容不能含普通共享引用。拥有型元素均整体移动，不能隐式复制或部分移出。

- `push` 消费实参；扩容先成功分配目标载荷，再整体搬迁已初始化前缀，不释放元素。
- `set` 成功时立即析构旧元素并移动新元素；越界返回 false，新实参仍按函数退出规则析构。
- `pop(&mut Array<T>) -> Option<T>` / `values.pop()` 支持拥有型元素，非空时转移末元素，空数组返回 None。
  `borrow_ref(&Array<T>, UInt64) -> &T` / `values.borrow_ref(index)` 支持拥有型元素的只读借用；
  `borrow_mut_ref(&mut Array<T>, UInt64) -> &mut T` / `values.borrow_mut_ref(index)` 提供独占借用。
  越界（包括空数组）产生带位置的运行时错误；不分配、复制或移出元素。
- `take_last(&mut Array<T>) -> T` / `values.take_last()` 整体移出末元素，保留容量；空数组产生带位置的运行时错误。
  Copy 数组也支持该方法；`get`、Element 视图和 Slice 的复制读写仅支持 Copy 元素。
- `borrow_ref` 返回资源本身的共享引用，可读取 Copy 字段、调用 `&self` 方法，并重借用内部拥有字段。
  多个共享借用可以同时读取；每个派生引用都保留整个原数组的借用依赖，不按索引或字段证明独立性。
  最后一次使用前，禁止扩容、push、set、pop、take_last、release、移动及覆盖原数组；之后恢复修改权限。
  同步 helper 可传递和返回来自借用输入的引用；不能返回局部或按值输入数组的元素引用。
  这两个直接引用接口接受拥有型元素及无引用 Copy 元素；含引用 Copy 元素继续使用 Element 读写。
- `borrow_mut_ref` 允许原地修改 Copy 字段、调用 `&mut self` 方法及重借用内部拥有字段，
  也可直接匹配枚举元素：`match values.borrow_mut_ref(index)`。
  引用保留整个原数组的独占借用，活跃时不能再借用另一个索引或修改原数组；最后使用后恢复权限。
  可通过 `mem.replace` 替换整个元素或其拥有字段并取得旧值。直接按值读取不能移出资源。
  String 元素只允许整体替换，不能修改文本字节；派生的 `bytes()` 视图继续借用整个原数组。
- `release`、覆盖、作用域退出和失败清理按索引逆序析构剩余元素。单个记录按字段声明顺序清理子拥有者。
  已释放的旧元素不重复清理，尚未交出的右侧新实参仍保留清理责任。
- 普通函数、方法、记录和透明别名可以使用拥有型泛型实参，特化后重新检查移动与借用；枚举和元组也支持拥有者。
  无引用元素的 `Array<T>` 拥有者、数组视图及元素资源引用可以进入普通 `@suspends` 调用链、
  `join`、`race` 和 `scope/branch`；含引用元素数组、显式 Arena 能力和容器宿主 ABI 仍受原有限制。
  共享元素资源引用可进入局部借用聚合，独占引用仍不能；不能通过 `*p` 移出资源；可通过 `*p = next` 替换整个资源，也不能通过共享引用取得独占访问。
  枚举元素支持 `match values.borrow_ref(index)`，载荷借用仍依赖整个原数组。

```joky
import joky/array.{type Array}
struct Resource { id: Int32, values: Array<Int32> }

fn inspect(values: &Array<Resource>) -> Int32 {
    let resource = values.borrow_ref(0)
    resource.id // 元素仍在数组中，由数组负责清理。
}
```

完整示例见 [owning_arrays.jk](../examples/owning_arrays.jk)，输出 42、20、22。

元素与切片借用使用独立的只可借用目标 `Element<T>`、`Slice<T>`，分别从 joky/element 和 joky/slice 导入：

```joky
import joky/array
import joky/element
import joky/slice

fn borrowed_answer() -> Int32 {
    var values = array.new::<Int32>()
    array.push(&mut values, 20)
    array.push(&mut values, 21)
    let region = array.slice_mut(&mut values, 0, 2)
    let item = slice.borrow_mut(region, 1)
    let old = element.read(item)
    element.write(item, old + 1)
    // item 最后使用后恢复 region，region 最后使用后恢复 values。
    let answer = slice.get(region, 0).unwrap_or(0) + slice.get(region, 1).unwrap_or(0)
    array.push(&mut values, 99)
    answer
}
```

- array.borrow / borrow_mut 返回 `&Element<T>` / `&mut Element<T>`；element.read 复制 T，element.write 替换 T。
- array.slice / slice_mut 返回 `&Slice<T>` / `&mut Slice<T>`。区间是半开 [start, end)，必须满足 start <= end <= len，允许空切片。
  借用构造越界会报告带位置的运行时错误；slice.get / set 的越界仍返回 None / false。
- slice 提供 len、is_empty、get、set、borrow、borrow_mut、slice、slice_mut；子切片索引相对当前切片。
  元素借用不分配；Array 的完整切片和 Slice 的完整子切片复用来源头部，不额外分配。
  其他区间分配一个计入任务预算的头部，不复制元素，新头部在根任务结束时回收。
- 普通 API 派生的视图借用整个原始缓冲区，不证明不同索引或区间互不重叠；
  序列模式在成功长度检查后可证明同一模式中的元素和余段不重叠。共享视图允许共享读；
  独占视图阻止其他冲突读写，子视图最后使用后恢复父权限。视图存活时不能冲突修改、扩容、pop、移动或覆盖拥有者。
- element.read / slice.get 的复制值不延长存储借用；复制出的普通共享引用仍保留元素内容来源。
  Element/Slice 不能按值使用，其视图继承数组视图的不可存储和宿主限制；无引用元素视图可跨挂起。
  可通过明确声明形状的泛型 helper 或跨模块别名传递，不能返回局部拥有者的视图。
- 取独占借用后求值的后续实参不能冲突读取原数组；先计算复制值，再调用 element.write / slice.set。
  含共享引用元素的写入沿用任务期存储契约，不能写入局部栈借用。

### 范围切片语法

Array、FixedArray 和 Slice 支持 `&values[a..b]` / `&mut values[a..b]`，分别返回
`&Slice<T>` / `&mut Slice<T>`。半开区间可省略端点，`[..]` 借用整个序列，`[..end]` 从零开始，
`[start..]` 延伸到当前序列的末尾。闭区间用 `a..=b`，两个端点都要写出。

```joky
fn adjust() -> Int32 {
    var values = [10, 20, 30, 40]
    let part = &mut values[1..=2]
    for value in &mut *part { *value += 1 }
    values[1] + values[2] // 52
}
```

显式端点要求 UInt64，字面量按索引上下文定型；已定型的其他整数需显式转换。
基值和显式端点按源码顺序各求值一次，后续端点修改变量不改变已经取得的起点。
省略终点时，长度取自已经求值的基值，子切片使用当前视图的长度。
表达式支持挂起，恢复不会重放端点；源存储仍须满足普通借用及跨挂起要求。

半开区间必须满足 `a <= b <= len`，允许空切片；闭区间必须满足 `a <= b < len`，
逆序、越界或无法转换的最大值终点均为带位置的运行时错误，不能通过加一环绕变成合法区间。
切片索引相对当前视图，支持继续借用子切片。视图不复制元素；Array 完整切片和 Slice 完整子切片复用来源头部，其他情况分配切片头部；
借用覆盖整个来源，不能同时创建两个独占视图来假定它们互不重叠。

这里直接使用索引位置的范围语法，不创建/推进 Range 迭代器；暂不支持 `values[r]`
这样的 Range 变量、范围函数调用或字符串切片。Slice 是只可借用目标，
不能通过裸 `values[a..b]` 取得按值结果。可运行示例见 [range_slices.jk](../examples/range_slices.jk)。

### 拥有型元素的切片借用

拥有型元素也支持 `Array.slice` / `slice_mut` 及 `slice.slice` / `slice_mut` 子切片，
沿用半开区间检查；索引相对当前切片，空切片可以继续创建空子切片。

- `slice.borrow_ref(&Slice<T>, UInt64) -> &T` /
  `slice.borrow_mut_ref(&mut Slice<T>, UInt64) -> &mut T` 接受拥有型及无引用 Copy 元素，
  越界产生带位置的运行时错误。可调用方法、借用字段、共享/独占匹配枚举，
  并通过 `mem.replace` 替换整个元素或其拥有字段，旧值交给调用者清理。
- `len` / `is_empty` 可用于拥有型切片；`get` / `set` 及 Element 接口
  继续仅支持 Copy 元素，不能从借用切片直接移出资源。
- 每层子切片和元素引用都保留整个原数组的借用依赖，不证明不同区间或索引独立。
  活跃子借用阻止冲突访问父视图；最后使用后恢复父权限，所有视图最后使用后恢复数组权限。
  切片不拥有元素，不释放元素；替换后的新元素仍由原数组负责清理。
- 同步泛型 helper 和跨模块别名可传递、返回来自借用输入的切片或元素引用；
  不能返回局部或按值输入数组的视图；切片视图不能存入聚合，共享拥有元素引用可组成局部借用聚合。
  两者不能存入 arena 对象或通过宿主 ABI 传递；无引用元素视图可传入挂起函数。
  Array 完整切片和 Slice 完整子切片复用来源头部。其他区间若能证明头部不逃逸，
  且没有旧别名跨越同一构造点的下一次执行，就使用函数局部存储，循环复用同一位置；
  可跨顺序挂起，头部空间随函数帧回收。当前覆盖直接调用及简单转发 helper。
  返回、保留或不能证明安全的头部仍计入任务 arena 预算，在根任务结束时回收；
  这项优化不改变载荷借用规则，也不承诺在最后一次使用时立即释放局部存储。

完整示例见 [owning_slices.jk](../examples/owning_slices.jk)，三后端输出 21、42、3。

源码接口见 [element.jk](../src/stdlib/element.jk) 和 [slice.jk](../src/stdlib/slice.jk)。

实现见 [array.jk](../src/stdlib/array.jk)，示例 [arrays.jk](../examples/arrays.jk) 在三后端均输出 42。
push/pop 和扩容策略写在 Joky 中；初始化前缀的搬迁由受检 transfer 原语完成。`joky/internal/buffer` 仅供编译器绑定的标准库定义使用，
普通源码不能导入或重导出它，也不能通过同名文件或 extern 获得原语能力。
单个或多个拥有字段的记录及整体移动的拥有型数组元素已开放；无引用元素的 `Array<T>` 已可跨普通语言挂起，
但独占引用元素、数组视图元素及宿主 ABI 仍未开放；
详见[数组存储与所有权契约](array-storage-ownership.md)。

### 拥有记录与 Copy 元数据

Array 是名义结构体，唯一字段为私有的内部 Buffer；点调用来自普通 `impl<T> Array<T>`，不对数组方法做特殊解析。
用户也可定义具有一个或多个拥有字段和 Copy 元数据的结构体，并继续逐层包装：

```joky
import joky/array.{type Array}

struct Batch<T> {
    version: UInt64
    values: Array<T>
    sorted: Bool
}
impl<T> Batch<T> {
    fn new() -> Self { Self { version: 0, values: Array.new::<T>(), sorted: true } }
    fn push(&mut self, value: T) {
        self.values.push(value)
        self.version = self.version + 1
        self.sorted = false
    }
    fn len(&self) -> UInt64 { self.values.len() }
    fn into_array(self) -> Array<T> { self.values }
    fn release(self) { self.values.release() }
}
```

- 记录可包含一个或多个拥有字段和任意数量无引用 Copy 字段（包括 Unit），拥有字段不必位于首位。
  各拥有字段可有不同的元素类型，也可嵌套其他拥有记录。记录本身非 Copy；传参、返回和绑定整体移动全部拥有权。
  可移出所选字段（包括多缓冲区子记录）；这会消费整个原记录，之后连兄弟字段和元数据也不能使用。
  元数据支持直接及经借用包装读取/赋值；拥有字段和无引用 Copy 元数据均可共享或独占重借用。
  活跃字段视图借用整条拥有记录；var 可整体重新赋值，但不能通过单字段赋值复活已消费记录。
- 局部记录与元组使用相同的成员组合规则：独立、无引用存储内容的拥有字段可与共享引用、
  含共享借用的 Copy 聚合组合，字段顺序、嵌套及泛型包装不改变资格。
  例如 `struct Mixed { owned: String, view: &String }` 合法，但不能让 `view` 借用同次移入 `owned` 的值。
  每个共享借用均满足[跨挂起借用](#跨挂起借用)规则时，记录可跨普通挂起保存、传参和返回；
  借用来源须持续存活且无冲突。含借用的拥有记录仍不能存入 Array、arena 或作为拥有值跨任务传递。
- 借用记录或其字段保守地依赖整条记录的底层缓冲区，沿用全部冲突检查和共享元素引用来源。
  从 `&Batch<T>` / `&mut Batch<T>` 可重借用拥有字段或无引用 Copy 元数据；独占字段借用可交给 `mem.replace`，直接按值读取仍被拒绝。
  模块内可写 `&self.values` / `&mut self.values`；同步 helper 可返回来自借用输入的字段视图。
- 字段默认私有，仅定义模块内可访问，适用于构造、读取、赋值和借用；显式 `pub` 字段在类型
  可见时可跨模块访问。模块内函数与 impl 均可访问自己的私有字段，跨模块泛型实例保留定义作用域。
  旧 `private` 修饰不再支持并报迁移诊断；`private: Int32` 仍是名为 private 的合法字段声明。
- 单字段包装链复用稳定缓冲区句柄；混合记录及其外层包装使用编译器私有的稳定局部存储。
  var 拥有记录可替换拥有字段：先求值右侧，再析构旧字段，成功后转入新值；其他字段保持有效。
  移出后的剩余字段仍在原记录作用域退出、失败或整体覆盖时自动清理；单一拥有者的显式 release 仍可提前释放。

多个拥有字段使用相同的 struct/impl 语法，无需额外标记：

```joky
struct Columns {
    names: Array<Int32>
    scores: Array<Int64>
    version: UInt64
}
fn columns() -> Columns {
    Columns { scores: Array.new::<Int64>(), version: 1, names: Array.new::<Int32>() }
}
```

字段按构造表达式顺序初始化，完整记录按字段声明顺序析构；构造中途退出只清理已初始化字段。

Copy 或拥有型 struct 支持以 `..base` 补齐未显式指定的字段，不依赖 Default trait：

```joky
let options = http.Options { max_connections: 4, ..http.Options.default() }
let limits = json.Limits { max_depth: 16, ..json.Limits.default() }
```

- `..base` 最多一个且必须位于末尾，可带尾随逗号；允许 `Type { ..base }`。
  字段分隔沿用逗号或换行，显式字段支持简写；重复字段仍报错。
- 显式字段按源码顺序各求值一次并保存结果，之后 base 求值一次，再补齐其余字段。
  即使显式字段已列全或结构体为空，仍求值并检查 base。表达式支持正常的失败、返回及挂起规则。
- base 必须是同一具体 struct 类型的值，包含相同的泛型实参；可从 base 推导类型及常量参数。
  不改变泛型参数、不自动解引用或调用 Clone；Copy 类型从共享引用复制时显式写 `..*base`。
- Copy base 仍可使用，固定数组字段按值复制，共享引用字段保留原借用来源。
  拥有型 base 整体被消费，即使所有字段都被覆盖也不能再用；保留的拥有字段转入结果，
  保留的 Copy 字段复制。泛型无需额外 Copy 约束，按实际字段类型复制或移动。
- 被覆盖的旧拥有字段在更新表达式结束前按原记录的析构顺序清理；其余字段先转移，
  清理失败时结果不发布，已求值的新字段和已转移字段仍恰好清理一次。
  原记录有活跃借用时不能消费；不能从 `&T`／`&mut T` 移出拥有型 base，也不保留部分可用的 base。
  含独占引用的非 Copy、非拥有记录仍不支持结构更新。
- 所有字段必须在构造处可见，包括由 base 补齐的字段；`..base` 不能绕过私有字段构造限制。
  嵌套配置使用嵌套结构更新，不支持 `limits.max_depth: value` 形式的字段路径。

```joky
fn take_scores() -> Array<Int64> {
    let value = columns()
    value.scores  // 返回该字段；value 不再可用，names 在此作用域结束时清理
}
fn replace_scores() -> UInt64 {
    var value = columns()
    value.scores = Array.new::<Int64>()  // 清理旧 scores，保留 names 和 version
    value.version
}
```

嵌套路径同样适用；借用冲突检查仍覆盖原记录。
拥有局部字段可直接赋值；通过独占引用替换拥有字段可写 `record.field = next` 或 `(*record).field = next`，新值写入后清理旧值。需要返回旧值时使用 `mem.replace(&mut record.field, next)`。右侧不能消费目标记录后再用字段赋值复活它。

## 受检循环图构造

`graph { ... }` 使用当前任务的隐式 arena，完成后统一封存，并返回所选根节点的 `&T`：

```joky
struct Node { value: Int32, next: Option<&Node> }
fn make_cycle() -> &Node {
    graph {
        let a = graph.alloc(Node { value: 20, next: None })
        let b = graph.alloc(Node { value: 22, next: None })
        graph.link(a.next, b)
        graph.link(b.next, a)
        a
    }
}
```

- `let a = graph.alloc(value)` 创建**构造句柄**，不是可读取的普通引用。必须直接写在构图块顶层，
  使用无类型注解的 let；初始化值必须是完整的 Copy 记录，类型由初始化值决定。
  泛型记录可在初始化表达式中显式指定类型参数，graph.alloc 本身不接受类型实参。
- 句柄只能用于 graph.link 的端点或块末尾的根节点；不能读取字段、赋值、复制、装进普通值、
  &*p、作为普通函数/方法实参或带出构图块。普通数据在初始化前按现有表达式规则计算。
- `graph.link(a.next, b)` 把目标字段写为 Some(b)。两端都必须是当前组的句柄；
  目标必须是标准库 Option<&T>，T 与 b 的记录类型一致。别名和显式导入保持名义身份；
  自定义的同形枚举不算 Option。允许 `a.edges.next` 这样的内联记录路径，不允许穿过引用解引用。
- 支持自环、多节点环、异型节点、共享子节点和泛型节点。未连接的字段保留初始化值（例如 None）；
  同一字段可以连接多次，最后一次生效。初始化也可保存已有共享引用，但其借用仍保留至任务结束。
- 块末尾必须是本组的一个裸句柄名，不能带尾随分号；正常结束时撤销**所有节点**的构造能力，
  返回根的共享引用，无需也不提供 graph.seal。封存后整个组只读，包括数据字段及未选作根的节点。
- 首版 alloc/link 为直线构造操作：不能放进条件、循环或嵌套普通块；不支持嵌套 graph。
  可以在外部循环中反复执行完整的构图块，也可以在块内用 if/match/while 计算普通数据。
  return 或跳到块外循环的 break/continue 被拒绝；块内普通循环可正常 break/continue。
- graph 块不创建独立 arena，也不在退出时回收；包括未连接节点在内的所有分配随根任务统一释放。
  初始化、后续计算或分配失败走同一任务清理路径，不发布半成品。构图块本身必须同步，
  可以位于 `@suspends` 函数内，但块内不能调用挂起函数；封存后的图可跨后续挂起保留。
  不开放跨函数构造句柄、跨 arena 连接或运行中可变图。遍历环时仍需自行限定步数或记录访问状态。

`graph` 仅在表达式中接 `{` 时引入构图块。块内的 graph.alloc/graph.link 是构造操作；
块外已绑定的同名模块和普通值仍按原有规则解析。示例见
[arena_cycles.jk](../examples/arena_cycles.jk)，JIT、解释器和 AOT 均输出 42、42。

## 泛型函数

函数可声明一个或多个类型参数，由调用实参与明确的期望返回类型共同推导，也可在调用时完整指定。
期望类型来自绑定标注、函数返回类型或已确定的形参；支持嵌套调用与透明别名。
已有约束必须一致，未确定参数仍报错，不从后续语句反推，也不引入隐式数值转换：

```joky
fn identity<T>(value: T) -> T { value }
fn first<T, U>(left: T, right: U) -> T { left }
fn swap<T, U>(pair: (T, U)) -> (U, T) {
    let (a, b) = pair;
    (b, a)
}

fn example() -> Int64 {
    let small = identity(42)                 // Int32
    let wide = identity::<Int64>(4294967295)
    let (valid, saved) = swap((wide, true))
    if valid { first(saved, small) } else { 0 }
}
```

- 类型形参和显式类型实参用逗号分隔，允许尾随逗号；不接受空列表、重复形参或 `_` 占位。
  泛型函数的完整显式实参也可独立产生函数值，如 `identity::<Int32>`。普通函数、整数转换内建函数、
  非泛型枚举构造及 VM 特殊调用不接受类型实参；`<`、`>`、`<<`、`>>` 仍按原运算符解析。
- 类型参数只在所属函数签名及函数体的类型注解内有效，可以进入元组。不同函数中的同名参数具有不同身份。
  参数遮蔽同名模块类型；不能把被遮蔽的模块记录或枚举当作该参数的构造函数。
- **泛型类型实参允许值及局部借用**：支持 Copy 数据、拥有者，以及合法的 `&T`、`&mut T`，包括 String、Slice 和游标的引用。
  普通调用、泛型函数值及透明别名共用资格检查；裸视图、Arena 能力和宿主 opaque 类型不能绑定到 T。
  类型实参资格不授予存储权限：实例化后的记录字段、枚举载荷、元组、Array 与 alloc 继续检查各自支持的成员及借用来源。
  普通独占引用及 Slice 视图仍不能直接存入记录、枚举或元组；已经支持的局部游标包保持原规则。
  无约束 T 按可移动值检查；重复使用、从共享引用按值读取等复制操作需要声明 `T: Copy`。
  缺失约束在模板定义时拒绝，不会等到 String 等拥有型实参出现才报错。
  独立泛型函数值也检查相同的 Copy、trait、关联类型等式及 callable 契约，`identity::<String>` 合法。
  局部借用经函数值调用时仍需满足其逃逸契约；`@noescape` 允许不保留实参的调用，返回引用的函数值不能据此视为不逃逸。
  泛型函数可声明固定类型的 String / opaque 参数或返回值，它们遵循各自宿主与生命周期规则。
- 推导先收集实参中已有的类型，再为仍未确定的整数字面量默认 Int32；例如 `first(1, true)`
  得到 `T = Int32, U = Bool`。重复出现的同一类型参数必须完全一致，没有隐式宽化。
  显式类型实参可以给未定型字面量提供上下文，`identity::<UInt64>(0xffff_ffff_ffff_ffff)` 合法。
- 明确的绑定、返回和已确定形参类型参与推导，例如 `let n: Int64 = identity(1)`。
  这个上下文也传入嵌套的泛型调用。例如 `let n: Int64 = identity(identity(3000000000))`
  和 `let value: Option<Int64> = Some(identity(3000000000))` 中的字面量都定为 Int64。
  期望返回类型先约束未定参数，再与实参类型校验；已有不同整数类型仍不隐式转换。
  没有期望类型或实参信息时需要显式类型实参；不从后续赋值或调用做跨绑定推导。
- **所有泛型函数在定义时检查，包括未使用的函数**。T 是任意允许的值类型，不能对它执行算术、
  比较、整数转换、未知字段访问或构造；`fn bad<T>(x: T) -> T { x + x }` 因缺少能力约束而报错。
  可以移动、返回 T，操作显式元组结构，并调用满足约束的其他泛型函数；固定 Int32 等类型上的操作不受影响。
  `Copy` 是编译器内建的结构能力，不能由用户实现；它可与普通 trait 约束组合，如 `T: Copy + Eq`。
  记录、枚举与透明别名也支持 `T: Copy`，例如 `struct Pair<T: Copy> { left: T, right: T }`；实例化时检查约束。
  共享引用（包括 Slice 视图）及已支持的共享借用聚合也满足 Copy，复制不会解除借用；独占引用不满足 Copy。
  Copy 只允许复制，Array、alloc 及聚合成员仍独立检查存储资格。
  类型声明暂不支持普通 trait 或 callable 约束；函数的 `Copy` 可与 callable 约束组合，
  实参必须同时具备复制与调用能力，不会因此让可变或拥有型闭包变成 Copy。
  仅复制元素的接口（例如 Array.get、List.front 和 Slice.get）要求 Copy，拥有型元素通过借用或移出接口访问。
- 复制模板应明确写出能力：`fn duplicate<T: Copy>(value: T) -> (T, T) { (value, value) }`。
  分支、循环、别名及聚合中的重复移动也在定义时检查；关联类型未确定时同样不假定 Copy。
- 同步及 `@suspends` 泛型调用共用现有求值顺序、快照、失败、Pending、取消与代码保活机制。
  普通函数不能调用挂起函数；`join` 分支可调用挂起函数或使用块，返回按源码顺序组成的结果元组（全 Unit 时仍为 Unit）。
- 编译期按“函数声明 + 具体类型实参”缓存实例。别名复用实例，不同名义类型分别实例化；
  同型递归与互递归可用。每个函数最多 64 个类型与常量参数；每次模块编译的泛型实例与隐藏闭包入口
  合计最多 4096 个，同一次编译中导入的标准库实例也计入。新实例依赖链最多 32 层；缓存命中不增加实例或层数。
  数量超限分别报告已用泛型实例、闭包入口及本次请求数；深度超限报告请求深度，均在编译期报 `resource_limit`。
- 泛型模板及内部实例不公开导出，也不能直接经 `VmEngine` 或 `vm.register_int32_0/1/2` 调用 / 注册。
  为宿主声明普通、具体签名的包装函数，例如 `fn identity_int32(x: Int32) -> Int32 { identity(x) }`。
  `__joky_generic_`、`__joky_closure_`、`__joky_callable_` 为编译器保留的函数前缀，CLI 的 `main` 不允许类型参数。

泛型记录、枚举、透明别名、固有 impl 和方法独立类型参数已实现，见[泛型记录](#泛型记录)、[泛型枚举](#泛型枚举)、[泛型类型别名](#泛型类型别名)、[泛型固有 impl](#泛型固有-impl)和[方法类型参数](#方法类型参数)。静态 trait 与能力约束见[静态 trait 与泛型约束](#静态-trait-与泛型约束)。泛型 extern 仍未实现；常量参数见下节。同步及挂起函数值、同步匿名函数与闭包见下一节。完整示例见 [generics.jk](../examples/generics.jk)。

### 常量参数与 FixedArray 类型

函数、记录、透明别名和固有 impl 可以声明 `const N: UInt64`，与类型参数按声明顺序混排，
总数最多 64 个。常量实参接受非负整数字面量或当前声明的常量参数；不同进制的同值字面量
规范化为同一值。N 在函数体中是只读 UInt64，具体实例直接使用立即值，不增加运行时形参。

```joky
fn constant<const N: UInt64>() -> UInt64 { N }
fn forward<const N: UInt64>() -> UInt64 { constant::<N>() }
struct Tag<T, const N: UInt64> { value: T }
impl<T, const N: UInt64> Tag<T, N> {
    fn length(&self) -> UInt64 { N }
}
```

省略显式参数时，可从普通输入的类型结构推导 N，例如 `Tag<Int32, 4>`；不从预期返回类型猜测。
显式列表必须给齐所有非 callable 参数，仅允许省略末尾可推导的 callable 参数；泛型函数取值
必须给齐全部参数。常量参数不能被普通形参、局部绑定或闭包形参遮蔽，可以遮蔽模块常量。
枚举声明、trait 声明与 trait impl 暂不接受常量参数，依赖生成 trait impl 的 derive 也不开放。
不接受负数、超 UInt64 范围值、运行时变量、模块/关联常量、常量运算、默认值或 `_` 占位。
关联常量定义也不能依赖尚未实例化的 N；需要读取 N 时使用普通方法返回值。

`import joky/fixed_array.{type FixedArray}` 提供 `FixedArray<T, N>` 类型；它不在 prelude 中。
长度属于类型身份，支持透明别名、嵌套数组和有限聚合。
元素接受固定数值、Bool、Rune、Unit、无引用 Copy 聚合，以及 String、Array、List、Map、Set 和它们组成的
普通记录／元组／枚举／嵌套 FixedArray，包括 Option<String>。完整元素树仍拒绝引用、Ptr、函数值、opaque、闭包、
资源、dyn 和循环元素类型；零长度与 phantom 参数也不能绕过检查。
泛型 `FixedArray<T, N>` 本身不要求 T: Copy，具体存储资格在实例化时检查。

元素为 Copy 时，数组及含数组的 Copy 聚合具有值语义：赋值、传参、返回和整数组解引用读取
取得独立副本。含拥有元素时按值操作移动所有权，原绑定不能继续使用，包括 `FixedArray<String, 0>`。
支持普通记录同时包含 String／Array／List／Map／Set 与 FixedArray 字段，也支持外层 Option/Result 包装这些数组。
整个数组及元素可共享／独占借用，支持解引用写入和 `joky/mem` 的 replace/swap。
拥有元素可经借用读取、解构移出，或用 replace 取出并补入新值；不会隐式 clone。

用 `joky/fixed_array` 的模块函数构造固定长度数组，再通过数组方法读取或借用。

| 函数 | 行为 |
| --- | --- |
| `repeat::<T, N>(value)` | 要求 T: Copy，value 只求值一次，复制为 N 个元素 |
| `from_fn::<T, N>(init)` | 接受 `FnMut(UInt64) -> T`，按 0 到 N−1 顺序调用，支持函数指针、Fn 和 FnMut 闭包 |
| `values.len()` / `values.is_empty()` | 返回 UInt64 长度 / Bool |
| `values.get_ref(index)` | 返回 `Option<&T>`，越界返回 None |
| `values.get(index)` | 要求 T: Copy，返回元素副本 `Option<T>`，越界返回 None |
| `values.set(index, value)` | 替换并清理旧元素，成功返回 true，越界返回 false 并清理传入值；value 在检查前按普通实参求值 |
| `borrow_ref(&array, index)` / `borrow_mut_ref(&mut array, index)` | 返回 `&T` / `&mut T`；越界产生受检运行时错误 |
| `slice(&array, start, end)` / `slice_mut(&mut array, start, end)` | 返回 `&Slice<T>` / `&mut Slice<T>`；检查 `start <= end <= N`，允许空区间 |

N=0 和零大小元素合法；空数组的 from_fn 不调用回调，但仍清理回调环境。
单维长度与完整值逻辑工作量均不超过 65,536，对象字节数不超过 64 MiB 且受目标地址空间限制。
载荷、拥有字段清理描述和登记占用任务 arena 预算，退出作用域后回收；部分初始化失败或取消也清理已构造元素。
数组的语言 Copy 语义不意味着共享载荷。

支持含数组记录/元组/Option/Result 的构造、字段操作、模式匹配/解构及分支合并。
Copy 元素嵌套数组的 `get` 返回独立的 `Option<FixedArray<…>>`；from_fn 回调也可以返回数组或含数组的普通聚合。
外层包装仍计入完整值限额，例如内层工作量已达 65,536 时，额外 Option 标签会使 get 的结果超限。

动态 `Array<T>` 可内联存储上述含数组的普通值，支持覆盖、扩容、移出和释放；仅 Copy 元素可读取副本。
已有副本不受容器迁移或后续修改影响。支持其元素引用／切片，以及固定数组的元素引用和切片。
切片复用 `joky/slice` 的读取、写入、子切片和元素借用操作，可从嵌套数组、记录字段及 Array 元素继续派生。
同一固定数组的所有下标保守共用借用范围；空切片、N=0 和零大小元素也保留来源与独占限制。
视图存活时禁止冲突访问、整体替换或结束来源；来自 Array 元素的视图也阻止父容器扩容、替换及移出。
最后一次使用后可重新赋值或扩容。同步 helper 可返回来自引用参数的视图，不能返回局部数组或按值参数副本的视图；
模块函数、方法、函数值和泛型 helper 沿用相同的来源与 noescape 检查。
元素引用不创建视图头部；FixedArray 初次切片需要一个头部，所得 Slice 的完整子切片复用已有头部。
初次切片也适用上述局部头部复用：能够证明不逃逸且旧别名不跨迭代的构造点使用函数局部存储，
支持完整区间、空切片、零大小元素和跨顺序挂起。简单转发 helper 可在调用点展开后参与分析。
未优化的头部仍计入任务预算并保留到根任务结束，反复创建仍可能耗尽预算。
所有头部均不拥有或保活载荷，载荷仍按作用域及时回收。
List 元素、Map 的键／值及 Set 元素可包含上述固定数组，支持有限嵌套与泛型包装。
键操作仍要求现有 Hash/Eq 协议：FixedArray 本身没有这些实现，
可以使用含固定数组字段并实现借用键协议的普通记录；空 Set<FixedArray<…>> 的构造不代表支持插入。
循环元素图及含引用存储仍不接受此组合。
支持 Local 挂起函数中的数组值、参数/返回、join/race 结果及 branch 按值捕获；已有
Array<FixedArray> 也可跨挂起。安全引用和切片可随来源跨挂起；只读跨 worker 输入遵守作用域借用规则。
branch 发布前复制 Copy 捕获或移动拥有捕获；返回值在接收方取得所有权前保活。
Parallel 对位置字段使用独立快照，拥有字段经受检 Buffer 树交接，保留同样的元素类型限制。
普通闭包捕获、显式 Arena/alloc 存储、持久实例/状态域及普通 direct/CPS 宿主值边界仍不支持。
from_fn 的初始化回调保持同步；它与普通挂起函数的按值传参是不同能力。
兼容数组字段与同步引用可按[固定数组与 C 指针适配](#固定数组与-c-指针适配)跨 C 边界；数组字面值及下标访问见上文；尚无默认 Eq。
首版 F0–F5 已验收，历史覆盖与限制见 [FixedArray 记录](fixed-array-storage-ownership.md#f5集成验收与文档发布)；跨挂起与跨任务扩展见 [TP8](task-parallel-executor.md#18-tp8-fixedarray-跨挂起与跨任务)，
拥有元素扩展见 [W6k](startup-worker-configuration.md#1317-w6kfixedarray-拥有元素)。

## 函数值

同步或挂起的无捕获语言函数都可作为 Copy 值保存、传参、返回，也可存入记录、枚举、元组和 Array。
类型写作 `fn(Int32) -> Int32`；参数及返回类型精确匹配，不隐式转换函数签名。

```joky
fn increment(x: Int32) -> Int32 { x + 1 }
fn identity<T>(x: T) -> T { x }
fn apply<T, U>(value: T, transform: fn(T) -> U) -> U { transform(value) }
fn choose() -> fn(Int32) -> Int32 { increment }
fn example() -> Int32 {
    let transform: fn(Int32) -> Int32 = increment
    let same = identity::<Int32>
    let selected = choose()
    if selected(41) == 42 { apply(same(41), transform) } else { 0 }
}
```

- 普通函数名及导入别名直接取值；限定名遵守模块可见性。泛型函数取值必须提供完整显式类型实参，
  共用普通调用的资格、Copy、trait、关联类型等式和 callable 约束检查，然后复用单态化缓存。不能把整个泛型模板作为值传递。
- 调用沿用 `f(args)` 和记录函数字段 `holder.run(args)`；先读取并快照被调用值，再从左到右计算实参。
  实参修改原绑定或挂起后恢复，不会更换已经选中的目标。函数值局部绑定优先于同名函数；
  非函数局部值不改变原有普通函数名和整数转换内建函数的查找规则。
- 调用后缀适用于任何表达式：`(f)(41)`、`choose()(41)`、`callbacks[0](41)` 和
  `optional!(41)` 都调用求得的函数值。每层调用先求出目标，再从左到右计算实参；
  不可调用的值报类型错误。同一行的独立表达式须用分号分隔，换行规则见后文。
- 参数和返回类型的别名、泛型替换、跨模块名义身份都递归检查。共享函数类型图缓存比较与替换，
  函数类型嵌套最多 256 层，引用目标中的函数类型展开另限 32 层；递归函数类型别名
  和包含自身签名的递归值布局仍拒绝。
- 间接调用保守视为可能失败、分配并保留普通引用。它沿用 arena 的存储和独占借用检查，
  不承诺“不保留参数”：局部借用不能传入未知函数值，独占借用被保留后也不能重新访问原对象。
  需要这种调用时使用满足现有存储契约的 arena 引用；精确的非保留效果留待后续设计。
- 被引用的目标必须是语言函数；extern、转换内建函数与方法取值尚未开放；零捕获匿名函数可转换成签名和效果匹配的函数指针。
  需要宿主操作时声明效果匹配的语言包装函数。函数值都可跨 Pending 保存，调用时保留同步或挂起约定。
- 函数值不能跨 C / 宿主 ABI，也不与 Ptr 或 `vm.Function` 互换；没有空函数值、整数转换、相等比较或裸地址访问。
  含函数值的语言签名不作为宿主入口导出。标量入口保留原接口；任务和旧模块快照持有其可达代码，
  在重载、取消或 VM 丢弃时，仍不会提前释放尚可执行的函数代码。

完整示例：[function_values.jk](../examples/function_values.jk)。

### 同步匿名函数与闭包

匿名函数写作 `|x: Int32| { x + 1 }`，零参数写作 `|| { 42 }`；返回类型可推导或显式标注，如 `|| -> Int32 { 42 }`。
旧的 `fn(...) { ... }` 与 `move fn(...) { ... }` 匿名写法不再支持，具名函数与 `fn(...) -> T` 类型保持原语法。
`||` 在表达式起始位置引入零参数闭包，在已有左操作数后表示逻辑或；闭包体必须用块。
已知函数类型或 callable bound 可给参数提供上下文；单独的 `let f = |x| { x + 1 }`
缺少输入类型而拒绝。立即调用写 `(|x: Int32| { x + 1 })(41)`；与其他表达式共用调用后缀，
`factory()(x)` 和 `(f)(x)` 同样表示函数调用。

```joky
fn apply<T, U, F: FnOnce(T) -> U>(value: T, transform: F) -> U { transform(value) }
fn example() -> Int32 {
    let offset = 10
    let add = |x: Int32| { x + offset }
    apply(32, add)
}
```

普通闭包自动借用自由变量的整个根绑定；`move |参数|` 复制 Copy 捕获、转移拥有值与其他闭包。
每个字面量在所属函数实例内有独立环境类型。无拥有槽、无独占捕获的只读 Fn 借用环境可局部复制；
所有副本保留捕获来源及生命周期。可变环境与无引用 move 环境仍不可复制，后者即使零捕获也保留拥有身份。
无捕获的普通同步闭包保持 Copy，且满足无引用存储资格，可直接用作普通迭代适配器的回调，
或存入含拥有字段的泛型记录，无需添加 `move`；存储资格不改变闭包的调用能力和复制规则。
它及其合法包装可进入 `Option`、`Result`、普通枚举、动态数组与 arena，并使用普通读取、
`mem.replace` 和 `mem.swap`；泛型、容器元素与内存布局仍检查整个值的资格。
闭包表示不受外围函数的 `@suspends` 影响；只有目标类型明确为函数指针时才做对应转换。
只有无捕获且签名匹配者可转换成 `fn(...) -> ...` 指针。`move` 是保留字。

| 能力 | 直接调用规则 |
| --- | --- |
| `Fn` | 共享访问，可重复调用；`let` 即可 |
| `FnMut` | 独占访问，可重复调用；按值环境须绑定为 `var`，也可经 `&mut F` 调用 |
| `FnOnce` | 消费环境，只保证一次调用，可移出无引用拥有捕获；不要求 `var` |

`Fn` 满足 `FnMut` 与 `FnOnce`，`FnMut` 满足 `FnOnce`。三者是编译器内建的同步泛型约束，
不是可由用户实现的普通 trait，也不能被同名类型、trait、类型参数或类型导入别名遮蔽。
同步语言函数指针也满足这些约束。模板按声明的能力检查，包括未使用的定义；具体实例再复核
布局、借用与清理。仅声明 `FnOnce` 的 helper 不能调用两次；另有 Copy 约束时可调用不同副本。
`FnMut` 的按值参数可直接声明为 `var operation: F`，或先移入局部 `var`。

callable 约束可在参数列表后加 `@noescape`，例如 `F: Copy + Fn(&Int32) @noescape -> Bool`。
它要求回调不保存或返回参数借用；命名函数指针须声明对应契约，闭包则按具体函数体及调用图检查，
字面量无需额外注解。普通 Fn 约束不能作为更强的 noescape 约束传递；挂起 callable 使用下述 `FnOnce(...) @suspends -> T` 约束。

输入类型确定后由闭包返回路径推导 U，F 绑定为环境类型；允许省略显式泛型列表末尾的 callable
参数，例如 `Some(1).map::<Int32>(|x| { x + 1 })`。其余显式类型参数须完整，独立泛型函数取值
仍需全部显式类型实参。不同闭包字面量不自动合流为相同类型。

不含借用的 `move` 闭包可作为普通泛型实参、泛型记录字段，并从同步函数返回；
记录整体保持移动语义，即使闭包只捕获 Copy 数据或零捕获也不能复制。透明别名保留相同资格。
泛型函数可用 `F` 或 `Callback<F>` 等类型返回接收到的闭包；匿名函数可推导新建闭包的返回类型。
具名函数仍须明确返回类型，不支持 `impl Fn` 或省略注解来返回匿名环境。
调用记录中的字段时可显式借用 `(&operation.callback)(value)` / `(&mut operation.callback)()`；
FnOnce 字段先移出到局部绑定，再消费调用。类型声明仍不接受 callable bound，调用能力写在函数或方法的泛型约束上。
示例见 [owned_closures.jk](../examples/owned_closures.jk)。

只读 Copy 借用环境可组成局部记录和元组，并通过同步 helper 传递或返回；捕获来源必须仍然存活，
返回值不能延长局部被捕获变量的生命周期。这也适用于只含共享引用或 Copy 借用环境的 move 捕获。
可变借用环境仍不获得聚合资格；带捕获、显式 move 或 FnOnce 的闭包及其包装仍不能进入枚举、容器或 arena，
也不能通过普通内存操作读写。闭包仍不能进入持久实例或 C/宿主 ABI。拥有型 move 环境仍不能进入元组。
无引用 `move` 环境、无捕获环境及其包装记录可在 `@suspends` 函数中创建、保留和调用，
也可作为普通挂起调用的参数；调用实参可以挂起，环境在所属帧中保持稳定。
同步借用闭包也可在 `@suspends` 函数的同步片段内创建、复制（满足 Copy 时）和调用，
但不能活跃到挂起调用、join/race 或子任务边界。无拥有捕获的闭包按最后使用结束借用；
需要析构的捕获必须在边界前消费或退出作用域。检查按分支和循环的控制流进行，
错误定位到实际边界；仅声明 `@suspends` 不会禁止安全的局部代码。
挂起参数、返回值、持久存储及跨任务传递仍遵循各自的类型限制。
完整行为示例见 [local_suspension_segments.jk](../tests/fixtures/local_suspension_segments.jk)。
没有 callable 上下文且未标注 `@suspends` 的闭包仍是同步 callable。`join`／`race`、`scope` 和 `isolate`
的结果仍不能包含闭包或其包装记录；同树跨 worker 输入的额外资格见[任务执行模式](#任务执行模式)。
捕获保持期间检查共享/独占冲突，普通借用捕获不能消费非 Copy 值，回调不得返回捕获来源的引用；
普通实参的引用返回仍按既有规则检查。同步 helper 的不逃逸效果自动证明，无需用户手写 `@noescape`。

闭包初始化与实参仍按源码顺序只求值一次；未调用、失败和取消均沿用拥有值的清理。
泛型实例与隐藏闭包入口合计最多 4096 个，生成依赖深度最多 32；环境类型深度沿用 256 层，
稳定局部存储沿用[每函数的编译器限额](#被借用局部存储的编译器限额)。示例见 [anonymous_functions.jk](../examples/anonymous_functions.jk)。

### 挂起闭包

`|参数| @suspends { ... }` 创建借用捕获的挂起闭包，`move |参数| @suspends { ... }`
创建拥有捕获的挂起闭包；零参数写作 `|| @suspends { ... }`，可加 `move`。
显式返回类型放在效果之后：`@suspends -> T`。
闭包字面量也从预期 callable 类型推导挂起效果：形参约束为 `FnOnce(...) @suspends`，
或预期函数指针类型含 `@suspends` 时，可省略字面量上的标注，例如 `pool.transaction(|tx| { ... })`
和 `task.timeout(1s, || { ... })`。move 与非 move 字面量都适用，捕获方式不随效果推导改变。
没有明确上下文时仍默认同步，不扫描闭包体来自动升级效果；已绑定的闭包和具名函数也不会因后续使用而改变效果。
显式 `@suspends` 与同步上下文冲突时报错；外层闭包的效果不自动传给内层字面量。
参数和返回值沿用同步闭包的上下文推导。可运行的超时组合示例见
[suspending_closures.jk](../examples/suspending_closures.jk)。

- 普通捕获借用外部绑定，只读共享访问，需要修改时独占访问；原值必须覆盖闭包和调用的生命周期。
  借用环境可作为 `FnOnce(...) @suspends` 参数传给受检 helper，也可用于 join/race 的直接调用分支，
  调用完成或子任务停止后才能再次冲突访问原值。不能消费拥有型借用捕获、返回捕获的引用，
  或把借用环境返回、存进容器／arena／持久记录。
- move 捕获仍要求无引用；引用藏在容器或嵌套闭包中也会被拒绝。
  可重复调用的挂起 Fn / FnMut 不开放。
- 保留环境的挂起闭包均为 FnOnce，即使没有移出捕获值也消费环境。创建时只捕获，不执行函数体；
  调用方必须标注 `@suspends`，调用后不能再次使用该闭包，也不能经共享或独占引用调用。
  无捕获时无需 `move` 即可存入泛型记录；保留环境时仍按 FnOnce 消费，不获得同步闭包的 Copy 能力。
- 泛型约束写作 `F: FnOnce(A) @suspends -> R`，可附加无参数 `@noescape` 契约。
  挂起语言函数指针也满足该约束；同步与挂起效果必须一致，不隐式提升或擦除。
  未实例化的模板同样检查调用效果、一次性使用和不逃逸契约。
- 捕获环境在实参求值期间由调用方保活；调用开始后转交子帧，Pending 不重建环境或重放实参。
  借用环境只转交访问能力；捕获值仍归外部绑定所有，取消先停止借用它的子调用，再清理原值。
  未调用、失败和取消均释放环境；move 环境清理剩余拥有捕获，借用环境结束借用。
  移出的返回值由接收方拥有，取消不回滚已发生的副作用。
- 无捕获的挂起闭包可以转换成签名和效果匹配的 `fn(...) @suspends -> T` 指针。
  该转换由目标类型决定，例如显式的局部类型注解或函数指针形参；外围函数是否挂起不改变表示。
  未转换的挂起闭包保持 FnOnce；指针没有环境，沿用函数指针的 Copy 和重复调用规则。
- 泛型记录存储、返回和同树 worker 输入沿用已有拥有闭包规则；枚举、容器、arena、
  宿主 ABI 及并发结构结果不因挂起能力而放宽。
- `Option` / `Result` 和迭代器的现有回调接口仍保持同步。组合超时等行为时，可用挂起
  helper 接收闭包，或直接在 `join` / `race` 的分支块中调用闭包；参见[分支块](#joinrace-的分支块)。

### 函数值的借用契约

函数类型可在参数列表后声明 `@noescape`，表示输入借用既不会被返回，也不会被保存：

```joky
fn read(value: &Int32) -> Int32 { *value }
fn example() -> Int32 {
    let f: fn(&Int32) @noescape -> Int32 = read
    let value = 42
    f(value)
}
```

编译器根据目标函数体检查契约；返回或保存输入借用的函数不能转成该类型。
声明本身带 `@noescape` 的函数在无注解取值时保留契约。没有声明契约的函数可在直接取值时
通过上述类型注解请求检查；先保存到普通函数类型会丢失该保证，之后不能给未知函数值补强契约。
零捕获闭包转换、别名、泛型替换以及函数值的存储与返回保留该效果。
具有契约的函数值可转换成同签名的普通函数值；反方向需要可检查的目标函数。
函数类型没有参数名，因此只接受无参数的 `@noescape`。函数声明的按参数契约继续用于直接调用。

### 挂起函数值

挂起函数类型写作 `fn(T) @suspends -> U`，`@suspends` 位于参数列表之后、箭头之前。
挂起效果参与类型等价、别名规范化、泛型推导和替换；不能隐式地把同步与挂起函数值互换。
同步函数可以保存或返回挂起函数值，只有标注 `@suspends` 的调用者才能实际调用它。

```joky
extern fn pause(x: Int32) @suspends -> Int32
fn increment(x: Int32) @suspends -> Int32 { pause(x) + 1 }
fn apply<T, U>(value: T, transform: fn(T) @suspends -> U) @suspends -> U {
    transform(value)
}
fn compute() @suspends -> Int32 {
    let transform: fn(Int32) @suspends -> Int32 = increment
    apply(41, transform)
}
```

- 间接挂起调用在首次进入时快照目标及实参，Pending 后只继续同一个子调用，不重新求值。
  标量、Unit、空聚合、多槽聚合和函数值返回均沿用既有 CPS 结果约定。
- `join` / `race` 分支可以调用挂起函数值，包括记录函数字段；join 返回按源码顺序组成的结果元组，
  race 要求各分支返回相同的无引用类型，结果为获胜分支的值。
  各分支的目标与实参按源码顺序求值，在开始轮询任何分支前完成快照；失败和取消沿用现有结构化规则。
- 挂起函数值默认保守地处理引用保留；可写 `fn(&String) @suspends @noescape -> R` 声明不逃逸。
  局部借用、独占借用及宿主 ABI 仍遵循原有存储和生命周期限制。
  语言包装函数可调用异步借用宿主；取消仍先终止宿主访问，再释放任务存储。
- Option / Result 的 `map`、`map_err`、`and_then` 仍接受同步回调；挂起回调需要独立的挂起包装函数。
- CLI 可直接执行挂起 main，包括挂起函数值调用；内置等待见 `joky/task`。
  自定义宿主事件通过嵌入 API 的 `call_async` 启动任务并恢复，或使用 AOT CPS 入口；
  可运行示例：[suspending_function_values.rs](../examples/suspending_function_values.rs)，
  命令为 `cargo run --example suspending_function_values`。


## 整数类型与字面量

已实现 8 / 16 / 32 / 64 位有符号补码整数 `Int8` / `Int16` / `Int32` / `Int64`，
以及 8 / 16 / 32 / 64 位无符号整数 `UInt8` / `UInt16` / `UInt32` / `UInt64`。整数字面量保持未定型，
在共享语义规划阶段从注解、函数实参、返回值、赋值目标、记录字段、枚举载荷或元组元素获得类型：

```joky
fn add(a: Int64, b: Int64) -> Int64 { a + b }
fn example() -> Int64 {
    let base: Int64 = 3000000000
    add(base, 42)
}
```

- `42` 在这里由参数定为 Int64。无约束的局部绑定如 `let n = 42` 在绑定完成时默认 Int32；
  后续使用不会反向改变它的类型，`let wide: Int64 = n` 报错。没有隐式宽化或窄化。
- 运算中的已定型操作数也能约束字面量，`wide + 1` 和 `1 + wide` 同样有效；
  算术表达式、分组、序列末项、if / match 的结果分支会传递上下文。
  被分号丢弃的项和已完成的局部绑定不从后面的返回类型获取上下文。语句、实参和元素仍按源码顺序求值。
- 这是局部上下文定型，不是跨函数或跨绑定的全局约束求解。复杂表达式不能提供足够类型信息时，
  为局部绑定或整个解构模式添加注解。范围检查在类型选定后进行，大数字不会自动升级位宽或改为无符号类型。
- Int32 范围为 `-2147483648..2147483647`；Int64 范围为
  `-9223372036854775808..9223372036854775807`。直接的一元负号允许对应最小值的数值拼写，
  负号与数字间允许空白或注释。有后缀时先解析后缀，`-5.method()` 等价于 `-(5.method())`。
  在负值上调用方法写作 `(-5).method()`。Int64 上下文中的 `-(9223372036854775808)` 仍非法：括号里的正值先越界。
  Int32 上下文中的 `-(2147483648)` 同理；在 Int64 上下文中该值则合法。
- UInt8 范围为 `0..255`，UInt32 范围为 `0..4294967295`，UInt64 范围为 `0..18446744073709551615`。
  无符号上下文拒绝负数字面量和一元负号，包括 `-0`、`-(1)`、`-value`；减法 `0 - value` 合法并按位宽环绕。
  词法幅值超过 UInt64 最大值时为解析错误，其余字面量按选定类型检查范围。
- 八种整数的加减乘按各自位宽环绕；有符号取负也环绕。除法向零截断，有符号 `MIN / -1` 为 MIN，除零失败。
  无符号比较和除法按非负数解释高位，例如 UInt64 最大值大于 1，除以 2 得 `9223372036854775807`。
  移位量必须落在 `0..位宽`，Int8 / UInt8 只接受 0–7，Int16 / UInt16 只接受 0–15，越界在执行时报错。
  运算和比较要求两侧类型完全一致，位宽或符号不同都不能混用；Bool 不作为数字使用。
  浮点类型与运算见下文专节，受检整数转换见 `to_*()` 方法。
- 八种整数都提供 `checked_add(other)`、`checked_sub(other)` 和 `checked_mul(other)`，参数与接收者同型，结果为 `Option<Self>`。
  数学结果在该类型范围内时返回 `Some(结果)`，越过上界或下界时返回 `None`。例如 `UInt8.MAX.checked_add(0)` 得 `Some(255)`，
  `UInt8.MAX.checked_add(1)` 和 `Int64.MIN.checked_mul(-1)` 都得 `None`。默认 prelude 提供这些方法，关闭时显式 `import joky/integer`。
- 八种整数均可用于别名、记录、枚举、元组和 Array / Map 元素，以及同步 / CPS 参数与结果。
  窄整数对象按真实字节布局：Int8 / UInt8 为 1 字节、Int16 / UInt16 为 2 字节，Array / Slice
  元素步长与之一致；`#repr(C)` 记录字段与 C 引用参数接受全部整数（含 UInt8），布局与 C
  编译器逐项核对。64 位值在挂起时保留所有位。Rust 提供 `call_<t>_0/1/2` 全套（t 为
  int8 / int16 / int32 / int64 / uint8 / uint16 / uint32 / uint64）与对应 `call_async_<t>`，
  这些入口均检查精确签名。跨语言边界的窄整型参数与返回以 I32 符号值传递，C 侧的窄参数与
  窄返回函数与此完全兼容；异步结果槽仍为零扩展位模式，Int64 调用者用 `as i64` 解读。
- `joky/io.println` 通过 Show 支持全部整数类型；
  main 仍限 Unit / Int32，`joky/vm` 的 `call_int32_0/1/2` / `register_int32_0/1/2` 保持 Int32 契约。
  示例见 [int64.jk](../examples/int64.jk)、[unsigned.jk](../examples/unsigned.jk)。

### 进制与分隔符

整数支持十进制 `1_000`、十六进制 `0xff` / `0xAB_CD` 和二进制 `0b1010_0011`。
前缀只能写小写 `0x` / `0b`，十六进制数字可大小写混用；没有八进制或类型后缀。
整数 token 不含小数点，浮点语法见[浮点类型与运算](#浮点类型与运算)。
单个 `_` 只能出现在两个数字之间，不能紧接前缀、连续出现或位于末尾。
`0x`、`0b102`、`0x_ff`、`1__0`、`1_`、`123abc` 都是完整数值 token 的解析错误；
`_123` 仍是标识符。以数字开头的相邻字母不能再被拆成下一个表达式，应显式用空白或 `;` 分隔。

不同进制均表示非负幅值，使用相同的上下文定型与范围检查，不将最高位自动解释为负数。
例如 `let n: Int32 = 0xffff_ffff` 越界，`let n: UInt32 = 0xffff_ffff` 合法；
`-0x8000_0000` 可表示 Int32 最小值，`-(0x8000_0000)` 在 Int32 上下文仍越界。

### 位运算与移位

八种整数支持 `&`、`|`、`^`、`~`、`<<`、`>>`。二元运算两侧必须是完全相同的整数类型，
移位量也遵守此规则；未定型字面量可由另一侧或结果上下文定型，例如 `let high: UInt64 = 1 << 63`。
`~` 按当前位宽反转所有位。左移丢弃超出位宽的高位、低位补零；有符号右移补符号位，无符号右移补零。

移位量必须满足 `0 <= count < 位宽`：8 位类型只接受 0–7，16 位类型只接受 0–15，32 位类型只接受 0–31，64 位类型只接受 0–63。
负数、等于位宽或更大的值都在执行时产生带源码范围的 `RuntimeError`，包含常量移位量；
不会对移位量取模或截断。失败停止后续操作数、实参和序列表达式，短路跳过的移位不执行。
`&` / `|` 不接受 Bool，也不短路；Bool 逻辑继续使用 `&&` / `||` / `!`。

`match` 分支之间用逗号或真实换行分隔，分支结果可直接写按位或，如 `Empty => a | b`。
`join` / `race` 分支用逗号或真实换行分隔，按位或沿用普通表达式规则。
调用参数、元组元素、记录字段及块内部可直接使用 `|`，如 `join { worker(a | b), worker(c) }`。
示例见 [bitwise.jk](../examples/bitwise.jk)。

### 显式整数转换

`int8(value)`、`int16(value)`、`int32(value)`、`int64(value)`、`uint8(value)`、`uint16(value)`、`uint32(value)`、`uint64(value)` 是全局内建函数，无需导入或 `extern` 声明。
均要求恰好一个整数实参，支持八种整数之间全部 64 种组合，返回类型由函数名固定。
透明整数别名同样接受；Bool、Unit、String、记录、枚举、元组和宿主 opaque 值不接受。
另允许 `uint32(rune_value)` 读取合法 Rune 的标量数值，`Rune.to_u32()` 复用此操作；
其他整数转换不接受 Rune，整数到 Rune 必须使用返回 Option 的 `Rune.from_u32()`。

转换采用 wrapping 规则，不检查数值是否落在目标范围，也不会因为丢位产生运行时失败：

- 窄化保留目标位宽的低位；宽化时，有符号源进行符号扩展，无符号源进行零扩展。
- 同位宽保留位模式，再按目标类型解释；同类型转换保持原值。
- 实参只求值一次，保留原有副作用、失败、提前跳转和挂起语义；转换自身不会挂起。

```joky
let bits: UInt32 = 0xffff_ffff
let signed = int32(bits)          // -1
let wide = int64(bits)            // 4294967295
let unsigned = uint64(-1)         // 18446744073709551615
let large: UInt64 = 0x1_0000_002a
let low = int32(large)            // 42
```

直接传入整数字面量时，优先按转换目标定型。比如 `int64(2147483648)` 得到 Int64 的
2147483648，`uint32(0xffff_ffff)` 得到 UInt32 的最大值。
若目标类型容不下该字面量，但 Int32 可以表示，就从 Int32 做 wrapping 转换，
例如 `int8(255)` 得到 -1，`uint64(-1)` 得到 UInt64 的最大值。
两种类型均无法表示时在字面量处报错，例如 `uint32(0x1_0000_0000)`。

变量和复合表达式沿用实参自己的类型。`int64(0x7fff_ffff + 1)` 先按 Int32 相加，
再将环绕后的结果扩展为 Int64 的 -2147483648。
外层返回值、赋值或运算上下文不改变转换的返回类型；`let n: Int64 = int32(1)` 仍报类型不匹配。

这些小写名称不是词法关键字，但保留在全局函数命名空间：用户函数、extern 和宿主绑定不能重定义。
局部变量及类型名称仍使用各自命名空间，例如 `let int32 = 7 int32(int32)` 返回 7。
转换函数没有可取用的原生函数地址，不作为模块导出；需要传给宿主时可定义签名明确的普通包装函数。
当前由共享 IR 的内建转换实现；Integer trait 和用户函数重载尚未实现，
这些内建转换不使用用户泛型函数的 `::<...>` 调用形式。
八个整数转换函数不接受浮点实参；整数转浮点见下文 `float32` / `float64`，浮点转整数使用受检 `trunc_to_*` / `round_to_*` 方法。
目标泛型签名和受检转换设计见 [类型设计](syntax.md#101-基础类型与字面量推导)。
完整可运行示例见 [conversions.jk](../examples/conversions.jk)。

## 浮点类型与运算

`Float32.parse(text)` 和 `Float64.parse(text)` 直接按目标精度解析十进制文本，返回 `Result<Self, float.ParseFloatError>`。
支持可选正负号、小数点和 e/E 指数（可带符号），小数点两侧至少一侧有数字。拒绝空白、下划线、NaN 和 inf。
语法错误返回 InvalidSyntax（首个错误的字节偏移，缺少字符时为文本长度）；舍入到无穷返回 OutOfRange。
下溢可得到次正规数或带符号的零。此接口没有 JSON 数字的 1024 字节限制。

已实现 IEEE 754 binary32 / binary64 浮点 `Float32` / `Float64`。浮点字面量必须
有小数点且两侧都有十进制数字，如 `1.0`、`-2.5`、`1.5e-3` 或 `2.5E+3`；
不支持 `.5`、`1.`，也没有 `1e3` 或类型后缀。尾数与指数内可用与整数相同的
`_` 分隔符；`0x` / `0b` 前缀后不出现小数点。

```joky
fn scale(v: Float64) -> Float64 { v * 1.5 }
fn tiny() -> Float32 { 1.5e-3 }
```

- 浮点字面量保持未定型，由注解、实参、返回值等上下文选择 Float32 或 Float64，
  无约束时默认 Float64。明确的浮点上下文也接受未定型整数 token，如 `let x: Float64 = 1`；
  缺少具体类型上下文时，混用整数字面量和浮点字面量的算术、数组、同型泛型实参及条件分支均报错，书写顺序不影响结果。
  已经定型为整数的值不会隐式转为浮点，`Float64` 与 `Int32` 相加仍报类型不匹配。
- 字面量数值超出目标类型的有限范围是编译错误，不会静默变成无穷；极小幅值按
  舍入规则成为次正规数或零。NaN 和无穷没有字面量拼写，由运算产生，
  例如 `0.0 / 0.0` 与 `1.0 / 0.0`。
- 同型的加、减、乘、除、一元负号和全部比较运算已实现，要求两侧同为 Float32
  或 Float64。`&`、`|`、`^`、`~`、移位和 `%` 不接受浮点；浮点余数留待库函数。
- IEEE 语义按位保留：NaN 不等于自身，`!=` 恒为 true，有序比较遇 NaN 为 false；
  有符号零参与除法；次正规数、舍入到最近偶数、溢出为无穷的行为与 Rust 的
  f32 / f64 一致。整数除零失败的规则不适用于浮点除零。
- ARM64 与 x86_64 的编译/执行边界自动设置上述浮点环境，返回宿主时恢复原控制位和状态标志，
  包括失败、挂起与取消清理；宿主回调改变舍入或次正规数配置不会影响后续 Joky 运算。
  x86_64 保护的是标量 SSE 的 MXCSR，不修改宿主的 x87 环境；其他架构目前不支持构建。
- 常量折叠按目标精度执行：`Float32` 表达式不先经 Float64 舍入再窄化，
  `0.1 + 0.2` 在两种宽度下产生各自的标准位模式。
- 原始浮点提供 IEEE 相等比较的 Eq，但不提供 Hash，不能直接作为 Map 键；可作为 Map 值与 Array 元素。
  Float32 / Float64 也可作记录字段、元组元素与枚举载荷，参与同步 / CPS 参数、
  返回值和函数值调用；挂起与恢复保留全部位模式，含 NaN 与有符号零。

`float32(value)` / `float64(value)` 是与整数转换同族的全局内建函数，无需导入。
它们接受十种数值实参（Float32 / Float64 与八种整数），整数按目标精度舍入，
Float64 到 Float32 的有限溢出饱和为同号无穷；实参只求值一次，保留失败与挂起语义。
两个小写名称同样保留在全局函数命名空间，不能被用户函数、extern 或宿主绑定重定义。

### 浮点固有方法与常量

`joky/float` 进入默认 prelude，`Float32` / `Float64` 固有方法开箱可用：

- 分类与绝对值：`is_nan()`（`self != self`）、`is_finite()`、`abs()`。
  `abs` 把 `-0.0` 规范化为 `+0.0`，NaN 保持 NaN。
- 数学原语：`sqrt()`、`floor()`、`ceil()`、`trunc()` 与 ties-to-even 的 `round()`。
  三后端共享同一 IEEE 内核，位结果与 Rust 的 f32 / f64 一致：`sqrt(-1.0)` 为 NaN、
  `sqrt(-0.0)` 保持负零、`(-2.5).round()` 为 `-2.0`、次正规数全程保精度。
- `angle.sin()` 和 `angle.cos()` 按弧度求正弦和余弦，结果与 `angle` 同精度。
  `Float32.PI`、`Float32.TAU` 以及 `Float64` 的同名常量分别是 π 与 2π 按该类型精度舍入的值。
- `y.atan2(x)` 返回向量 `(x, y)` 相对正 x 轴的有向角，范围为 `[-PI, PI]`。
  两个参数和返回值使用同一浮点类型。在负 x 轴上，`y` 为 `+0.0` 时返回 `PI`，为 `-0.0` 时返回 `-PI`。
  三个后端共用 `libm` 实现。三角函数遇到 NaN 参数时返回 NaN，`sin` 和 `cos` 对无穷也返回 NaN。
- 位重解释：`to_bits()`（Float64 → UInt64、Float32 → UInt32）与关联函数
  `Float64.from_bits(bits)` / `Float32.from_bits(bits)`。这是受检的宽度匹配接口，
  不与数值转换混用；往返保留每个位，包括 NaN payload 与负零。
- 关联常量 `Float64.INFINITY`、`Float64.NAN`（Float32 同名），由常量折叠产生。
- 格式化：`to_text() -> String`，区域设置无关的最短往返拼写；NaN、无穷与负零
  固定拼写为 `"NaN"`、`"inf"`、`"-inf"`、`"-0"`。文本解析不在本阶段。

受检浮点转整数先显式选择截断或舍入，再检查范围并返回 Option；
不混入 `int32(...)` 等 wrapping 接口：

```joky
7.9.trunc_to_i32()    // Some(7)：向零截断
7.5.round_to_i32()    // Some(8)：ties-to-even 后检查
(-0.9).trunc_to_i64() // Some(0)：负小数截断为零
```

`trunc_to_*` / `round_to_*` 覆盖全部八种整数目标。
范围判断针对截断或舍入后的数学整数，边界都是可精确表示的 2 的幂，
因此 `9223372036854775808.0.trunc_to_i64()`（2^63 本身）为 None，
而略小的最大浮点整数值成功；NaN、±无穷与越界值一律 None。
落在 `[-1, 0)` 的负小数截断或舍入为负零，按 0 接受进无符号目标，
更小的负数拒绝。挂起函数中的浮点原语跨恢复保留位模式。

### 浮点宿主接口

extern 值传递接受浮点标量：`extern fn scale(x: Float64) -> Float64`
使用目标平台的浮点寄存器调用约定，三后端一致；混合标量签名如
`(Int32, Float64) -> Float64` 同样开放。`#repr(C)` 记录字段与 C 引用参数
接受 Float32 / Float64 与含浮点的记录（布局与 C 编译器的 size、alignment、
offset 逐项核对过）。C 声明接受浮点结果，但 `register_c_fn` 的注册结果矩阵仍限整数、Ptr 或 Unit；
固定数组 F4 不扩展这一既有差异。浮点输出使用
`joky/io.println` 与 Show。

Rust 侧提供 `call_float32_0/1/2`、`call_float64_0/1/2`、`call_float64_3`、
混合签名的 `call_float64_f64_i32` / `call_float64_i32_f64`，以及
`call_async_float32` / `call_async_float64`，均检查精确签名，不会把位模式
重解释成整数。同步入口直接返回 f32 / f64；`cps_result()` 返回原始位模式，
Float32 零扩展到 64 位。C API `joky_vm.h` 提供
`joky_vm_call_float64_0/1/2_v2`，失败时返回 0.0 并置错误码；
`joky/vm` 内的 `vm.call_float64_0/1/2` 绑定同名符号。

## 固有方法与关联常量

具体类型可用 `impl Type { ... }` 声明方法、关联函数和常量。记录和枚举的固有 impl 必须写在定义该类型的模块内。
内置标准库可跨内置模块提供方法以避免循环依赖，例如 String 模块为 `Array<String>` 提供 join；用户模块仍遵守上述归属限制。
同一模块可以拆成多个 impl，成员名不得重复。
整数、浮点、Rune、Bool、Unit 和 String 的固有成员由标准库提供。用户可在自己的模块定义 trait 并为这些类型实现扩展方法，自定义常量可声明为模块常量。
例如标准库已提供 `n.to_u64()` 时，可用 `Convert.to_u64(n)` 选择自己定义的同名 trait 方法。参数化记录 / 枚举使用下文的泛型 impl。
不支持 opaque 或元组目标。方法可声明自己的类型参数。透明别名的值仍能调用目标类型的方法，但不能用别名声明 impl，
也暂不提供 `Alias.member` 的类型级访问。

```joky
struct Pair { left: Int32, right: Int32 }
impl Pair {
    const ANSWER: Int32 = 40 + 2
    fn sum(self) -> Int32 { self.left + self.right }
    fn make(left: Int32, right: Int32) -> Self {
        Self { left: left, right: right }
    }
}
fn example() -> Int32 {
    let pair = Pair.make(20, 22)
    pair.sum() + Pair.ANSWER
}
```

- 首个不写类型注解的接收者可为 `self`、`&self` 或 `&mut self`，分别对应目标值、共享引用和独占引用。
  self 绑定默认不可重新赋值，`var self` 允许修改函数内部的按值接收者；&mut self 可通过引用修改调用方对象。`Self` 在 impl 内保留，在类型、构造和关联成员位置表示目标类型。
- 有 self 的函数支持 `value.method(args)` 和显式 `Type.method(receiver, args)`；显式调用必须按签名传值或引用，无 self 的关联函数只能用类型调用。
  普通成员查找不按实参数量或类型重载；枚举变体与关联成员也不能同名。
- 按值接收者可以是局部变量、字段、调用、分组、块或构造结果，支持链式调用；负数字面量作接收者写 `(-1).method()`。
  接收者先求值一次，再从左到右求值其他实参；可变值按值快照，后续实参中的修改不会改变已传入的接收者。
  接收者的类型独立确定，无约束整数仍默认 Int32，不从方法返回注解反推类型。
- 全部方法体在定义时检查，包括未调用者；递归和互递归静态解析为普通内部调用。
  `@suspends`、失败、提前返回与 Pending 遵循普通函数规则，`join` 也支持挂起方法调用，结果规则与普通分支相同。
  泛型函数可以对已知具体类型调用方法，不能对无约束 T 猜测方法能力。
- `const NAME: Type = expression` 必须有注解，支持八种整数、`Float32` / `Float64`、`Rune`、Bool、Unit、String，
  以及由这些类型递归组成的元组、结构体、枚举、FixedArray 和 Array，允许嵌套 String 与 Array 字段、载荷与元素。
  支持标量与字符串字面量、Unit 值 `()`、数组字面量、Copy 元素下标与数组展开、元组 / 结构体 / 枚举构造、结构体更新、字段读取、模块常量与关联常量引用，
  以及整数和浮点内建转换、标量的一元操作和二元算术/位运算/比较；
  不支持普通函数调用、控制流、非空块、局部绑定或运行时状态。前向引用可用，依赖环报错，
  每个表达式最多 256 个语法节点，依赖链最多 32 层。
  常量在编译期按对应类型的普通规则检查并计算；整数环绕保持一致，除零和非法移位为编译错误，
  浮点按目标精度与 IEEE 规则折叠。String 的初始化式支持字符串字面量、字符串常量引用和聚合字段投影，
  不支持插值、拼接或函数调用；每次读取为实际 String / Array 字段与激活载荷生成独立拥有值，分配计入当前任务预算。
  聚合大小限制、字符串大小限制与拥有语义见[模块常量](#模块常量)，关联常量遵循相同规则。
- 成员不作为 VM / AOT 公开入口，也不能取作宿主函数地址；宿主仍使用普通函数包装。
  `impl` / `const` 为新增保留字；分号依旧可省略。挂起 main 可调用挂起方法。

### 借用接收者

`&self` / `&mut self` 方法复用普通引用参数及来源检查，适用于具体类型、完整泛型 impl 和带独立类型参数的方法。

```joky
struct Counter { value: Int32 }
impl Counter {
    fn get(&self) -> Int32 { self.value }
    fn add(&mut self, amount: Int32) { self.value = self.value + amount }
    fn view(&self) -> &Self { self }
}
fn borrowed_example() -> Int32 {
    var counter = Counter { value: 20 }
    let view = counter.view()
    let previous = view.get()
    counter.add(22) // view 最后使用后，允许修改。
    if previous == 20 { Counter.get(&counter) } else { 0 }
}
```

- 点调用在需要时自动借用局部接收者或其内联字段；&mut self 要求根绑定为 var。
  已是引用的接收者直接按普通实参规则重借用，&mut T 可收窄为 &T；self 返回的引用继续约束原对象。
- 对拥有局部变量及其内联字段的自动 `&mut self` 借用，先求值并保留接收者位置，
  再从左到右求值同步实参，最后激活独占权限。因此 `values.push(values[0])` 和
  `counter.add(counter.get())` 可用；参数期间不能修改、移动、释放或替换同一位置，
  参数保留的共享引用也不能与最终独占借用重叠。不重排或重复求值任何表达式。
- 引用接收者、下标接收者、显式函数调用，以及包含挂起或并发操作的实参仍使用原有的
  立即借用规则。独立的挂起实参仍可调用，但不能利用保留阶段读取同一接收者；
  方法本身可以在独占权限激活后挂起，并沿用现有恢复与取消清理。
  局部独立字段可分别调用借用方法；重叠字段、整体覆盖、移动及返回引用逃逸遵循既有检查。
- 值接收者支持自动借用局部值、参数或内联字段；经引用解引用的内联字段暂不能直接取借用。
  不逃逸的 `&self` 方法也可用于临时值（含挂起方法）：接收者只求值一次，保存到调用期临时存储，调用结束后清理。
  含共享引用的 Copy 值，以及无法直接借用的 Copy 字段，沿用这一路径对求值时的快照进行查询。
  临时值不支持 `&mut self`，也不能通过借用方法返回或保存其引用；显式 `&临时表达式` 仍被拒绝。
  `alloc(...).method()` 的接收者本身是引用，可以调用对应借用方法。按值方法不隐式读取引用，需要显式 *p。
- 含共享引用对象先按原规则封存，再通过共享引用调用 &self 方法；自动借用不放宽构造期独占引用或任务期存储契约。
  局部引用可传入已证明对应参数不保留借用的方法，也可跨语言挂起；局部与 arena 引用的方法调用均遵守 @suspends / join 保活和取消规则。
- 不支持自定义解引用和接收者重载；trait 支持静态派发，见后文；数组拥有者的公开别名仍使用 array 模块函数。

完整示例见 [borrowed_methods.jk](../examples/borrowed_methods.jk)，三后端均输出 42。

### 泛型固有 impl

参数化记录和枚举可声明 `impl<T, U> Type<T, U> { ... }`。
类型实参必须按 impl 形参的声明顺序各出现一次，覆盖目标的全部类型参数；
形参名可以不同于记录 / 枚举定义，例如 `impl<V> Pair<V>`。

```joky
struct Pair<T> { left: T, right: T }
impl<T> Pair<T> {
    const SIZE: Int32 = 2
    fn make(left: T, right: T) -> Self { Self { left: left, right: right } }
    fn first(self) -> T { self.left }
    fn swap(self) -> Self {
        let Pair { left, right } = self
        Self.make(right, left)
    }
}
fn example() -> Int64 {
    let p = Pair.make(0, int64(42))
    p.swap().first()
}
```

- impl 类型参数覆盖目标、成员签名和方法体，离开 impl 后不可用；每个成员体均按声明的 Copy / 移动能力检查，
  包括未调用的方法。可操作 `Pair<T>` 的已声明字段和方法，不能假定无约束 T 具有算术或成员能力。
- `Self` 携带当前 impl 的全部参数，支持类型注解、`Self { ... }`、`Self.make(...)`、
  `Self.SIZE` 和枚举的 `Self.Some(value)` / `Self.None`；不再为 Self 单独提供类型实参。
- 实例调用 `p.first()` 的 impl 实参由接收者独立决定；first 没有方法类型参数，不能再写 `p.first::<...>()`。
  关联调用 `Pair.make(1, 2)` 从普通实参推导，也可写 `Pair.make::<Int64>(1, 2)`
  或 `Pair::<Int64>.make(1, 2)`。显式接收者形式 `Pair.first(p)` 同样可用。
  类型命名空间已绑定 impl 实参时不能在成员名后重复提供；成员自己的额外类型参数见下节。模块限定名称遵循相同规则。
- 关联调用可从明确的期望结果类型补全尚未确定的 impl 实参；没有实参或结果上下文约束的幻影参数
  仍需显式指定，如 `Marker::<Bool>.make()`。
  泛型自由函数可调用已知 `Pair<T>` / 枚举实例的方法；递归、同步和 `@suspends` 调用复用有界函数实例化。
- 泛型 impl 的关联常量只允许上述固定类型，不能声明 `const VALUE: T`，
  也不能让元组元素、结构体字段、枚举载荷或类型实参依赖 impl 的类型 / const 参数；具体的 `Pair<Int32>`、`Pair<String>` 或 `Option<String>` 可以使用。
  Array 的元素类型、FixedArray 的元素类型和长度也必须具体，例如 `Array<String>` 或 `FixedArray<String, 2>`；不能用 impl 的 T 或 N 定义其常量类型。
  常量表达式不依赖具体类型实参，按成员计算一次；`Pair.SIZE` 与 `Pair::<Bool>.SIZE` 读取同一值，
  后一种写法仍检查类型实参数量和 Copy 限制。
- 同一名义类型可拆分为多个泛型 impl，但成员名不能重复；模块导入保持原声明身份、定义作用域和 `pub` 可见性。
  泛型方法模板与实例均不成为 VM / AOT 公开入口，宿主使用具体包装函数。
- 支持 `impl Pair<Int32>` 这种全具体参数的固有 impl，成员仅适用于完全匹配的实例；
  可定义方法、关联函数和常量，与完整泛型 impl 并存，但同一类型的成员名仍须唯一，不能重载或覆盖。
  暂不支持部分具体参数、重排 / 重复参数、`impl<T> T`；函数、方法和 impl 参数支持 trait 约束。
  别名不能作 impl 目标或成员命名空间。

完整可运行示例见 [generic_impls.jk](../examples/generic_impls.jk)。

### 方法类型参数

方法和关联函数可声明额外的类型参数；具体类型的 impl 也可使用，例如为本模块声明的 `Switch` 编写 `impl Switch { fn choose<T>(...) ... }`。
impl 参数作用于所有成员，方法参数只作用于本方法的签名和函数体，不能泄漏到其他方法、常量或 impl 外部。

```joky
struct Pair<T> { left: T, right: T }
impl<T> Pair<T> {
    fn zip<U>(self, other: Pair<U>) -> Pair<(T, U)> {
        let Pair { left, right } = self
        let Pair { left: other_left, right: other_right } = other
        Pair { left: (left, other_left), right: (right, other_right) }
    }
    fn combine<U>(value: T, other: U) -> (T, U) { (value, other) }
}
fn example() {
    let p = Pair { left: 42, right: 7 }
    let q = Pair { left: true, right: false }
    let zipped = p.zip(q)
    let explicit = p.zip::<Bool>(q)
    let bound = Pair::<Int64>.combine::<Bool>(4294967295, true)
    let unbound = Pair.combine::<Int64, Bool>(4294967295, true)
}
```

- `value.method::<U>(...)`：impl 实参来自接收者，显式列表只对应方法参数。
- `Pair::<T>.method::<U>(...)`：两层参数各自绑定；有 self 的方法仍需传入显式接收者。
- `Pair.method::<T, U>(...)`：未绑定命名空间的显式列表依次包含全部 impl 参数，再包含全部方法参数。
  `Self.method::<U>(...)` 中的 impl 参数已经绑定，规则与第二种相同。
- 省略方法的显式列表时，从普通实参推导剩余参数；已有的 `Pair.make::<T>(...)` 保持兼容。
  显式列表可省略末尾 callable 参数，其余部分必须完整，不支持 `_` 占位；明确的期望返回类型可参与方法参数推导。
  例如 `Some(1).map::<Int32>(|x| { x + 1 })` 的 F 仍从回调推导。
- 两层类型参数合计最多 64 个，不得重名，也不能把方法参数命名为 `Self` 或 impl 目标的名称。
  不同方法可以各自声明同名 U，身份互不混淆。即使未使用的参数也必须满足 Copy 限制。
- 所有模板体都先按刚性参数检查，再按完整的两层实参缓存实例；继续遵守每次模块编译 4096 个实例与
  隐藏闭包入口的合计限额，以及 32 层依赖限额。
  定义作用域、成员可见性、同步 / CPS、失败、取消和重载后的旧任务保活规则不变。
  固有方法可声明带约束的参数；trait 要求的方法本身不接受独立类型参数。拥有型记录实参可用；闭包实参须具有 callable bound。

### Option、Result 与 Outcome 后缀解包

标准库 `Option<T>`、`Result<T, E>` 和 `domain.Outcome<T, E>` 支持后缀 `!` 与 `?`，同步与 `@suspends` 函数均可使用：

| 表达式 | 成功分支 | 失败分支 |
| --- | --- | --- |
| `option!` | Some 取出 T | None 触发当前任务失败 |
| `result!` | Ok 取出 T | Err 触发当前任务失败并清理错误载荷 |
| `option?` | Some 取出 T | 从当前函数返回 None |
| `result?` | Ok 取出 T | 从当前函数返回 Err，转移原错误载荷 |
| `outcome!` | Committed 取出 T | Rejected／Failed 触发任务失败，消息区分两种变体 |
| `outcome?` | Committed 取出 T | 从当前函数原样返回 Rejected／Failed，转移载荷 |

`?` 要求当前函数返回同类标准枚举；成功载荷类型可以不同，Result 和 Outcome 的业务错误类型必须一致，
不做隐式转换，也不在 Option、Result 和 Outcome 之间转换。闭包内的 `?` 返回该闭包；跨 `scope`
的提前返回与显式 return 一样，先汇合子任务再退出。Err／None／Rejected／Failed 是普通返回值，不触发任务失败。

```joky
fn increment(value: Option<Int32>) -> Option<Int64> {
    Some(int64(value?) + 1)
}
fn main() {
    println(increment(Some(41))!)
}
```

操作数只求值一次。拥有型实例按值消费，成功时转移载荷，失败或提前返回时沿普通清理路径释放局部资源；
Copy 实例仍可再次使用。运算符只识别标准库类型的声明身份，支持导入别名和关闭 prelude 后的显式导入，
不适用于同名自定义枚举或 `&Option`／`&Result`／`&Outcome`；需要借用时用 match。

后缀与成员、下标访问可连续使用，例如 `nested!!`、`read()?.field`；优先级高于前缀一元运算和二元运算。
`!flag` 仍是 Bool 逻辑取反，`!=` 仍是不等比较。在换行会结束表达式的位置，后缀不能跨行：
下一行的 `!flag` 开始新表达式，下一行的 `?` 则报错。括号内仍遵循允许跨行表达式的规则，
以点开头的跨行方法链也仍可使用。

### Option 与 Result 基础方法

默认 prelude 提供下列普通源码方法，载荷和默认值支持 Copy 类型及拥有型数组、记录、枚举和元组。
四个状态查询方法通过 `&self` 共享借用，查询后仍可使用原值；`take(&mut self)` 修改原值。
其余方法按值接收，消费拥有型实例；未选中的拥有型默认值、备选值和载荷在退出时清理。
`Option.zip` 的载荷元组支持 Copy 和拥有型元素；任一侧为 None 时清理另一侧的拥有型值。

`Option<T>`：

| 方法 | 语义 |
| --- | --- |
| `take(&mut self) -> Option<T>` | 用 None 替换原值并返回旧 Option，支持 Copy 与拥有型载荷 |
| `unwrap(self) -> T` | 消费 Option 并取出 Some 载荷；None 触发任务失败，报告 `Called Option.unwrap on None` |
| `expect(self, message: &String) -> T` | Some 返回载荷；None 触发任务失败并使用调用者提供的消息 |
| `is_some(&self) -> Bool` / `is_none(&self) -> Bool` | 共享借用，判断当前变体，不读取或比较载荷 |
| `unwrap_or(fallback: T) -> T` | Some 返回原载荷，None 返回 fallback |
| `unwrap_or_else<F: FnOnce() -> T>(fallback: F) -> T` | Some 返回原载荷；仅 None 调用一次 fallback |
| `and<U>(next: Option<U>) -> Option<U>` | Some 返回 next，None 返回 None，可改变载荷类型 |
| `or(fallback: Option<T>) -> Option<T>` | 保留原 Some；原值为 None 时返回 fallback，载荷类型保持 T |
| `zip<U>(other: Option<U>) -> Option<(T, U)>` | 两边均为 Some 时返回载荷元组，否则返回 None |
| `map<U, F: FnOnce(T) -> U>(transform: F) -> Option<U>` | Some 调用一次 transform，None 不调用 |
| `and_then<U, F: FnOnce(T) -> Option<U>>(transform: F) -> Option<U>` | Some 返回回调结果，None 不调用 |
| `map_or<U, F: FnOnce(T) -> U>(fallback, transform) -> U` | Some 调用 transform；None 返回 fallback；fallback 先求值 |
| `flatten(self) -> Option<T>` | 将 `Option<Option<T>>` 展平一层；外层或内层为 None 时返回 None |
| `filter<F: FnOnce(&T) -> Bool>(predicate) -> Option<T>` | Some 仅在谓词为 true 时保留；None 不调用谓词 |
| `is_some_and<F: FnOnce(&T) -> Bool>(predicate) -> Bool` | Some 调用谓词，None 返回 false |
| `ok_or<E>(error: E) -> Result<T, E>` | Some 转为 Ok，None 转为 Err(error) |
| `ok_or_else<E, F: FnOnce() -> E>(make_error: F) -> Result<T, E>` | Some 不调用回调；None 调用一次并转为 Err |

Option 的 unwrap 不复制拥有型载荷；取值后原绑定已被消费，Copy 载荷仍遵循普通值复制规则。
需要处理预期缺失时使用 match、`unwrap_or`、`unwrap_or_else` 或 `ok_or`；None 的 unwrap / expect 不返回默认值。

`Result<T, E>`：

`unwrap() -> T` 消费 Result 并取出 Ok 载荷；Err 分支触发任务失败并清理错误载荷。
需要处理预期错误时使用 match 或 `unwrap_or_else`，不要用 unwrap 代替错误分支。

| 方法 | 语义 |
| --- | --- |
| `is_ok(&self) -> Bool` / `is_err(&self) -> Bool` | 共享借用，判断当前变体 |
| `unwrap_or(fallback: T) -> T` | Ok 返回原成功载荷，Err 返回 fallback |
| `unwrap_or_else<F: FnOnce(E) -> T>(fallback: F) -> T` | Ok 返回原载荷；仅 Err 将错误载荷交给 fallback，调用一次 |
| `ok() -> Option<T>` | Ok 转为 Some，Err 转为 None，舍弃错误载荷 |
| `err() -> Option<E>` | Err 转为 Some，Ok 转为 None，舍弃成功载荷 |
| `and<U>(next: Result<U, E>) -> Result<U, E>` | Ok 返回 next，Err 保留原错误；成功类型可变，错误类型 E 必须相同 |
| `or<F>(fallback: Result<T, F>) -> Result<T, F>` | 保留原 Ok；原值为 Err 时返回 fallback，舍弃原错误；成功类型 T 必须相同，错误类型可变 |
| `expect(self, message: &String) -> T` | Ok 返回载荷；Err 触发任务失败并使用调用者提供的消息 |
| `inspect_err<F: FnOnce(&E) -> Unit>(inspect: F) -> Result<T, E>` | Err 借用错误调用一次 inspect，再保留原 Err；Ok 不调用 |
| `flatten(self) -> Result<T, E>` | 将 `Result<Result<T, E>, E>` 展平一层；内层或外层 Err 原样返回 |

回调方法另提供 `Result.map<U, F: FnOnce(T) -> U>(F) -> Result<U, E>`、
`Result.map_or<U, F: FnOnce(T) -> U>(fallback, transform) -> U`、
`Result.map_err<U, F: FnOnce(E) -> U>(F) -> Result<T, U>` 和
`Result.and_then<U, F: FnOnce(T) -> Result<U, E>>(F) -> Result<U, E>`。
map / and_then 仅在 Ok 时执行回调，map_err 仅在 Err 时执行；其余分支保持原载荷。
`inspect_err` 仅在 Err 时执行，回调结束后仍返回原错误；回调不能保存错误借用。
这些方法的回调环境仍先求值，但回调函数体仅在选中分支执行一次，失败正常传播。

带实参的方法均按普通按值调用规则，先计算接收者，再从左到右计算实参。**普通默认值和备选值总会求值**，
即使它们不会被选中；实参的副作用、失败或挂起仍会发生。例如 `Some(42).unwrap_or(expensive())`
仍执行 expensive，`Ok(42).or(other())` 仍执行 other。这些接收普通默认值或备选值的方法没有惰性回调语义。
按值调用中的 Copy 实例遵循快照规则；拥有型实例的取值会消费原绑定，四个借用式状态查询则不会。

`unwrap_or_else` 延迟的是回调函数体；创建闭包、计算捕获值仍在调用前完成。Some / Ok 分支不会执行回调，
但仍清理其拥有型捕获；None / Err 分支执行一次，Result 的错误载荷按值传入回调。
该方法仍消费拥有型接收者，回调失败正常传播。例如：

```joky
fn fallback() -> String { "default" }
fn example() -> String {
    let value = Some("saved")
    if value.is_some() {
        value.unwrap_or_else(fallback) // Keep saved without calling fallback.
    } else {
        value.unwrap_or_else(|| { "missing" })
    }
}
```

关闭 prelude 后可显式导入 `joky/option`、`joky/result`；选择性类型导入、重命名及模块限定调用保持相同的名义身份。
`joky/result` 单向依赖 `joky/option`，但不重导出 Option / Some / None；单独导入 Result 后可以链式调用
`result.ok().unwrap_or(default)`，需要直接书写 Option 类型名或构造器时再显式导入它们。
不含回调的方法不依赖闭包或 trait；map / map_err / and_then / unwrap_or_else / map_or / filter /
is_some_and / ok_or_else / inspect_err / Result.map_or 接收满足 FnOnce 的同步闭包或语言函数指针，
未选中回调的分支也会清理其拥有捕获。这些方法仍由普通 Joky 源码实现。
完整示例见 [option_result.jk](../examples/option_result.jk)；显式方法类型实参见 [generic_methods.jk](../examples/generic_methods.jk)。

### 受检整数方法

默认 prelude 提供标准 `Option<T>`、八种整数的 `MIN` / `MAX`，
以及对应的八个受检转换方法（如 `to_i32()`、`to_u16()`）：

```joky
import joky/integer

fn example() -> Option<UInt64> {
    let n = -1
    n.to_u64()                   // None
}
fn forced() -> UInt64 { uint64(-1) } // 18446744073709551615
fn maximum() -> Int32 { Int32.MAX }  // 2147483647
```

64 种源/目标组合一律返回 `Option<目标整数>`：数值可表示则 Some，否则 None，即使同型或保证不丢失的宽化也如此。
`uint64()` 等八个全局整数转换函数保留原来的 wrapping 强制转换语义；没有另一套 `try_to_*()` 或 `try_int*()` 内建。
接收者的错误仍正常传播，不能把除零等运行时错误转换成 None。

这些方法和边界定义在 [integer.jk](../src/stdlib/integer.jk)，Option 定义在 [option.jk](../src/stdlib/option.jk)，范围检查用普通 Joky 比较、分支和内建转换实现。
关闭 prelude 后，`import joky/integer` 仍可显式启用这些成员及 Option 类型。
`joky/integer` 和 `joky/option` 共用同一个 Option 声明，可以同时导入且不依赖顺序。
重复模块路径或重复整数成员仍报错。示例见 [integer_methods.jk](../examples/integer_methods.jk)。

### 十进制文本解析

八种整数类型都提供 `parse(input: &String) -> Result<Self, integer.ParseIntError>`，
可通过默认 prelude 或显式导入 `joky/integer` 使用。例如 `UInt16.parse("+0042")` 得到 `Ok(42)`。
输入须包含至少一个 ASCII 十进制数字，允许前导零和前导 `+`。只有有符号类型接受 `-`，
包括 `-0`。空白、进制前缀、下划线和非 ASCII 数字均不接受。

解析从左向右报告第一个错误。`InvalidSyntax(offset)` 指向不合法字符的首字节；
缺少数字时指向输入末尾（空串为 0，单独的合法符号为 1）。
`OutOfRange(offset)` 指向使数值超出目标类型范围的第一位，如 `UInt16.parse("65536")`
得到 `Err(OutOfRange(4))`。两种偏移均为从零开始的 UInt64 字节位置。

## 静态 trait 与泛型约束

```joky
pub trait Eq {
    fn eq(&self, other: &Self) -> Bool
}
struct UserId { value: Int32 }
impl Eq for UserId {
    fn eq(&self, other: &Self) -> Bool { self.value == other.value }
}
fn same<T: Eq>(left: &T, right: &T) -> Bool { left.eq(right) }
fn example() -> Bool {
    let left = UserId { value: 42 }
    let right = UserId { value: 42 }
    same(&left, &right) && Eq.eq(&left, &right)
}
```

- trait 方法可只有签名，也可带默认体；`Self` 表示实现目标。支持 `self`、`&self`、`&mut self`、
  无接收者的关联函数、空标记 trait 和 `@suspends`。无默认体的方法必须实现，参数、返回值、接收者形式与挂起标记逐项匹配。
  impl 方法不写 `pub`，可见性继承 trait；trait 默认模块私有，`pub trait` 可以导出。
- 函数、固有方法和 impl 类型参数支持 `T: Eq + Hash`，每次泛型调用必须满足全部约束。
  不同导入别名仍指向同一 trait；重复别名约束也报错。记录、枚举及透明别名声明暂不接受参数约束。
  泛型体只使用已声明的能力，包括未实例化的模板；不会因某次类型实参恰好拥有某个方法而放行。
- 支持条件实现，如 `impl<T: Value> Value for Pair<T>`。目标支持具体基元、记录 / 枚举，
  包括所有类型和常量实参均已确定的实例，如 `impl Read for Array<UInt8>`。
  泛型实现须按声明顺序完整应用 impl 参数；也支持单参数 blanket impl，如 `impl<T: A> B for T`。
  blanket impl 只能在 trait 定义模块声明；每个 trait 最多一个 blanket impl。
  具体调用/约束证明时若 blanket 与名义实现同时满足条件则报错，没有特化优先级。
  同一 trait 可分别为 Array<UInt8> 和 Array<Int64> 实现；别名实参规范化后按完整目标类型判等。
  同一名义类型的完整泛型实现与具体实例实现不能共存，重复具体目标也被拒绝。
  同一名义类型的多个泛型实现即使条件不同仍拒绝重叠。
  不支持别名目标、部分具体化或特化优先级；trait 或被实现的名义类型必须定义于实现模块。
  固有 impl 的条件同样约束其方法和关联常量；受约束常量需显式绑定目标，如 `Pair::<UserId>.SIZE`。
- 具体类型的点调用优先选择可见的固有方法，否则在当前作用域可见的 trait 中查找。
  多个 trait 提供同名方法时报告歧义，用 `Eq.eq(left, right)` 指定 trait。
  显式 trait 调用不自动取借用，接收者作为普通第一个参数传入。
  无法从实参推导 Self 时可写 `Factory.make::<UserId>(42)`；该类型实参是 Self，不是方法级泛型参数。
- 模板检查时选择的 trait 会保留到单态化阶段。实例类型上额外的固有方法或另一个同名 trait 方法不会改变选择。
  约束证明复用相同义务，单次证明最多 256 个义务、32 层依赖；函数实例与隐藏闭包入口仍受 4096 / 32 限额约束。
- `import module.{type Eq as Equal}` 导入 trait 别名；`import module` 支持 `module.Eq.eq(...)`，
  也让该模块公开的 trait 参与点调用。库模板保留自己的定义作用域，私有 trait 方法不会暴露给消费者。
  trait 和 impl 只影响编译期，生成普通静态调用；JIT、解释器和 AOT 无 vtable、额外类型标签或新增运行时 ABI。

借用、返回引用来源、参数求值顺序、挂起与取消继续沿用普通函数规则。
未声明效果的抽象 trait 调用保守地视为可能分配、失败和保留普通引用。
有函数体的语言函数按参数自动推导借用是否逃逸，包含挂起函数及结构化子任务；
普通 helper 和实例方法无需标注。省略显式 `&` 的实参自动借用也适用于挂起调用；临时值保活到调用完成或取消清理结束。
分析覆盖直接调用、递归、导入函数、泛型模板及具体实例，也检查按值聚合内携带的引用。
返回借用和保存借用分别分析：仅返回视图的 helper 可在调用方继续使用该视图，
不会因此被当成保存了输入。仅在证明参数既不被返回、也不被保存时，才获得完整不逃逸保证；
无法证明时保持保守，仍可按普通来源规则显式传引用。返回输入引用的函数继续合法，
返回值按各引用字段的实际输入来源检查，不会因为省略属性而改变成禁止返回引用。

语言函数和 trait 方法仍可在参数列表后写可选的 `@noescape`，保证全部借用实参不被返回或保留；
`@noescape(key, other)` 只约束指定参数。属性可与 `@suspends` 组合，不能用于 extern。
它不承诺无分配、无失败或无副作用，也不放宽借用跨挂起的存储要求。
显式契约始终检查，不会在推导失败后静默降级。
无函数体的 trait 声明不能推导，需用契约向泛型调用者提供保证；公共库可用契约固定接口要求。
实现方法继承 trait 声明，允许实现参数改名；递归调用也必须通过函数体检查。
函数类型可用 `fn(&T) @noescape -> R` 保留全部参数不逃逸的契约，详见函数值章节。
标准 Eq 声明了 noescape，泛型比较可在调用期借用局部值。缺少该契约的未知 trait 方法仍需
由具体调用处检查存储条件，或使用 arena 对象。单态化后根据实际方法体计算效果，纯实现仍可接受局部值借用，
释放操作仍区分 `needs_arena` 与真正分配的 `uses_arena`。
点调用也保留现有局部借用限制：不借用临时值、不直接借用经 arena 引用解引用后的内联字段。

首版不支持 trait 自身的类型参数、trait 方法独立泛型参数、关联类型默认值、GAT、trait 关联常量、
继承或特化。`+` 支持下述标准 Add 协议，`==`／`!=` 支持[标准 Eq 协议](#key-协议)；其他运算符尚不提供 trait 重载。
标准 Eq / Hash 仍是普通源码 trait，其中 Eq 的声明身份用于相等运算符派发；
编译器检查签名与约束，不证明相等关系、哈希一致性等代数规律。
泛型类型实参支持值及局部借用，复制与存储资格分别检查；自动清理规则见下一节。

借用型 `&dyn Trait` / `&mut dyn Trait` 已支持 JIT、解释器和 AOT 动态分派。
带类型局部初始化、赋值和实参的期望类型触发显式引用擦除；全部关联类型必须绑定。
接口方法以 `&self` / `&mut self` 接收，并声明所有借用参数不逃逸；借用视图只能调用同步方法。
除接收者外不能使用 Self，不能返回引用或含引用结果。未使用的接口也检查这些条件。
`view.method(args)` 与 `Trait.method(view, args)` 按接口声明顺序的槽调用最终默认/覆盖实例；
默认体内部仍按具体 Self 静态分派，同名固有方法和其他 trait 不改变动态槽。
拥有型 `dyn Read<Item = Int32>` 及其借用视图均不能作为满足 `T: Read` 的具体实现传给泛型函数。
需要接收已擦除对象时，可将同步 helper 的参数声明为 `&dyn Read<Item = Int32>` 并通过它调用接口方法；泛型入口可在擦除前接收具体类型。
共享视图可重复调用；独占视图调用共享/独占方法或传给同步 helper 时短期重借用。
视图不拥有或销毁原对象，方法的拥有参数/结果沿普通清理路径处理；结果可为 String、记录、枚举或元组。

`&*view` 建立共享重借用；`&mut *view` 建立独占重借用，要求原视图已有独占权限。
这些组合也支持普通受检引用；不会按值读取 dyn 目标。子借用期间不能冲突使用原视图；
共享副本、helper 转发、赋值与多层分支保留全部原对象来源和字段路径，零大小对象也分别检查。
原对象在视图最后使用之后恢复访问；结束视图不会释放拥有值。

只允许同步局部/参数视图，不允许借用型 dyn 返回、聚合/容器存储、闭包捕获、宿主 ABI，
也不能取得绑定动态方法的函数值。`@suspends` 形参不接受借用型 dyn；活跃视图不能跨语言挂起
或进入并发分支。挂起函数可以调用同步 helper，也可以在挂起点之间短期借用合法的 Copy
局部对象；无引用拥有对象适用下文的拥有值借用规则，dyn 视图本身仍不能跨挂起。
关联绑定描述方法参数/结果，绑定拥有类型本身不等于视图持有该资源；同步方法可以返回拥有值。
解释器时间片暂停保留同步调用的视图与原对象，取消、失败或预算耗尽按普通所有者路径清理。
短期实例方法可以借用既有 State 创建视图，视图不能写回 State；重载后的旧实例继续使用旧方法表。
完整示例见 [borrowed_dyn.jk](../examples/borrowed_dyn.jk)，验收见[实施记录](borrowed-dyn-trait.md)。

裸 `dyn Trait` 是唯一拥有、非 Copy 的动态对象。局部绑定、赋值、实参和返回位置的期望接口
触发拥有转换：非 Copy 具体值移动进去，Copy 具体值复制快照；必须绑定全部关联类型，
具体对象的完整存储树不能包含引用。接口的方法资格沿用上面的借用接收者与 noescape 规则。
不支持向上/向下转换或按值 self 动态方法。

拥有对象支持 `@suspends` 动态方法：调用方也须标记 `@suspends`，直接通过拥有绑定调用，
接收者可以是 `&self` 或 `&mut self`；独占方法要求可变绑定。显式参数与结果须不含引用，
可传递或返回 String、拥有记录、枚举、元组及 FixedArray。默认方法、关联类型绑定和具体泛型实例沿用普通 trait 规则。
对象在方法挂起期间保持存活并保留相应借用，完成后可以继续调用；Pending 恢复不重复求值实参。
失败或取消先清理方法子任务，再释放对象。
通过 `&dyn Trait` / `&mut dyn Trait` 调用挂起方法、绑定方法函数值和 Parallel 挂起分派暂不支持。
接口可混合同步与挂起方法，借用视图仍可短期调用其中的同步方法。
可运行示例见 [suspending_dyn.jk](../examples/suspending_dyn.jk)。

对象可通过工厂返回，存入记录、枚举及拥有容器，保存在挂起帧，并在同一 Parallel 任务树内
作为 join/race 的拥有输入、结果或 branch 捕获。对象的点调用短期借用具体值；
`&object` / `&mut object` 得到动态视图。容器的受检借用访问器及借用迭代也可取得视图，
其来源始终是容器中仍然存活的对象。视图仍不得跨语言挂起或跨 worker。
对象销毁时按具体布局释放字段；原对象移动后不能再使用，Copy 源保留独立值。

Parallel 准入同时检查实际存储及接口的全部具体方法，包括没有调用的方法。
当前使用冻结模块中的保守目标集合；缺少可验证目标或任一目标依赖 Local 绑定时拒绝。
拥有型 dyn 不进入 Rust TaskValue、extern/C ABI、持久 State 或跨树导入/导出。
可执行用例见 [owned_dyn_values.jk](../tests/fixtures/owned_dyn_values.jk)。

### 默认方法与关联类型

方法后的 `{ ... }` 是默认实现，空 `{}` 也是实际方法体。impl 可以省略默认方法，
也可以用同名且签名匹配的方法覆盖，不需要 `override`。默认体在 trait 定义作用域以刚性
Self 检查：即使没有 impl 或所有 impl 都覆盖它，也不能访问实现类型的字段或未声明能力。
默认体选定的 trait 调用在实例化后调用最终覆盖版本，同名固有方法不会改变这一选择。
`Trait.method(...)` 也选择最终实现，不提供强制调用原默认体的语法。直接和相互递归使用普通静态入口。

```joky
trait Source {
    type Item
    fn next(&mut self) @noescape -> Option<Self.Item>
    fn skip(&mut self) @noescape { let ignored = self.next() }
}
fn take<S: Source>(source: &mut S) @noescape -> Option<S.Item> { source.next() }
fn first<S: Source<Item = Int32>>(source: &mut S) @noescape -> Int32 {
    source.next().unwrap_or(0)
}
```

完整可运行输入及显式导入见 [trait_sources.jk](../examples/trait_sources.jk)。
impl 用 `type Item = Int32` 指定关联类型；要求必须且只能定义一次，不能在固有 impl 中声明，
不能加 `pub`，也不能通过不同 Item 选择同一类型的多个 impl。关联类型与方法可以交错、前向引用；
关联项后若还有成员，必须用换行或分号分隔，同一行空白或逗号不算分隔。

`Self.Item` 绑定当前 trait 的项。`T.Item` 必须从可用能力唯一确定所属 trait；多个 trait
都有 Item 时，即使结果相同也报歧义。限定写法 `<T as Source>::Item` 可用于参数或具体类型，
trait 路径支持模块限定及导入别名。具体类型的简写只搜索当前作用域可见的 trait。
`type Item: Show + Other` 声明关联项能力；`S: Source<Item = U>` 同时声明能力与类型等式，
尖括号只接受具名等式，允许多项及尾逗号，拒绝重复、未知项与 `_`。关联项能力列表不接受 callable 或嵌套等式。

投影按基础类型、trait 身份和关联项序号绑定，透明别名不改变身份。刚性模板保留未确定的投影；
只有声明等式或唯一适用 impl 才能确定其类型。推导先从普通参数位置确定 Self，不通过 Item 的结果反推实现类型。
关联能力和等式在定义期与实例期检查；投影、约束证明及其进入的别名展开共用每次请求的
32 层依赖 / 256 义务限额，重复子图复用结果，环报告依赖路径。

默认方法的抽象调用仍只依赖声明的效果契约；当前默认体可推导为纯净，不代表覆盖体自动获得同样保证。
`@noescape` 按参数位置继承，`@suspends` 逐项匹配。具体默认实例按真实 Item 重新检查移动、借用、
存储、挂起与清理，投影不会把引用变成无引用 Copy 值；拥有型聚合跨普通挂起时，
拥有存储须无引用，内联共享借用另按[跨挂起借用](#跨挂起借用)规则检查。
丢弃拥有型结果、失败和取消均走原有清理路径。

Show 采用默认 `to_text(&self) @noescape -> String` 复用 builder 包装；
`Show.to_text(&value)` 选择最终方法，原 `joky/show.to_text` 自由函数保持可用，`print` 复用同一包装。

### 自动清理与显式生命周期

Joky 不再提供 `joky/drop.Drop` 或自动调用用户析构方法。旧的 `joky/drop` 导入会报告迁移错误；
用户自行定义的同名 trait 是普通接口，其方法只在显式调用时执行。

String、Array、List、Map、Set、拥有记录、枚举和元组仍自动释放拥有字段及资源。
作用域退出按逆声明顺序清理；完整记录按字段声明顺序清理，枚举只清理活动变体。
移动转移清理责任；赋值先完整求值右侧，再释放旧值。提前 return、break、continue、
运行时失败和取消同样清理。部分构造只清理已初始化的字段；缓冲区释放只访问已初始化元素。
`mem.drop(value)` 消费值并立即结束其所有权，`mem.replace` 和 `mem.swap` 保留原有契约。

拥有字段可以整体移出；这会消费整个原记录，未选字段仍由原清理责任释放，不能继续访问兄弟字段。
字段替换保持记录完整初始化，借用检查仍保守地覆盖整个记录。泛型记录按实际字段判断 Copy 和布局，
不再添加仅用于用户析构的隐藏拥有槽。需要唯一所有权时，应持有真实的拥有资源。

自定义宿主资源仍使用受检资源 ABI：release 同步、不可失败、不可访问 Joky 数据，遵守所属线程与模块保活约束。
业务关闭、提交、回滚、通知及节点修改应使用显式方法；需要等待或返回错误的业务动作不能放进 release。
显式方法未被调用时，失败和取消仍释放底层资源，但不保证执行这些业务副作用。没有新增通用 defer。

挂起、取消、模块重载和 VM 销毁保留普通所有权清理；子任务与宿主操作先停止，之后释放其借用来源。
普通引用的任务期保留规则不因提前释放容器而缩短。Rust runtime 与宿主适配器自身的 Rust Drop 不受影响。
迁移范围和验证责任见[自定义 Drop 撤回记录](custom-drop-withdrawal-review.md)。

## 不可变共享值 joky/shared

`import joky/shared.{type Shared}` 提供同一任务树内的不可变共享拥有值。
`Shared.new(value)` 消费输入并冻结完整数据；`share(&self) -> Shared<T>` 创建独立拥有句柄；
`get(&self) -> &T` 只读借用内容。句柄本身非 Copy，借用不得越过对应句柄的释放、移动或覆盖。
不需要生命周期参数；移动、临时借用与失败／取消清理沿用普通所有权规则。

首版支持无引用的普通数据、String、Array／List／Map／Set、FixedArray、记录、元组、枚举，
以及非捕获语言函数值的有限组合。拒绝引用、裸指针、外部资源、捕获闭包、dyn 和嵌套 Shared。
所有枚举变体和泛型实参都参与检查。包含函数值时，Parallel 仍验证冻结模块的完整候选调用图。

冻结按已初始化内容建立一次独立只读快照，不保留容器的空闲容量；期间新旧数据同时计入预算。
此后 share 不复制载荷，开销与表大小无关。
共享载荷及其管理结构向创建任务根计费一次，各句柄另外承担自身控制块费用；最后一个拥有句柄
销毁后才释放载荷并退款。正常结束、失败和取消均遵循同一规则。

拥有句柄可以在同一根任务的 join/race、scope/branch 之间移动，在 Parallel 下交给不同 worker；
不开放宿主 TaskValue 输入／输出、持久实例状态或跨根任务共享。其中的函数值沿用模块代码的保活机制。
从 get 得到的借用仍遵守现有作用域借用准入；需要将工作分派到其他 worker 时，优先移动 share 返回的拥有句柄。

## 导入与 prelude

默认 prelude 提供 `assert(condition: Bool, message: &String) -> Unit`；关闭 prelude 时
显式导入 `joky/check.{assert}`。原来的 `require` 已改名为 `assert`，不保留旧别名。
消息参数具有不逃逸契约，可直接写 `assert(ok, "错误信息")`、`assert(ok, message)` 或
`assert(ok, &message)`。自动借用不移动已有字符串，临时字符串保活到调用结束。
参数按从左到右的普通调用规则求值（condition 为 true 时仍求值 message）；true 正常返回，
false 产生终止性 RuntimeError，跳过后续普通执行并完成资源清理。错误拥有消息文本，
直接调用定位到 assert 的真实源码调用处，别名与跨模块调用保持来源；经函数值调用时定位到
被调用函数定义。解释器保留已有调用轨迹；原生同步调用在失败传播时保留源码调用点，
通过 `Error::native_call_sites()` 查询，CLI 渲染文件与行号；不提供字节码 PC 或原生栈。
任务失败继续必要清理并保留首个错误。消息构造先失败时报告 ResourceLimit，assert 尚未执行。
诊断消息独立于任务 arena 保活。该接口不依赖宿主自定义注册，Debug 和 Release 均执行检查。

默认 prelude 还提供 `joky/assertions` 的两个普通泛型函数：

```joky
pub fn assert_eq<T: Eq + Show>(actual: &T, expected: &T) @noescape
pub fn assert_ne<T: Eq + Show>(actual: &T, expected: &T) @noescape
```

关闭 prelude 时显式导入 `joky/assertions.{assert_eq, assert_ne}`。两侧必须同型并实现
`joky/eq.Eq` 和 `joky/show.Show`；支持所有整数、Bool、Rune、Unit、String 及浮点数，
用户类型可实现这两个 trait。容器仅有 Show 不足以用于相等断言，不隐式添加递归相等规则。
它们借用参数，可直接写 `assert_eq(text, "ready")`，之后继续使用 text；实参从左到右各求值一次。
拥有型下标元素仍须显式借用，如 `assert_eq(&values[0], "first")`。
整数实参为另一侧的字面量提供类型推导，如 `assert_eq(text.byte_length(), 5)`；
两个已经定型的不同整数类型仍需显式转换。
成功时不调用 Show；失败时才显示 actual / expected 的 Show 文本，统一加双引号，
转义引号、反斜杠、换行、回车、制表及其他 ASCII 控制字符。双引号表示显示文本，并非实参类型。
浮点数使用精确 IEEE 比较，不含误差容限；需要近似比较时用 `assert` 写出容差条件。

`check` / `run` / `test` 沿用普通调用的静态检查；运行时失败为 RuntimeError。
CLI 的 `run/test` 将这两个断言的失败主定位放在调用处，保留完整调用轨迹；
嵌入 API 仍保留标准库内原始错误位置及调用轨迹。独立 AOT 程序沿用现有字节区间诊断，
显示相同的 actual / expected 与调用点区间，尚不渲染源码行。
比较或显示方法自身出错时保留其真实错误来源。

`joky/check` 的 `panic(message: &String)` 默认由 prelude 导入，可直接写 `panic("错误信息")`，
也支持插值字符串与已有字符串的自动借用。关闭 prelude 时显式导入 `joky/check.{panic}`。
它无条件产生终止性 RuntimeError，沿用 assert 的消息保活、调用位置与资源清理规则，不负责 IO。
编译器将绑定到该内置函数的直接调用视为发散表达式，别名调用同样有效：

```joky
fn unwrap(value: Option<Int32>) -> Int32 {
    match value {
        Some(n) => n,
        None => panic("Missing value"),
    }
}
```

发散分支不参与结果类型合并，也不需要补返回值；后续必定不可达的表达式仍报告编译错误。
当前没有用户可声明的 `Never` 类型；普通包装函数及函数值调用仍按声明的返回类型检查。
panic 的函数值签名为 `fn(&String) -> Unit`，间接调用需显式传引用。
显式 `&"..."` 仍不支持：自动借用仅在受检查的调用边界创建临时绑定，不开放可逃逸的临时引用。

内嵌标准库用 `#intrinsic("标识符")` 声明编译器提供的操作。例如字符串复制桥接声明为：

```joky
#intrinsic("text.clone")
fn copy_text(text: &String) @noescape -> String
```

这类声明没有占位函数体，尾随分号可省略，与 `extern fn` 一致；函数名可改变，操作身份由注解标识符决定。
部分 domain 调用适配函数带同类注解并保留实际源码函数体，编译器仍在调用点检查及捕获操作身份。
该属性只允许受信任的内嵌标准库使用；普通文件或用户模块中的同名路径和属性不授予权限。
未知标识符、跨模块权限、错误声明形式和不符合操作要求的签名均会被拒绝。

源码库包括 `joky/option`、`joky/result`、`joky/integer`、`joky/array`、`joky/list`、`joky/set`、`joky/map`、`joky/string`、`joky/json`、`joky/json/typed` 和 `joky/prelude`；
`joky/vm` 是宿主绑定模块。路径使用 `/`，模块成员与枚举构造器使用 `.`。
导入必须位于全部声明之前，不执行用户代码；支持用户文件模块，尚无通配导入。

```joky
import joky/option as opt.{type Option as Maybe, Some as Present, None as Missing}

fn make() -> Maybe<Int32> { Present(42) }
fn empty() -> opt.Option<Int32> { Missing::<Int32> }
fn read(value: Maybe<Int32>) -> Int32 {
    match value { Maybe.Some(n) => n, opt.Option.None => 0 }
}
```

- 默认模块名为路径末段，例如 `option`；通常直接写 `import joky/option`，仅在需要规避重名时使用 `as opt` 替换该模块名。
  `import joky/option.{type Option as Maybe} as opt` 也合法。
  模块别名与成员选择可同时使用，`opt.Option`、`opt.Some`、`opt.Option.Some` 指向同一枚举声明。
- `import joky/option.{type Option}` 引入类型名及其构造器命名空间，因而允许 `Option.Some(42)`。
  类型别名导入 `type Option as Maybe` 同样允许 `Maybe.Some(42)`；这与透明类型声明 `type X = ...` 不同。
  裸 `Some(42)` 由单独选择的构造器或 prelude 提供；仅选择 `Some` 不会顺带引入裸类型名 Option。
  `None::<Int32>`、`Missing::<Int32>` 可显式指定无载荷构造器的类型参数，不加调用括号。
- 宿主模块也支持别名及选择性导入，例如
  `import joky/vm as engine.{type Vm as Engine, call_int32_0 as invoke}`。
  `engine.Handle` / `Engine` 保留原 opaque 身份，`engine.create()` / `new()` 绑定原宿主入口。
  `call_int32_0/1/2` / `register_int32_0/1/2` 的别名保留原有参数及 ABI 限制。
- 默认 prelude 提供容器类型名 `Array`、`Map`、`Set`。调用其模块级函数仍需显式导入对应模块。
- 默认 prelude 引入 `Option`、`Some`、`None`、`Result`、`Ok`、`Err` 及上述基础方法，以及整数的 16 个 `to_*()` 方法与 `MIN` / `MAX`。
  四个 wrapping 转换函数 `int32` / `int64` / `uint32` / `uint64` 属于语言内建，不受 prelude 开关影响。
  prelude 还引入 `print` / `println` / `eprint` / `eprintln`、`assert` / `panic`、`assert_eq` / `assert_ne`，不引入 VM。显式 `import joky/prelude` 可在关闭默认 prelude 后恢复这些名称；
  `import joky/prelude as p` 提供限定名称及相应类型的成员方法。
- CLI 的 `run` / `build` 支持 `--no-prelude`；Rust 中用
  `TypeRegistry::with_prelude(false)` 或 `set_prelude_enabled(false)`，
  `VmEngine::set_prelude_enabled(false)`，以及编译开始前的 `AotCompiler::set_prelude_enabled(false)`。
  已规范化 AST、已加载模块和挂起任务保留其绑定；开关作用于后续源码编译。
- 显式选择性导入的重复名称、重复模块路径、模块别名与同级声明冲突均报错；`_` 不能用作导入名称。
  局部值遮蔽导入的构造器、函数和模块前缀；局部字段或方法仍按原规则查找。
  同级函数可以遮蔽 prelude 的裸构造器或打印函数，限定名称仍可用。
  本地类型声明与 prelude 的 Option、Result、Array、Map 或 Set 同名会报错；需要自定义同名类型时关闭 prelude。
- 标准声明在同一个 TypeRegistry 环境及其克隆之间共享身份，重复规范化、显式导入和重载不会复制标准枚举。
  用户枚举仍在每次解析时获得新身份。导入只更改可见名称，不复制声明，也不会让用户同名变量捕获库内部引用。

标准库源码使用独立的模块作用域：`integer.jk` 显式导入 `joky/option.{type Option, Some, None}`，
`prelude.jk` 列出默认提供的类型和构造器。库自身不隐式导入 prelude；用户的同名声明或新增方法不会改变库内部的名称解析。
这些内嵌源码模块共享缓存和类型身份。用户模块使用相同的作用域与导入绑定机制，按每次编译的依赖图加载。

## 程序输入与标准流

入口继续使用 `fn main()` 或 `fn main() @suspends`，返回 Unit 或 Int32。
`joky run <文件或项目> -- <程序参数>...` 把分隔符后的全部参数交给程序，包括空串、空格、
Unicode、`--help` 和 `--task-workers`。原生产物使用 `./program [--task-workers N] -- <程序参数>...`。
Joky 自身选项放在分隔符之前；项目自动发现时若要传参，显式写 `joky run . -- ...`。
没有输入文件时的 `joky run -- -file.jk` 仍用于保护以 `-` 开头的源码文件名。

`run` 在 stderr 连接终端时显示 `Loading`、`Compiling`、`Running` 三个启动阶段，
并报告加载、编译和总启动耗时；解释器模式的编译目标标为 `bytecode`。
`-q` / `--quiet` 关闭这些提示，`-v` / `--verbose` 在 stderr 重定向时也显示；两者不能同时使用。
提示不写入 stdout，错误诊断不受 quiet 影响。启动耗时截至进入程序执行，
不包含 `main` 内部的初始化或程序通过嵌入式 VM 加载脚本的时间。

`import joky/process` 提供以下挂起函数；错误类型为 `joky/fs.IoError`：

| API | 返回值与规则 |
| --- | --- |
| `process.args()` | `Result<Array<String>, IoError>`；按原顺序返回应用参数，不包含程序名或 Joky 自身参数 |
| `process.env(name: &String)` | `Result<Option<String>, IoError>`；未设置为 `None`，空值为 `Some("")` |
| `process.env_or(name: &String, fallback: String)` | `Result<String, IoError>`；仅未设置时返回 fallback，保留空值，读取错误原样返回；fallback 总会先求值 |
| `process.current_dir()` | `Result<String, IoError>`；程序启动时调用者的绝对工作目录 |
| `process.resolve_path(path: &String)` | `Result<String, IoError>`；相对路径按启动目录拼接，绝对路径保持不变，不检查文件是否存在 |

参数、环境和目录在启动时拍快照，任务间只读共享；不提供修改环境或工作目录的 API。
快照总文本上限为 4 MiB，参数与环境项合计最多 65536 项。环境名称不得为空或包含 `=`、NUL；
非 UTF-8 参数或被查询的环境值返回 `InvalidInput`，不做有损替换。不存在的环境变量与编码错误不同。
`resolve_path` 不接受空路径或 NUL，也不提供路径沙箱或规范化保证。

项目资源仍按项目／应用目录解析；来自用户的文件参数应先用 `process.resolve_path` 转成绝对路径。
原生启动在进入应用目录前保存调用者目录，因此 `run` 与搬动后的原生产物一致。
嵌入 VM 默认不获得参数、环境或 stdin；Rust 宿主须显式提供 `ProcessContext` 和 stdin 能力，缺失时返回 `Unsupported`。

`print` / `println` 写 stdout，`eprint` / `eprintln` 写 stderr，均接受实现 `Show` 的共享借用，
默认 prelude 提供这四个函数。每次格式化完成后，在对应流的锁内写完并刷新；失败进入运行时错误通道。
`io.flush_stdout()` / `io.flush_stderr()` 显式刷新，不添加任何输出。
这些输出函数同步执行，可在受检 Parallel 任务中调用；不同流及不同调用之间不保证整体顺序。

`import joky/io` 的输入 API：

| API | 返回值 |
| --- | --- |
| `io.stdin() @suspends` | `Result<io.Stdin, fs.IoError>`；获取独占读者，已有读者时返回 `Busy` |
| `input.read_line(limit: UInt64) @suspends` | `Result<Option<String>, io.ReadError>`；移除末尾 LF 或 CRLF，空行为 `Some("")`，无数据的 EOF 为 `None`，无换行的非空末行仍返回 `Some` |
| `input.read_bytes_limited(limit: UInt64) @suspends` | `Result<Array<UInt8>, io.ReadError>`；读取剩余输入直至 EOF，允许非 UTF-8 字节 |
| `input.read_text_limited(limit: UInt64) @suspends` | `Result<String, io.ReadError>`；读取剩余 UTF-8 文本，空输入返回空串 |
| `input.close() @suspends` | `Result<Unit, fs.IoError>`；消费读者并等待其文件句柄清理，不关闭进程的 stdin 描述符 |

所有读取上限均为 1..=1048576 字节；行上限包含 LF／CRLF，恰好等于上限且到达行尾／EOF 时成功。
读者有 4 KiB 缓冲；各读取方法共享未消费数据。`ReadError` 包括 `Io(fs.IoError)`、
`Utf8(string.Utf8Error)`、`InvalidLimit`、`LimitExceeded`、`Closed`。
I/O、超限或 UTF-8 错误后读者失效，后续读取返回 `Closed`；非法上限不读取、不使读者失效。
丢弃读者可能丢弃预读数据，连续读取应复用同一个读者。
底层 `fs.stdin()` 返回同样独占的 `fs.File`，沿用文件 API 的逐块读取、内容上限与任务预算规则；
需要行缓冲和上述错误失效规则时使用 `io.stdin()`。

输入读取走有界文件服务，不阻塞任务 worker。取消撤销交付并关闭相关逻辑句柄，但不能保证中断
已经开始的系统读取；该读取可能稍后消费输入。清理完成前独占 stdin 仍被占用，新读者返回 `Busy`。
不应在取消后立即创建新读者继续同一输入协议。嵌入宿主的 `FileSystem::stdin` 默认不支持；
文件服务 V1 C 描述符未扩展 stdin 操作。

示例：[参数与文件](../examples/files.jk)、[域名参数](../examples/dns_lookup.jk)、
[逐行过滤](../examples/stdin_lines.jk)、[JSON 管道](../examples/stdin_json.jk)。

## 静态检查

`joky check [--no-prelude] [--diagnostic-format <text|json>] [<file.jk> | <project-dir> | joky.toml]` 复用编译器完整前端，
检查导入、语法、类型、泛型约束、所有权、借用、`@noescape` 和挂起限制。
包含未调用的生产函数和泛型模板的检查；`#test` 函数体由[原生测试](#原生测试)检查。不执行 `main`、初始化 VM、生成机器码或字节码，也不调用链接器。
无需系统 `cc` 或 runtime archive，不创建临时构建目录、可执行文件或 `dist`。

- 单文件可以没有 `main`，适合检查库模块；若定义 `main`，其签名仍须满足 CLI 程序入口规则。
- `[project]` 应用必须有合法的配置入口及 `main`，沿用 `run/build` 的清单验证和 `source-root`。
  检查入口及其导入依赖，不递归检查未导入的 `.jk` 文件，也不检查仅列为资源的脚本。
  `[package]` 库不需要入口；递归检查自身源码根内所有普通 `.jk` 文件及其导入依赖，
  跳过隐藏目录、`target`、`dist` 和带有 `joky.toml` 的子目录，不跟随扫描遇到的符号链接。库自身至少包含一个普通 `.jk` 文件。
- CLI 只接受标准宿主声明；任意自定义 `extern fn` 仍需嵌入方注册，不能靠静态检查推定存在实现。
- 默认开启 prelude；`--no-prelude` 和显式导入规则与 `run/build` 相同。
  省略输入时从当前目录向上发现 `joky.toml`；`--` 后的参数作为文件路径。
- 默认文本模式成功时不输出内容，失败时将诊断写入 stderr。`--diagnostic-format json` 将检查结果写入 stdout，
  见 [JSON 诊断](cli.md#json-诊断)。两种模式均以 `0` 表示成功，`1` 表示失败。
- 不接受 `--interpreter`、`--parallel`、`--task-workers` 或 `-o`，也不读取 `JOKY_TASK_WORKERS`。
  并行准入报告使用 `explain-parallel`；格式检查使用 `fmt --check`。

检查通过表示静态语义有效，不保证运行时不会发生除零、越界、I/O 或动态并行准入错误。

## 原生测试

```sh
joky test [--interpreter] [--no-prelude] [--filter <text>] [--list] [--nocapture] [--timeout-ms N] [<file.jk> | <project-dir> | joky.toml]
```

`#test` 声明可执行测试，是声明属性；`@suspends` 仍表示函数效果。示例见
[testing.jk](../examples/testing.jk)。测试沿用普通函数的类型、所有权、借用和错误语义：

- 仅用于模块顶层、无参数、无泛型、返回 Unit 的函数；名字不能是 `main`。
  可以加 `pub`，不需要加；可以同步，也可以标记 `@suspends`。`#test` 不接受括号、参数、重复或其他声明属性组合。
- 同文件测试可访问私有函数、类型和方法。用 `assert(condition, message)` 检查条件，
  用 `assert_eq(actual, expected)` / `assert_ne(actual, expected)` 比较值并在失败时显示两侧内容。
  断言失败、`panic`、运行时错误、子进程异常退出或超时均记为失败。
  测试文件不需要 `main`；若存在，检查其入口签名但不执行它。
- 单文件只运行本文件的测试，导入只编译依赖的生产代码，不执行或类型检查依赖中的测试体。
  文件根目录继续作为导入根，不自动套用附近的项目清单。
- 应用项目发现配置入口及其导入的本包模块中的 `#test`，同时递归查找 `source-root` 中的 `*_test.jk`。
  库包递归发现自身源码根所有普通 `.jk` 文件中的测试；两者都不发现依赖包的测试。
  扫描跳过隐藏目录、`target`、`dist` 和符号链接。带有 `joky.toml` 的子目录是独立项目，其测试归该项目运行。
  显式导入其中的模块时仍按正常规则检查生产代码。
  同一源码去重。应用清单要求 `name`、`entry`，测试应用入口可以不含 `main`；库清单不需要 `entry`。
  测试子进程保留所属清单的依赖解析配置，不依赖临时测试目录或调用者工作目录。
- 显示名称为相对源码根的 `module/path::function`，按名称排序并串行执行。
  `--filter` 按完整名称的大小写敏感子串匹配；`--list` 输出筛选后的名称，不执行测试。
  执行或列出前，所有发现的测试模块都经过静态检查；过滤不会隐藏这些模块中的编译错误。
- 每个测试在新子进程和新 VM 中加载所属模块，默认 JIT，`--interpreter` 使用字节码解释器。
  前一个测试的 VM、任务和运行时状态不会带入下一个测试。文件系统等外部副作用不由进程隔离自动回滚。
- 父进程实施逐测试硬超时，同步死循环也能终止；`--timeout-ms` 接受 `1..=86400000`，默认 `30000`。
  计时包括子进程中的编译和执行，不包括父进程的发现与静态检查；没有禁用超时的取值。
  超时会终止并回收进程，不能保证进程内的清理完成；正常完成和运行时失败沿用原有清理路径。
- 默认捕获 stdout / stderr，成功时隐藏、失败时分流展示到 stderr，最多保留每个流的前 1 MiB，超出部分持续排空并标记截断。
  `--nocapture` 直接透传两个流；逐项状态和汇总写到 stdout。全部通过返回 0，其余返回 1；
  未发现测试或筛选无匹配也返回 1，避免空测试集误报成功。
- 省略输入时向上发现清单；`--no-prelude` 规则不变，以 `-` 开头的文件名放在 `--` 后。
  首版不接受 AOT、Parallel、worker 参数或程序参数，不读取 `JOKY_TASK_WORKERS`。
  测试 VM 提供下述独立输入与文件服务；AOT 测试运行及预期失败标记留待后续。

普通 `check` / `run` / `build` 会解析测试声明并验证其签名，但在名字绑定前移除测试函数，
不检查测试体类型、不生成测试入口，也不能从生产代码调用测试函数；导入声明仍按普通规则解析。
检查测试体请用 `joky test` 或 `joky test --list`。测试与生产函数可以共享普通辅助函数；
辅助函数本身不因此变成条件编译声明。`fmt` 保留 `#test`。

### 测试输入上下文

`import joky/testing` 提供普通挂起函数，无需修改 `#test` 签名。完整可运行示例见
[testing_inputs.jk](../examples/testing_inputs.jk)：测试配置输入、创建配置文件、调用应用，
再断言返回码和输出文件内容。

| API（均为 `@suspends`） | 返回值与行为 |
| --- | --- |
| `testing.set_args(values: Array<String>)` | `Result<Unit, fs.IoError>`；消费数组，整体替换参数列表，不含程序名 |
| `testing.set_env(name: String, value: String)` | `Result<Unit, fs.IoError>`；新增或覆盖环境变量，允许空值 |
| `testing.remove_env(name: String)` | `Result<Unit, fs.IoError>`；删除环境变量，不存在时也成功 |
| `testing.set_stdin(text: String)` | `Result<Unit, fs.IoError>`；整体替换 UTF-8 输入文本，允许空文本和 NUL |
| `testing.temp_dir()` | `Result<String, fs.IoError>`；获取当前测试临时目录，不冻结输入 |
| `testing.stdout()` | `Result<String, fs.IoError>`；读取当前累计标准输出的独立快照，不清空、不冻结输入 |
| `testing.stderr()` | `Result<String, fs.IoError>`；读取当前累计标准错误输出的独立快照，不清空、不冻结输入 |

每个测试开始时，参数列表与环境映射为空，stdin 为 EOF，不继承父进程参数、环境变量或终端输入。
应用继续使用 `process.args()`、`process.env()`、`process.current_dir()`、`process.resolve_path()` 和
`io.stdin()` / `fs.stdin()`，无需调用 testing 模块。

每个测试的 stdout / stderr 初始为空，分别记录 `print` / `println`、`eprint` / `eprintln`
产生的 UTF-8 文本，保留换行、NUL 与 Unicode。可用 `assert_eq(testing.stdout()!, expected)`
断言输出，完整示例见 [testing_output.jk](../examples/testing_output.jk)。读取不清空，旧快照也不随新输出改变；
没有清空接口。输出查询在输入冻结前后都可用，不冻结输入。
并发输出按实际写入次序累计，单次输出调用不会互相拆分；查询仅保证包含已经完成的写入，
需要完整任务输出时先 join 或结束 scope。

两路输出各限 1 MiB（按 UTF-8 字节计），恰好达到上限可读取；任何一次写入使累计内容超限后，
该路的后续查询一直返回 `fs.ErrorKind.LimitExceeded`，不会返回截断文本，也不影响另一条流。
超限不阻止真实输出继续写出。运行器原有失败输出报告和 `--nocapture` 行为不变。
真实输出写入失败仍按原有 IO 错误终止执行；嵌入宿主若随后继续查询，该路返回 `SystemFailure`，不声称快照完整。
捕获仅覆盖 Joky 标准输出 API，不包括外部子进程、宿主直接写文件描述符、编译器诊断或测试报告。

在首次 `process` 查询（即使查询返回错误）或首次打开 stdin 时，整组输入冻结；
之后不能再修改配置，宿主拒绝更新并返回 `fs.ErrorKind.Busy`。先完成 setup，再调用应用；可以将 setup 写成普通辅助函数。
`testing.temp_dir()` 在冻结前后都可调用，适合配置阶段构造路径；`process.current_dir()` 返回同一目录，
同时属于应用输入读取。每次设置单独提交；无效输入或超限不会破坏该次调用前的配置。

参数不允许 NUL；环境名不允许空串、`=` 或 NUL，环境值不允许 NUL。非法值返回 `InvalidInput`。
参数和环境沿用进程快照的总量限制：最多 65536 项、连同目录共 4 MiB；参数传输包（每项含一个分隔字节）
也不得超过 4 MiB。stdin 独立限制为 1 MiB，超限返回 `LimitExceeded`。
首版提供文本 stdin，不提供无效 UTF-8 字节注入。stdin 保持单读者；关闭或丢弃读者后可以重开，
但读取位置继续前进、不重置；`io.Stdin` 的预读丢弃规则与正常 stdin 相同。

每个测试都有独立真实临时目录，文件服务将相对路径解析到该目录；显式绝对路径仍按原生文件规则处理。
源码导入仍使用原源码根，与运行时临时目录分开。测试可用 `fs.open` 创建 fixture 和读取应用输出。
父进程持有临时目录，在正常结束、运行时失败和硬超时终止子进程后删除；普通返回路径的清理错误会报告为失败。
`--list` 不创建测试目录；临时文件没有自动保留选项。强制终止父进程或机器崩溃不保证清理。

普通 `run/build` 和默认嵌入 VM 不授予测试上下文能力；这些设置和查询函数均返回 `Unsupported`。
Rust 嵌入测试可显式使用 `FileService::testing(existing_directory, limits)`，由宿主管理目录生命周期；
克隆服务共享同一上下文，不同服务独立，配置不会修改操作系统环境、argv、当前目录或实际 stdin。
若随后调用 `with_process_context`，该服务改用不可变过程快照并关闭测试配置、输出捕获和查询接口，文件与 stdin 后端保留。

## Joky 项目模式

包含 `joky.toml` 的目录可直接作为 `joky check` / `joky test` / `joky run` / `joky build` 的输入，也可显式传入清单文件。
不提供输入时，从当前工作目录向上查找最近的清单；显式传入项目目录时要求该目录本身包含清单。
显式 `.jk` 文件继续使用单文件规则，不自动套用附近的项目配置。

```toml
[project]
name = "chat"
entry = "main.jk"
source-root = "."
resources = ["contract.jk", "script"]
```

- `name`、`entry` 必填。名称是原生可执行文件名，仅允许 ASCII 字母、数字、下划线和连字符。
- `entry` 是相对项目根目录的 `.jk` 文件；`source-root` 默认 `.`，入口与本包模块均须位于该源码根内。
  例如入口可为 `src/bin/main.jk`、源码根为 `src`，此时 `import common` 解析 `src/common.jk`。
- `resources` 默认为空，列出相对项目根目录的运行时文件或目录，构建时保留其相对布局，目录递归复制。
  不能列出项目根 `.`、外部路径、符号链接、特殊文件，或与可执行文件及构建元数据冲突的路径。
  重复项和重叠目录合并。资源清单用于打包，不构成文件访问沙箱。
- `entry`、`source-root` 和 `resources` 路径不可包含 `..` 或绝对前缀；规范化后的源码根、入口和包内导入也不可越界。
  未知字段、重复 TOML 键和类型错误均拒绝。可选的顶层 `version = 1` 标识当前清单版本。
- `joky run` 的文件服务根为项目目录，JIT 与解释器一致；`--task-workers N` 沿用已有的 Parallel 执行模式。
  内嵌 VM 的 `module_file` / `load_file` / `publish_file` 因而不依赖调用 CLI 时的工作目录。

项目构建默认输出 `<项目>/dist/`，`-o` 指定输出目录，相对路径按调用 CLI 时的工作目录解析。
目录内包含名为 `name` 的原生程序、声明的资源和 `.joky-bundle` 构建标记。
原生程序启动时先定位自身所在目录，再启动运行时；从其他目录、经 PATH 或符号链接启动均使用应用资源根。
整个目录可搬动后直接运行，目标平台沿用本机 AOT 构建支持范围（macOS / Linux）。
输出不包含未声明的 host 源码，也不需要安装 Joky 编译器。

构建先完成临时产物，再发布到输出目录。失败保留已有产物；成功可替换同名项目以前生成的目录，
普通目录、符号链接与其他项目的产物拒绝覆盖。输出不能与源码或运行时资源重叠。
打包资源若也是本次 host 编译的源码，使用同一编译快照，避免共享契约与 host 内容不一致。
重新构建成功会替换包内资源；更新 host 应停机重启，业务热更新仍通过应用显式的发布流程完成。

项目配置支持下述本地源码依赖，不包含依赖下载、workspace、多 target 或自动创建脚本 VM。脚本依赖与热更新契约仍由
`Vm.module_file` / `Vm.require` 等已有 API 管理；示例见 [chat 项目](../examples/chat/README.md)。

### 本地库包与 path 依赖

库包以 `joky.toml` 中的 `[package]` 声明，与 `[project]` 二选一：

```toml
[package]
name = "common"
version = "0.1.0"
source-root = "src"
```

`name` 必填，字符规则与应用名相同。`version` 是可选非空字符串，仅作标识信息，
首版不解析版本范围或按版本选择来源；`source-root` 默认 `.`。
库不要求 `main`，不接受 `entry` 或 `resources`。可以 `joky check <库目录>` 和 `joky test <库目录>`，
不能直接 `run`、`build` 或 `explain-parallel`；通过应用入口编译和执行库代码。

应用和库均可声明直接依赖：

```toml
[dependencies]
common = { path = "../common" }
```

依赖值只接受 `path`，指向包含 `[package]` 清单的目录；相对**声明这条依赖的清单目录**解析。
这里允许 `..` 以复用相邻目录，但不接受绝对路径、Git URL、registry 名或版本约束。
只从显式路径读取源码，不搜索环境变量、工作目录或全局包目录。

`import common/greeting` 对应该依赖源码根中的 `greeting.jk`；必须指定模块，不能只写 `import common`。
模块的可见名称仍默认是最后一段 `greeting`。`common` 是当前包给依赖起的别名，不要求等于依赖清单的 `name`。
依赖包内部的 `import helper` 从自己的源码根解析，其声明的依赖别名也只在该包生效。
调用方不能直接使用传递依赖的别名，库也不能借用调用方的模块或依赖声明。
`joky/…` 继续指向标准库；依赖别名必须是单个模块标识符，不能是 `joky`，也不能与本包源码根下同名文件或目录冲突。

相同规范化清单目录只加载为一个包：路径中的 `.`、`..`、目录符号链接和不同依赖别名不创建新身份。
菱形依赖共享类型、trait 和 impl，内部模块名称按包名及规范化包内路径生成，与别名、依赖遍历顺序及 checkout 位置无关。
同一模块内，指向同一文件的重复 import 仍报错；跨模块可以用不同依赖别名引用同一包。
同一包名若指向两个不同目录，即使 `version` 文本相同，也会报来源冲突；首版不支持同包多版本。
包依赖环即使尚未导入任何模块也拒绝，整个图最多 128 个包；源码模块继续使用原有环检测及深度限制。

各包源码根必须互不重叠，包内文件符号链接解析后仍须留在本包源码根中。
如使用 vendor 目录，应将它放在应用的 `src` 之外，并为各包分别设置 `source-root`。
这些规则用于确定来源与身份，不是运行时文件访问沙箱。
依赖中的源码错误仍定位真实文件，并保留编译快照；`pub` 和私有成员规则不变。

`check`、`test`、`run`、`build`、`explain-parallel` 共享包解析规则。
显式传入 `.jk` 文件继续使用单文件模式，不自动采用相邻的清单。
AOT 将静态导入的依赖代码编入应用，运行产物无需依赖源码目录。
构建输出不得覆盖或位于依赖包目录内；依赖包不自动提供运行时资源。
应用的 `resources` 仍由应用显式声明；运行时 `Vm.module_file` 等脚本加载接口不自动继承 CLI 的包依赖图。
未声明依赖的应用保留原有模块名，与 ModuleSources／热加载脚本的契约一致；声明依赖后进入包命名空间。
嵌入 Rust 宿主可用 `SourcePackage` / `PackageSources` 显式提供同一套来源图，或继续使用 `ModuleSources` 快照。

当前没有下载、锁文件、发布、依赖更新命令或二进制包 ABI。本地源码修改在下次编译时生效，
`version` 不冻结目录内容。示例见 [应用清单](../examples/packages/app/joky.toml)、
[库清单](../examples/packages/common/joky.toml) 和 [共享模块](../examples/packages/common/src/greeting.jk)。

## 用户文件模块

单文件 CLI 以入口文件所在目录为唯一源码根目录；项目模式使用清单的 `source-root`。`import math` 对应该目录下的
`math.jk`；同包文件里的导入也从该包根目录解析，不相对于文件自身。
项目声明本地包依赖时，依赖别名按上一节路由到对应包的源码根。
不隐式搜索当前工作目录、环境变量或全局包目录；import 路径由标识符段和 `/` 组成，不能包含 `..`，
`joky` 命名空间保留给标准库。符号链接解析后的依赖文件也必须位于源码根目录内。

`math.jk`：

```joky
pub fn add(a: Int32, b: Int32) -> Int32 { a + b }
```

`main.jk`：

```joky
import math.{add}
fn main() -> Int32 { add(20, 22) }
```

上述程序在 JIT、解释器和 AOT 下均返回退出码 42。打印结果并正常退出的完整示例见
[examples/packages/app/src/main.jk](../examples/packages/app/src/main.jk)；该项目同时导入同包 `math` 模块与本地依赖 `common/greeting`，使用 `joky run examples/packages/app` 运行。

- 函数、记录、枚举、透明类型别名、模块常量、impl 内的方法和常量默认私有；`pub` 标记对其他模块公开的声明。
  `pub enum` 同时公开全部构造器；不同枚举的同名成员可以共存，裸导出名有歧义时须使用类型限定名。
  `pub struct` 只公开类型本身，字段默认私有，可按字段写 `pub` 跨模块读写与构造。
  impl 本身不写 `pub`，按成员分别写 `pub fn` / `pub const`。
- 模块别名、选择性导入及导入重命名沿用标准库规则；例如 `import app/data as d.{type Choice, Value}`。
  公开类型可用 `d.Choice`；仅选择 `type Choice` 即可写 `Choice.Value(...)`，
  裸构造器仍需单独选择。模块别名与同名函数冲突时，显式重命名模块别名。
- `pub type Number = Int32` 导出透明别名；别名本身不创建新的构造器或类型级成员命名空间。
  公共 API 可以使用依赖模块的类型；同一次加载中的菱形依赖共享同一个名义身份。
- 每个用户模块继承本次编译的 prelude 设置，且保留自己的导入和私有辅助声明。
  调用方不能补入缺失名称，也不能通过规范化后的内部名称访问私有声明。
  普通 import 不重新导出选中的名称；暂不支持 `pub import` 或通配导入。
- CLI 的入口仍是入口文件的 `main`，无需 `pub`。`pub` 控制源码模块间访问，
  不改变 VM 对入口源码函数的既有导出约定；依赖函数与方法不会成为 VM/AOT 的公开调用入口。
- 缺失文件、非法路径和完整依赖环在发布模块前报错，依赖深度最多 128 层。
  编译与 JIT/解释器运行时诊断定位真实文件；VM 错误保留源码快照，重载及销毁 VM 不影响旧任务的诊断。
  解释器还提供逐帧调用轨迹。独立 AOT 可执行文件仍输出错误及字节范围，暂不嵌入源码或新增原生调用栈。

嵌入 VM 通过显式 `ModuleSources` 提供源码，加载时不隐式访问文件系统：

```rust
use joky::{ModuleSources, vm::VmEngine};

let mut modules = ModuleSources::new();
modules.insert("app/math", "pub fn add(a: Int32, b: Int32) -> Int32 { a + b }")?;
let mut vm = VmEngine::new();
vm.load_source_with_modules(
    "import app/math.{add} fn answer() -> Int32 { add(20, 22) }",
    &modules,
)?;
assert_eq!(vm.call_int32_0("answer")?, 42);
```

`insert_file` 可传入带诊断文件名的 `SourceFile`；替换输入只影响后续加载。
`VmEngine::type_registry()` 提供包含宿主声明的只读环境，
`TypeRegistry::resolve_with_modules` 解析显式源码集；
`TypeRegistry::resolve_file` 是主动文件 I/O 入口，可供 CLI 或嵌入方显式调用。
`VmEngine::load_module` 和 `AotCompiler::compile_module` 接收该解析结果，不重新读取文件。
原来的 `load_source` 保持单源码入口；加载、解析或编译失败均保留旧 VM 模块。

## 模块常量

模块顶层可声明标量、字符串及其元组、结构体、枚举、FixedArray 与 Array 常量，与关联常量共用同一套求值规则；`pub const` 对其他模块公开，
默认模块私有。`const` 计入声明边界，`import` 仍须位于所有声明之前：

```joky
const MAX_ENTITIES: UInt32 = 4096
const DOUBLE: Float64 = float64(MAX_ENTITIES) * 2.0
pub const DEFAULT_SPEED: Float64 = 120.0
pub const SERVER_NAME: String = "Joky"
struct Limits { connections: UInt32, timeout_ms: UInt32 }
const DEFAULT_LIMITS: Limits = Limits { connections: MAX_ENTITIES, timeout_ms: 5000 }
const TIMEOUT: UInt32 = DEFAULT_LIMITS.timeout_ms
const FLAGS: (Bool, UInt8) = (true, 7)
```

含字符串的聚合每次读取都构造独立拥有值；关联常量遵循相同规则：

```joky
struct Config { name: String, address: (String, UInt32) }
const DEFAULT: Config = Config { name: "Joky", address: ("localhost", 8080) }
impl Config {
    const LOCAL: Self = Config { name: "Local", .. DEFAULT }
}
const HOST: String = Config.LOCAL.address.0

fn main() {
    let first = DEFAULT
    let second = Config.LOCAL
    assert(first.name == "Joky", "module constant")
    assert(second.name == "Local", "associated constant")
    assert(HOST == "localhost", "nested projection")
}
```

枚举常量支持普通构造器解析和泛型推导，包括标准库的 Option 与 Result：

```joky
enum Mode { Offline, Online((String, UInt32)) }
impl Mode {
    const DEFAULT: Self = Self.Online(("localhost", 8080))
}
const DEFAULT_MODE: Option<Mode> = Some(Mode.DEFAULT)
const FAILURE: Result<Int32, String> = Err("unavailable")
```

固定数组的长度来自类型注解，每次读取生成独立存储：

```joky
import joky/fixed_array.{type FixedArray}

const PORTS: FixedArray<UInt16, 2> = [8080, 8443]
struct Defaults {}
impl Defaults {
    const LABELS: FixedArray<String, 2> = ["main", "admin"]
    const ALL_PORTS: FixedArray<UInt16, 3> = [.. PORTS, 9000]
    const PRIMARY: UInt16 = PORTS[0]
}

fn main() {
    var ports = PORTS
    ports[0] = 80
    assert(PORTS[0] == 8080, "independent constant storage")
    assert(
        Defaults.ALL_PORTS[2] == 9000 && Defaults.PRIMARY == 8080,
        "constant indexing and spread"
    )
    let [primary, admin] = Defaults.LABELS
    assert(primary == "main" && admin == "admin", "constant labels")
}
```

Array 常量支持相同的递归组合，按值展开时可以移动 String 等拥有元素；读取后的局部数组可正常修改与追加：

```joky
import joky/array.{type Array}

const NAMES: Array<String> = ["main", "admin"]
struct Defaults {}
impl Defaults {
    const ALL_NAMES: Array<String> = [.. NAMES, "metrics"]
    const PORTS: Array<UInt16> = [8080, 8443]
    const PRIMARY: UInt16 = Self.PORTS[0]
}

fn main() {
    var names = Defaults.ALL_NAMES
    names[0] = "local"
    names.push("debug")
    assert(names.len() == 4, "local array")
    assert(Defaults.ALL_NAMES[0] == "main", "independent constant storage")
    assert(Defaults.PRIMARY == 8080, "constant indexing")
}
```

跨模块公开与读取：

`app/config.jk`：

```joky
pub const LIMIT: Int32 = 100
const SECRET: Int32 = 7
pub fn reveal() -> Int32 { LIMIT + SECRET }
```

`main.jk`：

```joky
import app/config.{LIMIT}
const SCALED: Int32 = LIMIT * 2
fn main() -> Int32 { SCALED + config.LIMIT + config.reveal() }
```

- 类型支持八种整数、`Float32` / `Float64`、Rune、Bool、Unit、String，以及解析到这些类型的透明别名。
  元组、结构体、枚举、FixedArray 与 Array 常量可以递归包含前述类型（含 String）及彼此；空结构体、Unit 字段、无载荷变体及空数组可用。
  类型必须完全具体，所有枚举变体的载荷都须满足常量类型限制，即使当前未选择该变体。
  暂不接受 List、Map、Set、Shared 等其他拥有类型，以及引用、Ptr 或函数值；空数组也不能绕过元素类型限制。
  注解在声明模块的类型作用域解析。
- 表达式白名单与关联常量一致：标量与字符串字面量、Unit 值 `()`、数组字面量、元组 / 结构体 / 枚举构造、结构体更新、
  字段读取、可见的模块常量与关联常量、整数和浮点内建转换、标量的一元及二元运算；
  每表达式 256 个语法节点、依赖链 32 层，模块常量与关联常量共用依赖图并检测环。
  枚举可用限定、裸名、导入重命名构造器和显式类型实参，遵循普通歧义、可见性及载荷检查；
  无载荷变体不带括号。普通函数 / 方法调用和 `match` 等控制流仍不能用于初始化式。
  Array 与 FixedArray 字面量支持 `[]`、嵌套字面量及多段 `..values` 展开；空数组须有具体元素类型上下文。
  Array 目标可按值展开 Array，移动 String 等拥有元素；展开 FixedArray 或数组借用时元素须为 Copy。
  FixedArray 目标须有具体元素类型与长度上下文，展开源须是具体长度的 FixedArray 或其合法借用，
  元素须为 Copy，展开后总长度必须匹配目标类型；不能展开拥有元素，即使数组为空。
  使用 `..VALUES` 即可展开常量；直接 `&VALUES` 仍不支持，常量名不会因此成为局部绑定或静态借用。
  `values[index]` 按 UInt64 常量表达式求下标，支持嵌套下标和元素字段读取；越界在编译期报错，包含空数组和零大小元素。
  按值读取元素也要求 Copy，不能用下标隐式复制 String；可按普通借用规则读取拥有元素中的 Copy 字段。
  切片、repeat/from_fn 和普通函数调用仍不支持；没有类型上下文的 `[1, 2]` 是 Array，不能作为固定数组展开源。
  每个初始化式最多执行 1,048,576 条内部指令，约束展开循环的编译期工作量；源码控制流仍不开放。
  单个初始化式中，所有常量引用展开的 Array 元素组件合计最多 65536，即使随后用投影或下标丢弃元素，也计入输入限额。
- 聚合常量类型最多嵌套 32 层；单个值展开后最多 4096 个组件，同次编译的聚合常量合计最多
  65536 个组件。每个元组、结构体、枚举、FixedArray、Array、标量、String 和 Unit 都计一个组件，空结构体也计数；
  数组每个元素均按完整类型展开计数，Array 按实际元素递归计算，零大小元素也计数，空数组本身计一个组件。
  枚举计入所有变体的载荷布局，包含未激活载荷；按声明计数，
  引用其他常量时计入完整展开结果。修改读取后的局部值不会改变常量。
  公开常量可携带私有字段并整体读取，但显式读取字段、构造或更新结构体仍遵循字段可见性规则。
- String 初始化式支持普通、原始或多行字符串字面量、可见的模块或关联字符串常量引用，以及聚合字段投影；
  不支持插值、拼接、转换、函数调用或控制流。单个常量结果的所有 String 字段合计最多 1 MiB，
  按解码后的 UTF-8 字节计算，重复字段分别计数，枚举仅计当前变体的实际字符串；一次编译中入口与所有导入模块的结果合计最多 16 MiB，
  每个声明（包括引用别名）计一次。单个初始化表达式的字符串字面量与每次常量引用所展开的文本
  合计最多 16 MiB，即使随后投影丢弃字符串字段也计入，用于限制编译期工作量。
- 定义模块内裸名可前向引用；消费者通过 `alias.NAME`、完整路径或选择导入（含重命名）读取，
  绑定保持声明身份。私有常量不进入导出，跨模块限定读取未命中时报
  `Undeclared constant`。公开常量可依赖私有常量，只导出计算后的值。
- 同一值作用域内常量与函数、裸枚举构造器及导入名冲突报 `duplicate_definition`；
  局部绑定可遮蔽裸常量，遮蔽模块别名后限定名按字段访问解析，不回退模块查找。
- 常量在编译期按对应类型的普通规则求值（整数环绕、除零和非法移位为编译错误、浮点按 IEEE 折叠），
  未使用的声明同样检查；标量与 Copy 聚合读取内联为类型确定的立即值，String 字段按普通字面量生成，
  不产生模块初始化函数或运行时全局拥有值。
- String、Array 及包含它们的聚合常量保存编译期数据，每次读取为每个 String / Array 字段生成独立拥有值，
  分配计入执行任务的预算，分配失败定位到读取位置；部分构造失败时已分配字段也会清理。
  常量名可重复使用；得到的局部 String、Array 或包含它们的聚合仍是非 Copy 的拥有值，
  遵循普通移动、借用、解构和清理规则，不能借此返回指向临时值的引用。空字符串也遵循现有字面量规则。
  需要避免重复分配时，在任务内读取一次并借用该值，或显式构造 `Shared<T>`。
- 枚举读取保留变体标签，只为激活载荷中的 String / Array 生成拥有值；未激活的拥有槽保持为空。
  Copy / 移动能力仍由整个枚举类型决定，例如 `Option<String>` 的 `None` 也按拥有值移动。
  读取后可以使用普通共享、独占或消费式匹配，丢弃和取消遵循普通枚举的清理规则。
- FixedArray 及包含它的聚合每次读取生成独立的预算内存储，Copy 元素可复制，拥有元素仍按值移动。
  数组存储和清理登记也占用任务预算，包括不含字符串或零长度的数组；分配失败返回资源限制错误。
  常量名本身不是可写的局部绑定；可以先赋给 `var` 再修改，不影响后续常量读取。
- Array 常量每次读取也分配独立缓冲区，递归构造其中的拥有元素，分配和清理登记计入读取任务的预算。
  即使元素为 Copy 或数组为空，得到的 Array 仍按拥有值移动；可修改或追加到局部数组，不影响后续读取。

## 类型别名

`type Name = Target` 在模块顶层声明透明别名，可以与函数声明交错，尾随分号可选：

```joky
type Count = Total
type Total = Int32

fn add(a: Count, b: Count) -> Total {
    let result: Total = a + b
    result
}
```

别名可前向引用其他别名，最终目标必须是支持的基础类型、共享/独占引用、模块内记录、枚举、Copy 或拥有型元组或已注册的
宿主 opaque 类型，例如 `type Function = vm.Function`。别名不创建新类型、构造函数或运行时值，
`Count` 和 `Int32` 完全等价；不同 opaque 类型的身份仍然不同。
参数、返回值、局部注解、CLI 入口及 extern 签名均按展开后的类型检查，挂起约定不受影响。

别名名是单个标识符，与函数及局部变量使用独立命名空间；同一模块中别名名不能重复，
也不能覆盖基础类型、记录、枚举或已注册的同名 opaque 类型。所有别名都会检查，包括未使用的声明；
未知目标和循环引用报错，循环错误指出引用链及闭合环的位置。
当前不支持局部类型声明、限定别名声明名或独立的 newtype 声明；`struct` 可以表达名义包装类型。

别名在声明模块中解析；`pub type` 可通过模块限定名或 `import path.{type Name as Alias}` 导入。
别名不进入宿主注册器；成功重载可重新定义别名，失败加载保留旧模块。
旧挂起任务继续使用编译时的类型和代码。Rust `function_signature` 返回展开后的签名，
注册宿主函数时仍使用实际基础或 opaque 类型。完整示例见 [aliases.jk](../examples/aliases.jk)。

### 泛型类型别名

```joky
type PairOf<T> = (T, T)
type MaybePair<T> = Option<Pair<T>>
struct Pair<T> { left: T, right: T }

fn first<T>(values: PairOf<T>) -> T {
    let (a, b) = values
    a
}
```

- 类型参数只在该别名目标内有效，遮蔽同名模块类型，不泄漏到后续声明。最多 64 个参数，
  允许尾随逗号，不接受空列表、重复参数、`_` 或 trait 约束。
- 每次引用都必须给出完整类型实参，如 `PairOf<Int64>`；别名可以嵌套应用，也可用于函数、
  记录字段、枚举载荷、元组和显式泛型调用实参。函数推导按展开后的结构进行。
- 实参遵循统一的值及局部借用规则，包括 String、共享引用和独占引用；别名透明展开，不改变复制、移动和存储限制。
  即使 `type Ignore<T> = Int32` 不使用 T，`Ignore<vm.Function>` 也会报错。
  固定目标仍可为 String 或已注册的 opaque 类型；限制针对类型实参。
- 别名完全透明：`PairOf<Int32>` 与 `(Int32, Int32)` 相同，不增加名义身份、构造函数或成员命名空间。
  `MaybePair<Int64>` 的值仍用 `Some(Pair { ... })` 构造；别名不能用于声明 impl。
  泛型函数中只出现在被擦除位置的参数无法由值推导，需要显式提供。
- 公开模板随导入绑定保留定义作用域及原有名义类型身份；导入重命名、消费者的同名声明均不改变目标。
  未使用的模板也检查目标和环。经实参形成的依赖环保守拒绝，包括经未用于目标的参数形成的环。
- 规范化阶段缓存最多 256 个不同别名应用（包括刚性参数应用），重复应用复用结果；该预算与函数、
  记录及枚举实例分别计算。目标沿用 65,536 标量槽、256 层布局上限，共享零大小类型图不会指数展开。
  别名在 IR / ABI 检查前擦除，三后端同步与 CPS 沿用目标类型的布局和挂起行为。

完整示例见 [generic_aliases.jk](../examples/generic_aliases.jk)。

## 记录

`struct` 在模块顶层声明名义记录，允许与别名、函数交错以及前向类型引用：

```joky
struct Point { x: Int32, y: Int32 }
type Position = Point

fn translate(p: Position, dx: Int32) -> Point {
    Point { x: p.x + dx, y: p.y }
}

fn example() -> Int32 {
    var p = Point { x: 1, y: 2 }
    let saved = p
    p.x = 10
    saved.x  // 1: copying a record preserves its value.
}
```

- Copy 字段类型支持八种定宽整数、Float32 / Float64、Rune、Bool、Unit、Ptr、共享引用、嵌套记录、有限枚举及 Copy 元组，允许空记录 `struct Empty {}`。
  仅含这些 Copy 字段的记录按值复制，空记录仍保留名义类型身份，不等于 Unit。
  另支持[拥有记录与 Copy 元数据](#拥有记录与-copy-元数据)，此类记录非 Copy，可跨挂起保留。
  String 作为拥有叶参与聚合布局和清理；宿主 opaque 字段仍不接受。
- 圆括号外，记录构造名称与开头的 `{` 须在同一行；字段内容允许跨行。
- 相邻字段声明及相邻构造项之间必须有 `,`，或源码在两项之间存在真实换行；关闭 `}` 前无需分隔，
  允许尾随逗号。缺失分隔在同一行时报错，`;` 不是字段分隔符。
  构造必须提供全部字段，不能重复、缺失或使用未知字段，不提供隐式默认值。
  支持同名字段简写：`User { name, age, nickname }` 等价于
  `User { name: name, age: age, nickname: nickname }`，可与显式初始化混用，如 `User { name, age: 18, nickname }`。
  简写按当前位置的普通名称查找解析右侧值，Copy 值复制、拥有值移动，字段可见性和类型检查不变。
  初始化按源码书写顺序求值，布局按声明顺序；Unit、空记录的初始化副作用也会执行。
- 字段访问支持 `p.x`、`shape.point.x`、`translate(p, 1).x` 和 `(Point { x: 1, y: 2 }).x`。
  `var` 根绑定允许字段赋值、嵌套字段赋值以及整个记录的替换；`let` 和未标记 `var` 的按值参数不可修改。
  读取可变值时保留快照，后续初始化项或参数中的修改不影响已经求出的值。
- 不同声明的记录不能互换，即使名字或布局相同。重新加载源码创建新身份，
  原任务继续持有旧代码和类型。透明别名可用于注解，但构造仍使用原始记录名。
- 同步和 `@suspends` 函数都可传递和返回 Copy 记录；分支、提前返回及 join 参数遵循同样规则。
  `extern fn`、宿主注册和公开标量调用入口不接受记录签名，CLI main 仍限 Unit / Int32。
- 所有声明均检查，包括未使用的声明。直接或经别名形成的纯记录无限内联布局会报
  `recursive_record`；含枚举的环报 `recursive_type`，纯别名环仍报 `cyclic_type_alias`。当前每个记录最多展开为 65,536
  个标量槽，嵌套最多 256 层，超过限制报 `resource_limit`。
- 记录解构见下一节；字段没有隐式默认值。整体相等比较通过手写或派生 Eq 实现；拥有字段自动清理，
  分别见 [Key 协议](#key-协议)与 [自动清理与显式生命周期](#自动清理与显式生命周期)。方法通过独立的 `impl` 声明。

解析只依赖 token：名称之后的 `{}`、以 `字段名:` 开始的花括号，
以及首个字段名后接逗号、换行或 `}` 的花括号解析为构造。
若意在先读变量再求独立块，应明确分隔，如 `value; { name }` 或将 `{` 放到下一行。
`if` / `while` 条件及 `match` 被匹配表达式中未被括号、实参列表或内层块包住的构造受限，避免吞掉条件后的块；
使用 `if (Point { x: 1, y: 2 }).x > 0 { ... }` 明确边界。
`.` 字段访问优先于一元及二元运算；模块限定调用仍有效，局部值遮蔽模块名前缀时按该值的方法解析，
找不到方法即报错，不回退为模块调用。完整示例见 [records.jk](../examples/records.jk)。

### 显式复制与 Clone 派生

`joky/clone.Clone` 定义 `fn clone(&self) @noescape -> Self`，默认 prelude 导入该 trait；
关闭 prelude 时显式导入 `joky/clone.{type Clone}`。整数、浮点、Bool、Rune、Unit 和 String 已实现 Clone，
`Array<T>` 在 T: Clone 时支持 `.clone()`，也可显式调用 `array.clone(&values)`。
Array 逐元素复制，副本与原值独立，长度相同，不承诺保留原容量；失败时清理已复制元素。
`values.contains(&value)` 要求 T: Eq，按元素顺序
借用比较，不消费数组或查询值，空数组返回 false。

`#derive(Clone)` 支持命名字段 struct 和 enum，生成受检 Clone 实现：记录逐字段复制，
枚举只复制当前变体的载荷，原值保持可用。私有字段在定义模块内处理；同名普通 clone 方法
不替代字段的 Clone trait 实现。泛型约束按字段／载荷推导，未使用参数不额外要求 Clone。
可与 Eq／Hash 及 struct 的 ToJson／FromJson 派生组合。字段或载荷须满足 Clone；没有实现的资源、
函数、引用、元组等不会被隐式按位复制。const 泛型派生暂不支持；手写与派生的同一 trait
实现按重叠规则拒绝。完整行为示例见 [service_ergonomics.jk](../tests/fixtures/service_ergonomics.jk)。

### 记录解构

`let` / `var` 和 match 载荷支持名义记录模式；字段按名字匹配，顺序可与声明不同：

```joky
struct Point { x: Int32, y: Int32 }
struct Segment { start: Point, end: Point }

fn norms(p: Point, s: Segment) -> Int32 {
    let Point { x, y } = p                 // 全部字段绑定
    let Point { x: left, .. } = p          // 重命名并忽略其余
    let Segment { start: Point { x: sx, .. }, end: _ } = s   // 嵌套
    x + y + left + sx
}
```

- `field` 是 `field: field` 的简写；`field: pattern` 重命名或递归匹配。
  `..` 忽略所有未列字段，最多一次且必须位于末位，其后允许尾随逗号；
  不写 `..` 必须列全字段。字段分隔沿用构造的逗号或换行规则。
  `Type {}` 只匹配空记录；模式不可包含默认值、范围或表达式。
- 不存在的字段、重复字段、重复绑定名及错配的名义类型均为编译错误。
  头部支持模块限定名、透明别名和泛型实例：无显式参数时从右侧名义类型推导，
  显式写法沿用 `Pair::<Int32> { ... }` 风格。整个模式可在右花括号后加类型注解，
  如 `let Point { x, y }: Point = point`。
- 右侧只求值一次；全部绑定在整个解构成功后才进入作用域，右侧不能引用新名字。
  `let` 产生不可变绑定，`var` 每个叶子获得独立可变存储；不在同一模式内混用单字段 mut 标记。
- Copy 记录复制字段，原值仍可用；拥有记录整体被消费，拥有字段转移到新绑定，
  Copy 字段产生快照，之后原记录不可再读或修改。忽略的拥有字段在解构结束时
  按记录自身的析构顺序清理（与该记录直接离开作用域一致），先于下一用户表达式。
- `let User { name, score } = &user` 沿用共享借用 match：Copy 字段绑定为值快照，
  拥有字段绑定为 `&Field` 视图，嵌套继续投影；原记录保持完整，不因 `_` / `..` 清理。
  视图存续期间，原记录的替换、移动和字段写入按既有借用冲突规则拒绝。
  `&mut` 解构、独占借用模式和借用元组解构仍拒绝。
- Copy 与拥有记录的消费式解构、共享借用解构均可用于同步与挂起函数（含 CPS 恢复）。
  借用解构与普通字段投影使用同一套实际挂起边界检查：Copy 快照和满足跨挂起资格的视图可以保留，
  仅适用于局部同步片段的借用及其拥有者须在挂起前结束；固定数组的共享借用解构也遵循此规则。
  消费式解构时，拥有字段转移到独立清理项，忽略字段在解构结束时释放；解释器时间片、取消、失败和 VM 销毁均保持恰好一次清理。
- 显式列出的字段（包括 `field: _`）必须可见；`..` 可省略不可见字段，但不能绑定或借用它们。
  无 `..` 且存在不可见字段时拒绝解构，诊断不泄露私有字段名单。
  模块限定名、透明别名、泛型实例和公开泛型函数的定义作用域遵循同一可见性规则。
- match 载荷中的记录模式（如 `Circle(Point { x, y }) => ...`）复用既有覆盖检查；
  记录模式本身不可失败，载荷分支可带守卫；顶层记录 match 与记录字段中的字面量模式仍不开放。

完整示例见 [record_patterns.jk](../examples/record_patterns.jk)。

### 泛型记录

记录可声明 Copy 或拥有型记录实参的类型参数，构造使用字段推导、上下文注解或显式 `::<...>`：

```joky
struct Pair<T> { left: T, right: T }
struct Marker<T> {}
fn first<T>(p: Pair<T>) -> T { p.left }
fn make<T>(value: T) -> Pair<T> { Pair { left: value, right: value } }
fn example() -> Int64 {
    let inferred = Pair { left: 4294967295, right: int64(7) }
    let annotated: Pair<Int64> = Pair { left: 4294967295, right: 0 }
    let explicit = Pair::<Int64> { left: 42, right: 0 }
    let phantom: Marker<Bool> = Marker {}
    first(inferred)
}
```

- `struct Pair<T, U>` 的参数具有声明局部身份，最多 64 个，不能重复或使用 `_`。
  参数可实例化为支持的值或局部借用；字段按替换后的具体类型检查成员资格。即使参数未出现在字段中，也不接受 opaque 类型。
- 类型位置写 `Pair<Int64>`，构造位置写 `Pair { ... }` 或 `Pair::<Int64> { ... }`。
  支持嵌套应用及模块限定构造，如 `model.Pair::<Int64> { ... }`。非泛型透明别名可指向具体实例，但不新增构造器。
- 推导先收集已知字段类型，再为仍未确定的整数字面量默认 Int32；声明顺序不改变初始化的源码求值顺序。
  返回类型、绑定注解、调用形参、外层字段和载荷的预期类型可以向内传递。
  `var` 字段赋值、整个记录替换、分支及 match 沿用普通记录的类型与快照规则。
- 未出现在字段中的 phantom 参数需要注解或显式实参；不会按后续语句反向推断已经完成的绑定。
  不同实例（包括零字段实例）按声明身份及全部类型实参区分；跨模块重命名导入保留身份，重新解析 / 重载产生新身份。
- 泛型函数可以构造、传递、返回 `Pair<T>` 并读写其已声明字段；模板即使未调用也接受刚性检查。
  `T` 本身不获得字段或整数运算能力；通用方法使用 `impl<T> Pair<T>`，也可用 `impl Pair<Int64>` 定义具体实例成员，不支持省略参数的 `impl Pair`。
- 记录实例在类型规范化与 IR 规划阶段分别缓存，每阶段最多 512 个（含导入模板的刚性实例）；仍限 65,536 标量槽和 256 层嵌套。
  phantom 参数也计入嵌套深度；未经过引用的声明依赖环保守拒绝；共享引用允许有限布局的递归对象类型。
  JIT、解释器和 AOT 共用实例布局，同步 / CPS 调用、Pending、失败、取消和重载沿用现有聚合值协议，宿主 ABI 不接收记录。

完整可运行示例见 [generic_records.jk](../examples/generic_records.jk)。

## 枚举与模式匹配

`enum` 声明模块内名义值类型，每个变体有零个或一个载荷；多个数据通过记录或元组组合：

```joky
struct Point { x: Int32, y: Int32 }
enum Lookup { Missing, Found(Point) }
type LookupResult = Lookup

fn value(result: LookupResult) -> Int32 {
    match result {
        Lookup.Missing => 0
        Found(point) => point.x + point.y
    }
}
fn answer() -> Int32 { value(Lookup.Found(Point { x: 19, y: 23 })) }
```

- 本地枚举构造可使用声明名：无载荷为 `Lookup.Missing`，有载荷为 `Lookup.Found(value)`；
  裸成员名在本地候选唯一时也可使用，入口文件与依赖模块规则相同。
  导入的枚举可用模块或类型导入别名限定，也可用显式导入 / prelude 提供的裸构造器。
  不接受无载荷构造器的 `Missing()` 或透明类型别名构造；`Done(Unit)` 仍须显式传入 Unit 值，如 `Done(())`；`Ok(())` 同理，不提供 `Ok()` 零参简写。
  Copy 载荷支持八种整数、Float32 / Float64 / Rune / Bool / Unit / Ptr / 共享引用 / Copy 记录 / 有限嵌套枚举 / Copy 元组。
  载荷也可为 Array 或拥有型记录、枚举；此时整个枚举非 Copy，按值构造、绑定、传参、返回及赋值均转移所有权。
  同一拥有型枚举的其他载荷可以是拥有者、Copy 数据或受检共享借用，例如 `Result<&String, String>`。
  这类枚举仍按拥有值移动，但借用载荷不取得被引用对象的所有权；`?`、按值匹配和嵌套包装保留引用来源。
  对稳定存储的共享借用可随枚举跨普通挂起调用，被引用对象必须保持有效且不能在借用期间移动或修改。
  此类含引用的拥有型枚举不能存入 Array／Map 等拥有容器或跨 worker 转移；独占引用载荷仍不开放。
  记录、枚举和元组可以相互组合，但不允许无限内联循环，String 使用拥有载荷规则；opaque 载荷仍不支持。
- 枚举至少一个变体，名称不能重复，`_` 保留给通配模式。相邻变体之间必须有 `,`，
  或源码在两项之间存在真实换行；载荷类型和单个模式绑定允许尾随逗号。类型声明支持前向引用及透明别名。
  不同用户声明或不同次解析产生不同类型身份，即使名字、变体及布局相同；标准库身份按编译环境共享。
- 分支以 `pattern => expression` 或 `pattern if condition => expression` 书写，不带前导 `|`。相邻分支用逗号或真实换行分隔，
  块分支也需要分隔；允许尾逗号，不允许空分支。同一分支可使用[备选模式](#备选模式)。
- `match value { pattern => expression ... }` 是表达式，被匹配值只求值一次，本节描述枚举值或枚举引用 `&Enum` / `&mut Enum`；
  数组、切片及标量字面量匹配见[序列与字面量模式](#序列与字面量模式)。
  模式支持 `Variant`、`Enum.Variant`、`Variant(binding)`、`Variant(_)` 和整个分支的 `_`。
  有载荷模式可递归写元组及嵌套构造，例如 `Some((left, right))`、`Some(None)`、
  `Some(Some(value))`；元组形状和元素数量必须与载荷类型一致。模式中的导入名称按声明身份检查；
  载荷位置的裸标识符按首字符区分。Unicode 大写字母开头的名称匹配无载荷变体，例如 `Some(Red)`；拼成 `Some(Rde)` 时，若找不到该变体会报 `invalid_pattern`。
  其他裸名称（除 `_`）绑定当前载荷。即使枚举新增同名变体或导入同名构造器，`Some(x)` 仍绑定 `x`。
  匹配小写或无大小写的无载荷变体可写 `Some(Color.red)` 或 `Some(Color.青)`。顶层裸变体和带参数的构造器模式沿用原规则。
  有限定模式可使用声明名或导入别名，载荷模式必须匹配声明的有无。
  例如本地 `Choice.None` 遮蔽 prelude 的裸 `None`；匹配标准 Option 时可写 `Option.None` 明确身份。
  载荷绑定不可变，分支及被匹配表达式中的局部声明不会泄漏；按值或共享匹配的 Copy 绑定是独立快照。
- 必须穷尽所有变体，否则报 `non_exhaustive_match` 并列出缺失项；`_` 覆盖剩余变体。
  重复变体、完整覆盖后或 `_` 后继续写分支均报 `unreachable_code`。
  未知变体、错误限定名及模式载荷数量错误报 `invalid_pattern`。
- 所有正常完成的分支必须同型，也可返回 Unit、记录或枚举。`return` / `break` / `continue`
  等无正常值的路径不参与类型合并；不隐式贯穿，不根据常量被匹配值省略其他分支的静态检查。
  分支体是一个表达式，多步操作用块或分号序列；`;` 仍是可选的连接运算符，
  `A => first(); value, B => fallback` 合法，分支末尾的分号将其正常值变为 Unit；分号后的换行结束该分支，
  跨行的多步分支应使用块或括号序列。
- 构造载荷、被匹配表达式和选中分支均可在 `@suspends` 内挂起；恢复不重放此前副作用。
  同步/CPS 参数、返回值、递归和 join 参数支持枚举；取消、失败及重载继续遵循原任务生命周期。
  extern、宿主注册及公开标量调用入口不接受枚举签名，CLI main 仍限 Unit / Int32。
- 扁平枚举的大小为 `1 + sum(payload slots)`，含一个 Int32 标签，各变体有独立载荷区。扁平布局最多 65,536 个标量槽。
  对完全由普通标量、元组、非泛型记录及枚举组成的无引用 Copy 枚举，如果扁平宽度超限，编译器让各变体共用一块载荷区。
  例如每层四个变体都包裹同一种子类型，以 Int32 为叶子时，八层值只占 36 字节。同步函数可以构造、匹配、复制和按值传递这些值。
  紧凑布局及其包装最多容纳 65,536 个活动工作单元，最多占 64 MiB。挂起函数的参数和返回值、宿主接口及持久实例不接收这种表示。
  泛型枚举实例沿用扁平宽度检查，拥有型和引用载荷也沿用原有限制。所有布局仍限 256 层。
  含枚举的内联循环报 `recursive_type`，纯记录环和纯别名环分别报 `recursive_record` / `cyclic_type_alias`。

`enum` / `match` 现在是保留字；局部值遮蔽枚举构造名前缀时按局部值处理。
枚举声明同时提供类型名和构造器命名空间，例如 `Option`、`Option.Some`、`Option.None`。
`type Option` 的选择性导入也能使用限定构造器；外部枚举的裸构造器必须单独导入或由 prelude 提供。
同一模块内不同枚举可声明同名成员，`First.Empty` 与 `Second.Empty` 按各自类型解析；
本地裸构造器只有唯一候选时才可用于表达式。同名候选不会按声明顺序或表达式的预期类型自动选择。
本地构造器遮蔽 prelude 的同名构造器，与显式导入、模块别名或同级函数/常量重名仍报错。
`module.Empty` 若对应多个公开枚举，也报告歧义，应改写为 `module.First.Empty`；
`import module.{Empty}`（包括重命名）会在导入处报告歧义，可改为 `import module.{type First}`。
公开导出只考虑公开枚举，私有枚举的同名成员不会使外部导出产生歧义。
`match` 的无限定成员模式仍可根据被匹配枚举确定含义，包括嵌套载荷模式；
显式限定或导入重命名的模式继续校验枚举身份。同一枚举内部的重复成员仍报错。
支持嵌套的序列、整数、Bool、Rune 和 String 字面量模式，以及 `pattern if condition => body` 守卫；不支持浮点字面量模式；同一名义类型且所有变体均无载荷的枚举支持 `==`／`!=`，
带载荷枚举和枚举排序比较仍拒绝。模式递归深度与类型布局同样限制为 256 层。
拥有型 enum 的按值 `match` 消费整个值，将当前变体的载荷转交给模式绑定；`Variant(_)` 和 `_` 清理未绑定的拥有载荷。
分支退出、提前返回和失败均保持恰好一次清理，仅当前标签对应的载荷释放拥有值；未激活的拥有者槽为空。
这些规则适用于任意用户枚举，与 Option / Result 的名称无关。示例见 [owning_enums.jk](../examples/owning_enums.jk)。
示例见 [enums.jk](../examples/enums.jk)。

字符串模式按 UTF-8 内容精确比较，不做 Unicode 规范化，可用于 `String`、`&String`、
`&mut String` 及枚举、元组、序列中的 String 元素。普通、原始和多行字符串字面量
遵循相同规则；包含插值表达式的字符串不能作为模式。有限字符串分支不能穷尽 String，
应保留 `_` 或其他无条件覆盖。相同解码内容的字面量视为同一模式。

```joky
fn command(verb: &String, argument: &String) -> Int32 {
    match verb {
        "join" if !argument.is_empty() => 1,
        "say" if !argument.is_empty() => 2,
        _ => 0
    }
}
```

守卫只在该分支模式匹配后执行，结果必须为 Bool；false 继续尝试后续分支。
守卫可以读取模式绑定：Copy 载荷为值快照，拥有载荷为共享引用，序列剩余部分为共享切片。
即使被匹配值是独占引用，守卫也只获得共享视图，不能通过这些绑定移动或修改原载荷。
条件为 true 后，分支体才按普通 match 规则取得拥有载荷或可变引用。
守卫内临时值在条件求值后清理；守卫声明的局部名不进入分支体。
守卫可修改未被借用的外部变量，并可在 `@suspends` 函数中挂起，恢复不重放模式或已完成的副作用。
带守卫的分支不计入穷尽覆盖，也不会使后续相同模式不可达，即使守卫写作 `true`；
已被前面的无守卫分支完整覆盖的模式仍报不可达。

共享借用匹配可写 `match &value`，也可直接匹配已有的 `&Enum` 参数或 `Array.borrow_ref` 返回值。
它沿用上述递归模式与穷尽检查，适用于任意用户枚举及 Option / Result：

```joky
import joky/io.{println}

let zipped = Some((resource(20), resource(22)))
match &zipped {
    Some((left, right)) => println(left.id + right.id)
    None => println(0)
}
let moved = zipped
```

- 模式绑定的类型由对应子载荷决定：拥有者 `T` 绑定为 `&T`，Copy 数据绑定为复制值。
  因此整个拥有型元组/嵌套枚举绑定为共享引用，继续展开模式则逐个决定各绑定类型。
- 匹配只读取原存储，不移动载荷或转移清理责任；`_` 不触发清理，原枚举按原作用域规则清理。
  活跃的资源引用依赖整个原枚举；来自数组的引用继续依赖整个原数组。
  引用最后使用前拒绝冲突的修改、移动或释放，最后使用后可再次修改或消费原值。
- 共享资源引用可以在同步 helper 间传递和返回，不能从局部或按值拥有者逃逸，
  不能存入聚合、arena 或传给宿主，也不能通过共享引用移动资源或取得独占权限。
  已有独占引用也可显式 `&*p` 后使用上述共享匹配规则。
- 无引用局部值和拥有型资源的共享借用，以及符合 arena 存储规则的 Copy 枚举共享引用，
  可在 `@suspends` 中匹配并跨挂起保留，恢复后不重复执行分支副作用。
  从共享匹配中返回按值 `T` 的泛型 helper 必须声明 `T: Copy`。

完整示例见 [borrowed_matches.jk](../examples/borrowed_matches.jk)。

独占借用匹配可写 `match &mut value`，也可直接匹配已有的 `&mut Enum`。
每个绑定均为对应载荷的 `&mut T`，包含 Copy 标量、记录、元组及拥有者：

```joky
var value = Some((resource(1), 0))
match &mut value {
    Some((item, count)) => {
        item.id = 42
        item.values.push(42);
        *count = item.id
    }
    None => ()
}
```

- 标量引用通过 `*p / *p = next` 访问，记录字段与方法沿用自动解引用。
  绑定名称本身不可重新赋值；修改的是原存储，后续匹配可观察更新。
- 递归模式中不同元组成员可同时独占借用；编译器验证它们来自不重叠的载荷路径。
  原枚举及来源数组仍受借用约束，不能借此替换父值、切换其变体或修改其他数组索引。
  匹配会重借用已有独占引用，载荷引用最后使用后可继续使用原引用。
- Copy 载荷即使取成 `&mut Int32` 等普通引用，仍保留拥有型来源的存储依赖；
  同步 helper 返回、`&*p` 和分支合并均不会丢失该依赖，不能存入任务期对象或引用数组。
- 借用不移动资源或改变清理责任，更新后的资源在正常退出、失败及取消时仍恰好清理一次。
  `*p = next` 可替换 Copy 或拥有型数据并清理旧值；`mem.replace` 可在独占借用结束后替换拥有者并返回旧值。
- 语言仍不支持多层引用，因此独占模式不能绑定本身为引用的载荷；可忽略它或改用共享匹配。
  泛型实例在特化后检查此限制。无引用局部值、拥有对象及投影出的 Copy 字段、容器元素和 Slice
  均可在保持原存储存活且无冲突时跨挂起。arena 中的 Copy 枚举也可独占匹配并跨挂起恢复。

完整示例见 [mutable_borrows.jk](../examples/mutable_borrows.jk)。

### 泛型枚举

枚举可声明 Copy 或拥有型类型实参的类型参数，用 `Option<Int32>` 等类型应用指定实例。Option / Result
是普通枚举名，没有特殊运行时表示；`joky/option` 和 `joky/result` 提供标准声明，
默认 prelude 已引入这两个类型及其构造器，以下示例可直接使用：

```joky
fn unwrap_or<T>(value: Option<T>, fallback: T) -> T {
    match value {
        None => fallback
        Some(value) => value
    }
}

fn example() -> Int32 {
    let present = Option.Some(42)
    let absent: Option<Int32> = Option.None
    let explicit = Option.None::<Int32>
    let nested: Option<Option<Int32>> = Option.Some(present)
    unwrap_or(unwrap_or(nested, absent), unwrap_or(explicit, 0))
}
```

- 类型应用支持嵌套、元组及别名：`Option<(Int64, Bool)>`、`Result<Option<Int32>, Bool>`、
  `type MaybeInt = Option<Int32>` 均可用。`>>` 在类型列表中按两个闭合符解析；表达式中的右移不变。
  类型参数列表非空、逗号分隔、允许尾随逗号，最多 64 个参数；参数只属于当前声明。
- 构造可使用 `Enum.Variant`、导入别名或已导入的裸构造器；载荷变体须带恰好一个参数，空变体没有括号。
  显式实例写 `Option.Some::<Int64>(42)`、`Option.None::<Int64>` 或 `Result.Ok::<Int32, Bool>(42)`；
  也可把类型实参绑定到命名空间：`Option::<Int32>.Some(42)`、`Option::<Int32>.None`；
  两处不能重复提供。不接受省略 `::` 的 `Option<Int32>.Some` 或部分 `_` 推导。
- 从载荷已有类型和预期枚举类型推导，未约束整数字面量默认 Int32。注解、普通函数参数、返回值、
  字段及聚合成员可以提供上下文；例如 `let n: Option<Int64> = Option.Some(4294967295)` 合法。
  `Option.None` 单独使用时无从确定 T，`Result.Ok(42)` 也无法确定 E，均要求注解或显式类型实参。
  分支可共享可推导的枚举结果类型，`if flag { Option.None } else { Option.Some(42) }` 得到 Option<Int32>。
- 泛型函数可接受 / 返回 `Option<T>`、匹配并传递其 T 载荷；实例化替换嵌套类型及具体布局。
  函数实参的其他约束也可定型构造，例如 `unwrap_or(Option.None, 42)`。泛型函数调用也可从明确的外层期望类型推导返回值中的类型参数；
  复杂局部推导或未出现于载荷中的参数仍需显式指定。
- 实例身份为枚举声明身份与全部类型实参：`Option<Int32>` 不等于 `Option<Bool>`，
  即使参数未用于载荷也保持区别；透明别名不创造新身份，重载后的用户同名声明具有新身份。
  已绑定的枚举值不会因上下文改变实例，也没有隐式整数转换。
- 声明时检查所有变体，包括未实例化的模板；类型实参可为值或局部借用，具体载荷另按支持的 Copy、共享借用或拥有者规则检查。String 按拥有者处理，opaque 和独占引用载荷不接受。
  每个实例按特化后的实际载荷决定 Copy / 移动规则，元组载荷也遵循同一规则。
  递归值可以通过拥有容器的间接存储形成有限布局，例如 `enum Tree { Nil, Items(Array<Tree>) }`，
  也支持 Map、透明别名、容器包装、记录/枚举互递归与有限泛型实例图。
  类型依赖按字段及载荷的实际存储路径检查，遇到内部 Buffer 控制块便结束内联布局展开。
  `enum Bad { Next(Bad) }`、经 Option/元组/记录/别名形成的无限内联布局仍报递归类型错误；
  每轮改变实参而产生无限实例的泛型递归受实例数与类型深度限额约束，不会无限展开。
  未存储的 phantom 实参仍参与依赖、身份、类型有效性及深度检查，不能隐藏声明或别名循环。
- 编译期间缓存实例，规范化和 IR 规划各自最多 512 个不同枚举实例（含刚性参数实例）；
  函数实例限额独立计算。布局最多 65,536 标量槽，类型嵌套最多 256 层，未用于载荷的类型实参也计入嵌套深度。
  共享类型图的比较、替换及身份检查避免重复展开。
- 枚举实例沿用标签加独立载荷区的内部布局，支持三后端同步 / CPS、值快照、Pending、取消和旧任务保活。
  没有新增运行时泛型值、extern 聚合 ABI 或公开聚合调用入口。

方法可使用[泛型固有 impl](#泛型固有-impl)；静态 trait 已实现，泛型记录见[泛型记录](#泛型记录)。
完整可运行示例见 [generic_enums.jk](../examples/generic_enums.jk)。

递归拥有值仍按移动规则使用：Array/Map 可借用子树、替换和移出子树；存活的内部借用会阻止
移动、替换或扩容所属容器。拥有树可跨普通 CPS 挂起，取消与失败均释放完整初始化前缀。
清理按迭代遍历释放子缓冲区，不因树深度增长原生调用栈，也不需要分配清理工作栈；
其状态计入缓冲区控制块预算；释放不调用用户 Joky 代码。
实际行为及拒绝边界见 [JSON1a 递归拥有树探针](../tests/fixtures/json_recursive_owners.jk)。


## 元组与解构绑定

元组是按元素类型、数量和位置确定的结构类型，不需要具名声明：

```joky
type Inspection = (Int32, Bool)
fn inspect(n: Int32) -> Inspection { (n, n > 0) }

fn answer() -> Int32 {
    let (value, positive) = inspect(42)
    var (x, y) = (1, 2)
    x = x + 10
    if positive { value + x + y } else { 0 }
}
```

- `(value)` / `(Type)` 仍然是分组；`(value,)` / `(Type,)` 才是单元素元组。
  多元素以逗号分隔，可尾随逗号；换行不能替代逗号。`()` 是 Unit 值，不引入独立的空元组类型；`((),)` 是单元素的 `(Unit,)` 元组。
- 元素支持 Int32 / Int64 / UInt32 / UInt64 / Bool / Unit / Ptr、Copy 聚合和拥有型数组、记录、枚举、元组，
  不接受宿主 opaque 元素。支持透明别名、任意有限嵌套、记录字段和枚举的单个载荷。
  `(Int32, Bool)` 与同结构别名等价，与 `(Bool, Int32)`、`(Int32,)` 不同；
  元组中的名义类型仍按原身份比较，重载产生的新记录或枚举不会因外层元组而变得兼容。
- 全部元素为 Copy 时，元组为 Copy；包含拥有者时，整个元组按值移动。构造、传参、返回、赋值
  都转移所有权，移动后不能再次使用原值。局部元组可组合独立、无引用存储内容的拥有值，
  以及普通 Copy 数据、共享引用和含共享借用的 Copy 聚合；元素顺序、数量与嵌套不改变组合资格。
  例如 `(&value, owned)`、`(owned, &value)` 和 `(owned, &value, other_owned)` 遵循同一规则，
  共享迭代器的后继状态与拥有型元素也使用此规则。借用来源必须独立于同次移动的拥有者，
  不能通过 `(&owned, owned)` 创建自引用值。记录与元组使用同一成员资格检查。
  含借用的拥有型元组保留所有借用的来源和生命周期约束；每个共享借用均满足
  [跨挂起借用](#跨挂起借用)规则时，可跨普通挂起保存、传参和返回，例如 `(String, &String)`。
  借用闭包或指向含引用容器的借用仍须在挂起前结束；含借用的拥有型元组不能存入 Array、arena 或作为拥有值跨任务传递。
  解构消费整个元组，将每个名称对应的拥有型子树转移到独立绑定；忽略项在解构结束时清理。
  成员记录及嵌套拥有者按元素声明顺序清理。
  引用不允许从借用元组中解构出拥有者。无引用拥有型元组及其完整对象视图支持挂起调用，
  仍须满足[拥有值借用](#跨挂起借用)规则；可作为引用自由的 Array 元素。
  消费式解构后的独立拥有绑定可以分别参与并行可变借用，包括函数或 Result 返回的元组。
  解构前必须结束源的活跃借用；同一拥有者的别名冲突、视图逃逸及容器内容引用的约束保持有效。
- `let (x, y) = pair` / `var (x, y) = pair` 只接受不可失败的模式：名称、`_`、元组及嵌套组合。
  `let (x, (_, y)) = value` 合法，形状及元素数量必须一致；整个模式可有类型注解，
  如 `let (x, flag): (Int32, Bool) = inspect(42)`。不支持每个叶子单独写注解或 rest 模式。
- 初始化器从左到右且只求值一次，成功完成后才引入全部名称；模式内名称不能重复，`_` 可重复。
  可以遮蔽外层名称，例如 `let (x, y) = (y, x)` 的右侧读取原有绑定。
  `let` 叶子不可修改，`var` 的每个名称获得独立可变存储，修改它不影响初始化器或其他副本。
  绑定仍只属于当前块；解构不会产生变量之间的引用关系。
- `_` 在 let / var 中表示丢弃，不创建可读或可赋值的变量。`let _ = effect()` 和
  `let (_, _) = value` 仍执行初始化器的全部副作用、失败和挂起；被丢弃项仍做类型检查。
  迁移旧的 `let _ = ...` 后读取 `_` 的写法时，需要为该绑定改一个实际名称。
- 元组元素是表达式，支持分号序列，例如 `(first(); 1, 2)` 有两个元素。
  不同表达式之间须用分号或换行分隔；圆括号外，被调用表达式与 `(` 必须在同一行，换行后的 `(value)` 是下一表达式。
  若返回元组前一项以名称结束，写 `let (x, flag) = pair; (x + 1, flag)`，
  或用 `return (x + 1, flag)` 明确边界，不把分号规定为通用终止符。
- Copy 元组支持同步/CPS 参数、返回值、if/match 合并、递归及 join 参数，挂起恢复不重放前面的元素。
  拥有型元组支持同步调用和分支合并，并在返回、失败或取消时清理剩余成员。
  `(Unit, Empty)` 这类零存储元组仍有结构类型，构造和调用的副作用不会被省略。
  元组沿用聚合值的 65,536 标量槽、256 层布局上限；类型/绑定模式语法嵌套也有限额。
  经过元组的循环依赖继续按参与声明报别名环、记录环或枚举环错误。
- 用从零开始的十进制成员索引访问元素，如 `pair.0`、`nested.1.0`、`record.pair.0`；
  `nested.1.0` 是连续两次访问，不是浮点字面量。索引不接受进制前缀、下划线或负号，越界在编译时报错。
  临时元组也可读取成员，如 `make_pair().0`；成员支持赋值、复合赋值和 `&pair.0` / `&mut pair.0`，
  引用上的成员访问沿用记录字段的自动解引用、可变性和借用冲突检查。
  拥有型元素沿用字段移动、替换及借用规则：不能通过借用移出拥有者。
  移出成员后，原聚合尚未完整初始化时不能再次使用；需要分别使用剩余元素时用消费式解构。
  不提供动态索引、解构赋值、参数模式或整体比较；match 的枚举载荷可使用嵌套元组模式。
  extern、宿主注册和公开标量入口暂不接受元组，CLI main 仍限 Unit / Int32。

完整示例见 [tuples.jk](../examples/tuples.jk) 和 [owning_tuples.jk](../examples/owning_tuples.jk)。

## 加法协议 `joky/ops.Add`

整数与浮点的 `+` 保持原有内建语义。其他类型的 `+` 静态选择标准库 Add trait 的实现：

```joky
import joky/ops.{type Add}
struct Count { value: Int32 }
impl Add for Count {
    fn add(self, other: Count) -> Count { Count { value: self.value + other.value } }
}
fn sum<T: Add>(left: T, right: T) -> T { left + right }
fn main() { assert_eq(sum(Count { value: 20 }, Count { value: 22 }).value, 42) }
```

首版签名为 `fn add(self, other: Self) -> Self`：两侧与结果同型，按值消费非 Copy 操作数；
左右操作数从左到右各求值一次，右侧可挂起，失败或取消沿用普通函数调用的清理规则。
Add 本身同步；拥有值相加后不能继续使用已移动的操作数。标准库为八种整数和两种浮点提供 Add，
因此数值也能传入 `T: Add` 泛型函数；整数仍按位宽环绕，浮点仍遵循 IEEE 语义。

协议按标准 trait 身份识别：用户自定义同名 Add、同名固有 `add` 方法不会改变 `+`；
导入别名不改变身份。定义实现的模块导入 Add 即可，使用该类型的模块无需再次导入 Add，
关闭 prelude 时规则相同。显式调用 `Add.add(left, right)` 同样可用。
不引入隐式类型转换、自动借用、异型 RHS、独立 Output 类型或动态运算符派发；
`+=` 等复合赋值仍限于原有数值类型。`#every(1s + 250ms)` 仍不合法，可写 `#every(1.25s)`。

## 字符串字面量

双引号字符串支持 UTF-8 文本，以及 `\n`、`\r`、`\t`、`\0`、`\"`、`\\` 六种简单转义，
另支持 Unicode 转义 `\u{H...}`：花括号内为 1–6 个十六进制数字，允许前导零，
不允许空内容或分隔符；数值必须为 `0..0x10FFFF` 中排除 `0xD800..0xDFFF` 的 Unicode 标量。
例如 `"\u{4E2D}\u{1F642}"` 与 `"中🙂"` 内容相同；`\u{0}` 同样允许内部 NUL。
花括号默认触发 `{expr}` 插值，`{{` / `}}` 输出字面花括号；转义只解码一次，`"\\n"` 的内容是反斜杠和字母 n。
`\0` 表示文本中的 NUL 字节，String 按字节长度传递，NUL 不截断后续内容。
普通单行字符串中的未知转义、裸 LF / CR、反斜杠续行和未闭合字符串均为解析错误，
定位使用原始源码字节范围。`r` 前缀与三引号是可组合的两个维度，四种写法都产生 String：

| 写法 | 解码转义 | 插值 | 文本跨行 |
| --- | --- | --- | --- |
| `"..."` | 是 | 是 | 否 |
| `r"..."`、`r#"..."#` | 否 | 否 | 否 |
| `"""..."""` | 是 | 是 | 是 |
| `r"""..."""`、`r#"""..."""#` | 否 | 否 | 是 |

原始字符串中反斜杠与花括号都是普通字符，`r"\d+"` 保留反斜杠，`r"{value}"` 不插值。
内容需要双引号时，在 `r` 后添加 N 个 `#`，结束引号后跟相同数量的 `#`；
例如 `r#"{"k": "v"}"#`、`r##"ends with "#"##`。单个双引号定界的原始字符串仍不能跨行。
`r` 仅在紧跟零个或多个 `#` 再跟双引号时是前缀，其余情况仍可用作标识符。

三引号字符串的开定界符后同一行只能有空格或 tab，随后必须换行；内容从下一行开始。
结束定界符前的同一行也只能有空格或 tab，这段前导空白是去缩进基准。
每个非空白内容行必须具有逐字符相同的前缀，去掉该前缀后保留额外缩进；
tab 不展开成空格，前缀不匹配时报错。纯空白行输出为空行。
开定界符后的换行、结束定界符前的换行不计入内容；要保留末尾换行，在结束定界符前再空一行。
源码中的 CRLF 与 CR 统一为 LF；`\n`、`\r` 等转义生成的字符不作为去缩进的物理行边界。

```joky
let sql = """
    SELECT *
      FROM users
    """
// Equivalent to "SELECT *\n  FROM users".
let id = 7
let rendered = """
    id = {id}\tok
    """
// Equivalent to "id = 7\tok".
let pattern = r"""
    path ~ '\d+' {id}
    """
// Backslashes and braces remain literal; indentation is still stripped.
```

`r"""` 同样去缩进并归一化物理换行，只关闭转义和插值；它也支持 `#` 定界符，
例如用 `r#"""` 与 `"""#` 包围含有 `"""` 的内容。三引号普通字符串保留全部现有转义，
包括 NUL 与 Unicode 标量转义，且支持完整插值表达式；表达式内部的源码按普通代码解析，
其中的换行、注释和嵌套字符串不参与外层文本去缩进。结束定界符之后可继续普通表达式语法。
这些写法沿用相同的 String 所有权与三后端语义；文本拼接仍使用 `concat` 等接口，尚无字符串 `+`。

字符字面量使用单引号，必须恰好包含一个 Unicode 标量；支持与字符串相同的简单转义和
`\u{H...}` Unicode 转义。例如 `'a'`、`'中'`、`'\n'` 和 `'\u{1F642}'`。
字符值的类型是 `Rune`，对象布局为 4 字节，支持同型 `==` / `!=`，以及 Array/Slice、聚合、泛型和语言 CPS 参数/结果。
`Rune.from_u32(value)` 返回 `Option<Rune>`，代理项或超过 `0x10FFFF` 时返回 None；
`to_u32()` 显式取得 UInt32 数值。整数不能隐式定型为 Rune，也没有 wrapping `rune()` 构造。
Rune 不支持整数算术、位运算或排序比较；非法字符转义在词法阶段拒绝。
Rune 尚不支持直接宿主注册、extern 或 C 字段/借用 ABI；宿主应传 UInt32，再由语言受检转换。

字节字面量写作 `b'0'`，类型固定为 `UInt8`。可直接写一个 ASCII 字符，或使用
`\n`、`\r`、`\t`、`\0`、`\'`、`\"`、`\\` 等转义。
`\xNN` 恰好接受两位十六进制数字，可表示 `b'\x00'` 到 `b'\xff'` 的任意字节。
在模式中，字节字面量可用于 `UInt8` 的单值或范围匹配，例如 `b'0' ..= b'9'`。

## 可变变量与循环

`let` 声明不可重新赋值的绑定，`var` 声明可重新赋值的绑定；两者都必须初始化，
支持类型推导或显式注解。赋值不能改变绑定的类型；函数参数默认不可重新赋值，可用 `var name: Type` 显式声明为可变绑定。

```joky
fn sum(n: Int32) -> Int32 {
    var i: Int32 = 0
    var total = 0
    while i < n {
        total = total + i
        i = i + 1
    }
    total
}
```

`while` 每轮先求值 `Bool` 条件，为 false 时退出。循环体有独立块作用域，
可以修改外层 `var`，内部同名声明会遮蔽外层绑定。声明、赋值和 `while` 正常结束时的结果
都是 `Unit`；循环体正常结束时最后一个表达式的值会被丢弃。

运算符从高到低为一元 `-` / `!` / `~`、乘除与余数、加减、移位、`&`、`^`、`|`、比较、`&&`、`||`、`..` / `..=`、赋值、分号序列。
移位和二元位运算在各自优先级内左结合；位运算优先于比较，`flags & mask == 0` 表示 `(flags & mask) == 0`。
加减优先于移位，`1 << 2 + 1` 为 8，`1 << 1 << 2` 为 8。
一元运算右结合，四则运算同级左结合：`1 + 2 * 3` 为 7，`(1 + 2) * 3` 为 9。
`-` 接受四种有符号整数及 Float32 / Float64，`!` 只接受 Bool。整数加、减、乘和取负采用对应位宽环绕，
最小值再次取负仍为自身；字面量定型和边界规则见[整数类型与字面量](#整数类型与字面量)。

八种整数及 Float32 / Float64 支持 `==`、`!=`、`<`、`<=`、`>`、`>=`，结果均为 Bool；浮点 NaN 规则见[浮点类型与运算](#浮点类型与运算)。
两侧必须同型。Bool、Rune、Unit、String 及满足 Eq 的用户类型支持 `==` / `!=`，规则见 [Key 协议](#key-协议)。
有序比较运算符仍限数值类型；String 的字典序比较使用 `joky/ord.Ord.cmp`。
比较不可连续书写：`1 < 2 == true` 是语法错误，`(1 < 2) == true` 合法。
表达式和函数实参从左到右求值，后续赋值不会改变已经读取的值。

JIT、AOT 和解释器共享类型检查与控制流规划。有符号整数除法向零截断，`-2147483648 / -1`
返回 `-2147483648`。对于 `/`、`%`、`/=`、`%=`，如果整数除数是零字面量、值为零的整数常量，或只用这些常量做整数运算、转换即可得到零，编译器会在除数处报告 `Division by zero`。例如 `n / 0` 和 `n % (2 - 2)` 都无法通过 `joky check`。
所有整数类型支持 `%`，与 `*`、`/` 同级左结合。余数遵循向零截断除法，
非零余数与被除数同号：`-7 % 3 == -1`、`7 % -3 == 1`；有符号 `MIN % -1 == 0`。
除数来自函数参数等运行时值时，遇到零仍产生带源码范围的 `Division by zero` 任务失败，并停止后续求值。浮点不支持 `%`。
CLI 源码运行渲染出错表达式；构建的独立程序向 stderr 报告错误及源码字节范围，以状态 1 退出。
嵌入原生代码的错误协议见[架构说明](architecture.md#原生错误传播)。
`@suspends` 函数的循环条件及循环体都可以挂起，
恢复时继续当前调用，不重复执行此前的赋值或副作用；循环中的 `join` 每轮创建新的分支。
默认情况下循环本身不会自动挂起；Rust 嵌入接口可为解释器设置 `InterpreterLimits`，
启用指令总预算、异步执行时间片和帧数量限制，详见 [解释器文档](interpreter.md#resource-limits)。
支持 `+=`、`-=`、`*=`、`/=`、`%=`、`&=`、`|=`、`^=`、`<<=`、`>>=`，
优先级与 `=` 相同，右结合，结果为 Unit；仅接受原有数值类型，两侧类型和运算规则与对应内建二元运算一致。
目标可以是 `var`、其字段或可变引用指向的值。目标地址只求值一次，先快照旧值，再求右侧，
最后计算并写回；右侧挂起不会重算地址或旧值，计算失败不会写回。
例如 `var x = 10; x += { x = 100; 2 }` 最终为 12；右侧自身的副作用遵循既有借用规则，
不会因计算失败而回滚。浮点只支持四则复合赋值，逻辑运算没有复合赋值。

[examples/loops.jk](../examples/loops.jk) 计算 0 到 9 的和，输出 `45`：

```bash
cargo run -- run examples/loops.jk
cargo run -- run --interpreter examples/loops.jk
```

## 条件表达式与短路逻辑

表达式递归解析和表达式树各有 32 层深度上限。括号、元组、块、连续前缀运算或后缀访问超过上限时，
编译和格式化都会报告带源码位置的 `ResourceLimit`。同一优先级的算术、移位和位运算按从左到右的顺序
逐项求值，平铺的操作数数量不计作嵌套层数。普通 `else if` 条件依次检查，命中后跳过其余条件。

`if condition { ... } else { ... }` 是表达式，条件必须为 Bool，只求值一次，
仅执行选中的分支。正常结束的分支结果类型必须一致，包括 Unit、String 和同名宿主 opaque 类型；
提前跳转的分支不参与结果类型合并。支持 `else if`；省略 else 时结果为 Unit，
then 分支正常结束时也必须为 Unit，不能隐式丢弃其末值。

```joky
fn classify(value: Int32) -> Int32 {
    if value < 0 { -1 } else if value == 0 { 0 } else { 1 }
}

fn safe_divide(value: Int32, divisor: Int32) -> Int32 {
    if divisor != 0 && value / divisor > 0 { value / divisor } else { 0 }
}
```

`&&` 和 `||` 正常求值的操作数必须为 Bool，分别在左侧为 false 和 true 时跳过右侧。
右侧也可提前跳转，例如 `done || (return 0)`。
`&&` 高于 `||`，两者低于比较、高于赋值；如 `true || false && false` 为 true。
跳过的表达式不会产生副作用、失败或挂起，但所有分支仍接受名称、类型及 `@suspends` 检查。

分支各有独立块作用域；if / while 条件内的新声明仅在条件内有效。
短路右侧的新声明仅在该操作数内有效，不能泄漏到后续表达式；对已有外层 var 的赋值仍然生效。
圆括号与分号本身不创建作用域。条件、选中的分支及短路右侧都可挂起，
恢复时继续当前表达式，不重算条件或重放此前的副作用。

if 表达式可直接参与运算：`if true { 1 } else { 9 } + 2` 为 3。
else 可以换行，但不能用分号与 then 块分开。`||` 按最长匹配分词，用于逻辑或或无参数闭包。
完整可运行示例见 [examples/conditionals.jk](../examples/conditionals.jk)。

## 整数范围模式

`match`、`if let`、`while let`、`let ... else` 和 `is` 支持八种整数的范围模式：`a..b` 不包含 b，`a..=b` 包含 b。
整数字面量端点按被匹配的整数类型定型，可带直接负号。`UInt8` 范围也可使用字节字面量端点。
不允许隐式跨整数类型转换。

```joky
fn grade(score: Int32) -> Int32 {
    match score {
        0..60 => 0,
        60..=100 => 1,
        _ => -1
    }
}

fn band(value: UInt8) -> Int32 {
    match value { 0..128 => 0, 128..=255 => 1 }
}
```

模式中的空区间、逆序区间及越出输入类型范围的端点会在编译期报错。
部分重叠按源码顺序选择首个匹配分支；完全被先前分支（含多个分支的并集）覆盖的分支报不可达。
覆盖输入类型的全部取值时不需要 `_`，否则必须补齐剩余情况；上例 band 已覆盖全部 UInt8。
闭区间支持整数最大值，不对运行时终点做加一。

范围可出现在枚举载荷、元组和序列模式中，例如 `Some(60..=100)`、`(true, 0..128)`、
`[0..=3, ..]`；元组也可直接作为最外层 match 模式。原有拥有值、共享/可变借用和挂起规则保持一致，
匹配只读取判别值，选中分支后才移动或绑定载荷。范围模式直接生成比较，不创建 Range 或调用 Step。

端点暂不支持变量、命名常量（包括 `UInt8.MAX`）、函数调用、算术表达式或省略端点。
Rune、Bool、浮点与字符串不支持范围模式；Rune/Bool 的普通字面量模式仍可用。
match 范围分支可带守卫。可失败的 `let` 绑定需要 `else`，`for` 仍使用不可失败的模式。
可运行示例见 [range_patterns.jk](../examples/range_patterns.jk)。

## 序列与字面量模式

`match`、`if let`、`while let` 和 `let ... else` 接受数组/切片的序列模式，并复用枚举的求值一次、
分支作用域、分支结果同型及穷尽检查。元素模式可嵌套枚举、元组、记录、序列和标量字面量。
整数按被匹配的整数类型检查范围；Bool 和 Rune 按各自类型匹配，String 按 UTF-8 内容匹配，均不调用用户相等协议。

| 模式 | 长度与绑定 |
| --- | --- |
| `[]` / `[x]` / `[x, y]` | 恰好 0 / 1 / 2 项 |
| `[head, ..]` | 至少 1 项，忽略余下部分 |
| `[head, ..tail]` | 至少 1 项，绑定余段 |
| `[first, ..middle, last]` | 至少 2 项，绑定中间余段 |
| `[..]` | 任意长度 |

每个序列最多一个 `..`，可以位于开头、中间或结尾；`.._` 等同于 `..`。
名称绑定不能重复，包括余段名。没有 `..` 时严格匹配长度，不能隐式忽略多余元素。

```joky
import joky/array.{type Array}
import joky/slice

fn inspect(values: &Array<Int32>) -> Int32 {
    match values {
        [] => 0
        [0, ..] => 100
        [only] => only
        [first, ..middle, last] => first + last + int32(slice.len(middle))
    }
}
```

共享匹配 `match &values` 的 Copy 元素绑定为独立快照，拥有元素绑定为 `&T`；
命名余段始终为 `&Slice<T>`，不复制元素。独占匹配 `match &mut values` 的元素绑定为
`&mut T`，余段为 `&mut Slice<T>`，同一模式的不同元素及余段可同时使用；含引用元素不能
再绑定为独占元素引用。来源数组和外层拥有者仍受约束，视图存活期间不能扩容、移动、
覆盖或借用整个数组进行冲突访问。无引用元素与 Slice 的引用可跨挂起，仍不能逃逸原存储的生命周期。

按值匹配 Copy 元素的 FixedArray 复制值，原值仍可用；拥有元素数组则消费原值并移动绑定。命名余段为 `FixedArray<T, N-K>`，K 是前后缀项数，
当前要求具体长度，类型中的 `N-K` 由编译器计算，不开放源码常量算术。
按值匹配 Array 消费整个数组，元素绑定取得所有权，命名余段是保序的 `Array<T>`，可继续移动
或跨挂起持有。忽略的拥有元素在匹配作用域清理。所有长度、字面量和嵌套标签检查通过以后
才开始移出元素；失败分支不会破坏后续分支看到的值。当前消费前缀使用保序移除，未承诺常数时间。

固定长度的 `[a, b]` 可穷尽 `FixedArray<T, 2>`；不可能的长度直接报 `invalid_pattern`。
动态长度的 `[]` 与 `[head, ..]` 合起来穷尽；`[]` 与 `[0, ..]` 则不穷尽。
元素值和枚举载荷也递归参与覆盖判断，重复或被前面分支覆盖的模式报 `unreachable_code`。
分析按有限长度类别及实际测试位置进行，保留编译工作量限额，不按大数组全部元素展开。
尚未实例化的固长 N 不支持带前后缀的模式；可使用不约束长度的 `[..]` 或共享/独占的全长余段。

`let` / `var` 还支持具体 FixedArray 的不可失败解构及共享解构，例如
`let [a, b]: FixedArray<Int32, 2> = [20, 22]`。按值余段是独立固长数组，共享余段是切片。
动态数组的序列解构使用 `match`、`if let` 或 `let ... else`。
行为覆盖见 [array_patterns.jk](../tests/fixtures/array_patterns.jk)，失败清理见
[array_patterns_cleanup.jk](../tests/fixtures/array_patterns_cleanup.jk)。

## 备选模式

`match` 分支可在顶层用 `|` 连接多个模式。比如 `4 | 6 | 9 | 11 => 30`、
`"quit" | "exit" => Stop` 或 `Ready | Done(_) => true`。整数范围也可以与字面量混用。
各备选模式必须绑定同一组名字。每个名字的类型和绑定方式必须一致，绑定位置可以不同。

```joky
enum Event { Added(Int32), Updated(Int32), Removed }

fn id(event: Event) -> Int32 {
    match event {
        Added(id) | Updated(id) => id,
        Removed => 0
    }
}
```

备选模式从左到右尝试，首个命中的模式提供共用守卫和分支体的绑定。守卫最多执行一次，返回 false 时继续下一分支。
守卫按共享借用规则预览绑定，各备选模式在守卫中的绑定也必须一致。借用检查会将各备选模式的可能来源纳入冲突判断。
无守卫分支的备选模式共同计入穷尽检查。被前面的无守卫分支或同一分支内的更早模式完整覆盖的备选会报不可达。
`=>` 后的 `|` 仍按表达式语法解析，例如 `1 | 2 => a | b`。

## 条件模式与模式循环

`if let Pattern = value { ... }` 与 `while let Pattern = value { ... }` 复用 `match` 的
模式：限定或未限定变体、`_`、嵌套变体、元组和序列，以及整数、Bool、Rune、String 字面量。
枚举载荷也支持记录解构；顶层普通变量绑定和记录模式尚不支持。

```joky
fn fallback(value: Option<Int32>) -> Int32 {
    if let Some(n) = value { n } else { 42 }
}
fn drain(values: &mut Array<Int32>) {
    while let Some(n) = values.pop() {
        println(n)
    }
}
```

`if let` 的右侧只求值一次，成功后绑定仅在 then 块中有效。支持 `else`、`else if`
和 `else if let`；分支结果规则与 `if` 一致，没有 else 时成功块必须返回 Unit 或提前跳转。
失败不会创建载荷绑定。所有分支仍接受名称、类型和挂起检查，包括不可达的 else 分支。

`while let` 每轮重新求值右侧并匹配，失败退出，成功绑定只在本轮循环体中有效。
循环结果为 Unit，正常完成的循环体结果被丢弃；`continue` 清理本轮绑定后重新求值，
`break` 清理后退出，`return` 沿用函数退出规则。右侧与成功块均可挂起，恢复时不会重放
已执行的求值、匹配或副作用。

所有权与借用规则沿用 `match`：按值匹配移动拥有者，失败的模式及未使用载荷仍会清理；
匹配 `&value` / `&mut value` 保留原拥有者，Copy 载荷按值读取，非 Copy 载荷绑定为对应引用。

### 条件链

`if`、`else if` 和 `while` 的条件可用 `&&` 串联任意顺序的 `let Pattern = value` 和 Bool 测试。
每项从左到右求值一次，首个匹配失败或为 false 的条件会跳过后续项。成功绑定只在后续条件和成功分支内可见。

```joky
fn choose(input: Option<(Int32, Option<Int32>)>, enabled: Bool) -> Int32 {
    if enabled && let Some((low, next)) = input && let Some(high) = next && high > low {
        high
    } else {
        0
    }
}
```

链内的 `||` 表达式需要括号，例如 `if let Some(n) = value && (n == 1 || n == 2) { ... }`。
把逻辑表达式作为模式输入时也用括号，例如 `if let false = (ready && active) { ... }`。
失败时先清理本轮匹配产生的拥有值，再执行 `else` 或退出循环。条件允许按所在函数的规则挂起，恢复后继续当前条件。

### 布尔模式测试

`value is Pattern` 求值左侧一次，匹配成功时返回 `true`，否则返回 `false`。
模式沿用 `match`，支持字面量、范围、枚举载荷、元组、序列和 `|` 备选模式。
`is` 不引入绑定，可用 `_` 忽略载荷，例如 `value is Some(_)`。

```joky
fn accepted(score: Option<Int32>) -> Bool {
    score is Some(60 ..= 100)
}

fn separator(byte: UInt8) -> Bool {
    byte is b',' | b';'
}
```

`is` 与比较运算同级，高于 `&&` 和 `||`。`x is 1 | 2 && ready` 先测试两个备选模式，再按短路规则求值 `ready`。
与其他比较组合时需要括号，例如 `(x is 1) == ready`。`is` 在这个位置是运算符，仍可用作标识符。
按值测试会消费拥有值，并在返回布尔结果前清理。用 `&value is Pattern` 可以在测试后继续使用原值。

### 失败即退出的绑定

`let Pattern = value else { ... }` 只求值一次，使用与 `match` 相同的匹配和借用规则。
成功后，不可变绑定在当前作用域的后续代码中有效。`else` 块使用声明之前的作用域，
必须通过 `return`、循环中的 `break` 或 `continue`、`panic` 等方式退出，编译器会拒绝可能正常结束的失败块。
可以用 `let Pattern: Type = value else { ... }` 为初始化器提供类型。

```joky
fn value_or_zero(input: Option<Int32>) -> Int32 {
    let Some(value) = input else {
        return 0
    }
    value
}
```

按值匹配时，成功分支取得绑定的拥有载荷，其余载荷在执行后续代码前清理。失败时，
按值传入的匹配对象在进入 `else` 块前清理。初始化器和失败块都可按所在函数的规则挂起。

## for 循环与迭代器

`for pattern in input { body }` 支持标准库 `joky/iter.IntoIterator`、普通 Iterator
和下述 Array/Slice/Map 借用入口及游标。
右侧只求值一次，然后转换一次：拥有值移动，Copy 值按普通规则复制，迭代器保存在隐藏可变绑定中。
普通 Iterator 每轮同步调用 next，Some 的载荷绑定到 pattern，第一次 None 结束循环。

```joky
fn sum() -> Int32 {
    var total = 0
    for n in 0..10 { total += n }
    total
}
```

`joky/iter` 的普通 Iterator 接口使用 Joky 源码和静态分派：

| 接口 | 行为 |
| --- | --- |
| `Iterator` | 关联类型 Item；`fn next(&mut self) @noescape -> Option<Self.Item>` |
| `next<I: Iterator>(&mut I) @noescape -> Option<I.Item>` | 显式选择 Iterator.next，忽略同名固有方法 |
| `IntoIterator` | 关联类型 IntoIter: Iterator；`fn into_iter(self) -> Self.IntoIter` |
| `into_iter<I: IntoIterator>(I) -> I.IntoIter` | 显式选择 IntoIterator.into_iter，忽略同名固有方法 |
| `Range<T: Copy>` | Copy 的递增迭代器，字段私有；迭代要求 T 实现 Step |
| `Step` | `less(self, other: Self) -> Bool` 与 `successor(self) -> Option<Self>` |
| `range<T: Copy + Step>(start: T, end: T) -> Range<T>` | 半开区间，包含 start、不包含 end；start >= end 时为空 |
| `range_inclusive<T: Copy + Step>(start: T, end: T) -> Range<T>` | 闭区间，包含两个端点；start > end 时为空 |

自定义迭代器显式导入 `type Iterator` 并实现关联 Item 和 next。泛型函数必须声明
`I: Iterator`，可用 `I: Iterator<Item = Int32>` 限定元素类型；仅有同名 next 方法不足以参与 for。
生成调用固定标准协议身份，用户同名 Iterator、IntoIterator、next、into_iter、Option 或 Some 不改变循环语义。
语法所需标准库依赖自动装载，`--no-prelude` 下仍有效。

pattern 沿用 let 的不可失败模式，支持名字、`_`、元组、记录及已有的 FixedArray 解构，
不支持可失败枚举/字面量模式或自动过滤。绑定不可变且仅本轮有效，不同轮次可重复使用同名绑定。
循环结果为 Unit，正常完成的循环体末值丢弃；continue 清理本轮后再次 next，
break 退出最近的 while/for，return 退出函数，均遵守原有自动清理规则。
输入表达式在新循环开始之前求值，其中的 break/continue 仍指向外层循环。

Item 可以是受支持的普通值或拥有值；每项的移动、忽略、失败清理沿用 Option/match。
迭代器在结束或提前退出时清理；循环体可在挂起函数中挂起，恢复不会重新求值输入或重放 next。
迭代器、元素及引用仍须满足现有跨挂起存储资格，取消先清理子调用再清理本轮元素和迭代器。
普通拥有迭代器支持下述惰性组合器；借用游标组合器仍属于[后续工作](for-iterators.md)。

### 惰性组合器

`joky/iter` 提供模块函数；输入按值转换一次 IntoIterator，可用中间绑定或嵌套调用串联。
构造时不推进源、不执行回调，也不创建中间数组。适用于 Range、Array 消费迭代及自定义 Iterator。

| 函数 | 行为 |
| --- | --- |
| `take(input, count)` | count 为 UInt64，最多交付 count 项；零次不调用源 next |
| `skip(input, count)` | count 为 UInt64，首次推进时跳过前 count 项，随即清理被跳过的拥有值 |
| `enumerate(input)` | 交付 `(UInt64, Item)`，从 0 开始编号 |
| `chain(left, right)` | 交付左源的所有项，再交付右源的所有项；两源的 Item 必须相同 |
| `zip(left, right)` | 每轮先取左项再取右项，返回二元组；任一源结束即结束 |
| `map(input, transform)` | `FnMut(Item) -> T`，每取一项才调用转换；支持拥有型输入与输出 |
| `filter(input, predicate)` | `FnMut(&Item) -> Bool`，短暂借用当前项判断，接受时移动原项，拒绝时清理该项 |

返回的 Take、Skip、Enumerate、Chain、Zip、Map、Filter 都实现 Iterator，字段私有。组合器首次返回 None 后保持耗尽，
不再调用源或回调。zip 右源先结束时，本轮已经取得的左项会被清理；不保证左源零额外消费。
skip(0) 直接交付来源的首项，跳过数量达到或超过输入长度时返回空迭代。
提前 break、return、失败或丢弃组合器会清理剩余输入和回调环境。

enumerate 把编号作为元素的一部分交给后续组合器。`iter.enumerate(iter.skip(input, 1))` 从 0 开始编号，
`iter.skip(iter.enumerate(input), 1)` 则保留原有编号，首项编号为 1。最大编号 `UInt64.MAX` 可以正常交付。
此后若来源还有元素，报 `Iterator index overflow`。正常耗尽直接结束。

chain 构造时先转换左源，再转换右源，允许两侧的迭代器类型不同。左源首次返回 None 时，
同一次 next 立即推进右源。此后只推进右源，直到右源首次返回 None。chain 持有两侧的迭代状态，
状态随 chain 一起清理。`iter.chain(1..3, [3, 4])` 依次交付 1、2、3、4。

`iter.count(input) -> UInt64` 与 `iter.fold(input, initial, combine) -> A` 是立即执行的终结操作：
输入按值转换一次 IntoIterator，按顺序读取剩余元素，到第一个 None 停止并清理迭代状态。
count 消费并清理每项；fold 接受 `FnMut(A, Item) -> A`，逐次移动累积值和元素到回调，
支持拥有型元素、拥有型累积值与可变捕获。空输入分别返回 0 和原 initial，不调用 fold 回调。
两者不创建中间数组；count 超出 UInt64 范围按普通整数溢出报错，不回绕。

`iter.collect(input) -> Array<Item>` 按顺序把剩余元素移入数组，空输入返回空数组。
它支持拥有元素，按值转换一次 IntoIterator，到第一个 None 停止。失败或取消时自动清理
已经收集的元素、当前元素和剩余迭代状态。

```joky
import joky/iter
import joky/io.{println}

fn main() {
    let offset = 10
    let mapped = iter.map(0..10, move |value| { value + offset })
    let even = iter.filter(mapped, move |value| { *value % 2 == 0 })
    for index, value in iter.take(even, 3) {
        println("{index}: {value}")
    }
}
```

map/filter 的回调可以是同步函数指针或无借用捕获的 move 闭包，支持 FnMut 内部状态。
filter 的函数指针谓词须具有 `@noescape` 契约，例如 `fn even(x: &Int32) @noescape -> Bool`；
闭包按实际函数体检查，不允许保存当前项引用到更长生命周期的存储。
filter 的 Item 需可直接借用（无引用 Copy 数据或拥有值）；引用元素再取 `&&T` 尚不支持。
无引用 move 闭包组合器可在挂起函数中使用，循环体可挂起；组合器的完整存储仍须满足挂起资格。
闭包回调本身保持同步，借用捕获或挂起回调不能借组合器绕过限制。
take/skip/enumerate/zip 沿用输入的跨挂起资格。`&xs`、`&mut xs` 和 Map 的借用游标尚不接入这些组合器。
完整示例见 [iterator_adapters.jk](../examples/iterator_adapters.jk)。

### 范围表达式

`a..b` 等价于标准库 `range(a, b)`，`a..=b` 等价于 `range_inclusive(a, b)`。
表达式不需要导入，关闭 prelude 仍可用；直接调用函数则需要导入 `joky/iter`。
两个端点从左到右各求值一次，可挂起，也可将范围保存在变量中或作为参数、返回值。
同名用户函数不会改变范围表达式的含义。

```joky
import joky/iter.{type Range, range}

fn small_range() -> Range<UInt64> { 0..=uint64(3) }

fn range_sum() -> Int32 {
    var total = 0
    for n in 0..3 { total += n }       // 0, 1, 2
    for n in 0..=3 { total += n }      // 0, 1, 2, 3
    let saved = range::<Int32>(1, 4)
    for n in saved { total += n }
    total                             // 15
}
```

内置 Step 实现覆盖 Int8/16/32/64、UInt8/16/32/64。端点按普通泛型调用规则推导为同一类型：
无约束整数字面量默认 Int32，一个已定型端点能约束另一个字面量，已有不同整数类型不能隐式混用。
例如 `0..uint64(n)` 得到 `Range<UInt64>`；明确上下文也可写
`let r: Range<UInt64> = 0..3`，或显式调用 `range::<UInt64>(0, 3)`。
不从循环体或后续使用反推端点类型。旧类型标注 `Range` 应迁移为 `Range<Int32>`。

范围只递增；逆序范围为空，闭区间端点相等时产生一项。耗尽后 next 始终返回 None；
即使终点为整数最大值，闭区间也不会计算 end + 1 或环绕。
Range 是 Copy 值，按值传给 for 会复制当前迭代状态，不推进原变量。
自定义 Copy 类型可实现 Step：less 必须表示严格全序，successor 返回紧邻的后继，
在最大值返回 None，不得环绕或停留在原值。Bool、浮点、Rune 和 String 没有内置 Step。

范围运算优先级低于逻辑运算、高于赋值；`1 + 2..2 * 3` 表示 `(1 + 2)..(2 * 3)`。
不允许无括号连写 `a..b..c`。`..` / `..=` 必须连续；在以换行分隔语句的位置，
运算符前换行结束原表达式，运算符后可换行。数组展开 `[0, ..values]`、序列与记录 rest 模式仍沿用原规则。
数组展开只接受已有序列类型，`[..0..3]` 不会把范围自动收集成数组。
暂不支持省略端点、步长或倒序；索引中的范围见[范围切片语法](#范围切片语法)，
match 中的范围见[整数范围模式](#整数范围模式)。
可运行示例见 [examples/ranges.jk](../examples/ranges.jk)。

### 可选循环编号

`for index, pattern in input` 在元素绑定前增加从零开始的编号，不需要 enumerate。
顶层逗号分隔编号与元素模式，括号内的逗号仍表示元素解构：

```joky
fn numbered_sum() -> Int32 {
    var total = 0
    for index, value in [10, 20, 30] { total += int32(index) + value }
    total
}
```

编号只能是一个名称或 `_`。每一轮的编号都是不可变的 UInt64，可以直接用作数组下标
或传给 `get(index)`。与其他整数类型混算时需要显式转换，如上例的 `int32(index)`。
元素类型由迭代器决定。

每个循环各自计数；continue 仍计入已取出的元素，break/return 提前结束，挂起恢复不重计。
UInt64 的最大编号可以使用；若此后再成功取出一项，报 `For index overflow`，
正常耗尽则不报错。普通 `for pattern in input` 不增加计数器。

### Map 键值解构

借用 Map 可直接用二元模式获得键和值；增加编号只需在模式前加 `index,`：

```joky
import joky/map.{type Map}

fn numbered_scores() -> Int32 {
    var scores = Map.new::<Int32, Int32>()
    scores.insert(1, 10)
    scores.insert(2, 20)
    for index, (key, value) in &mut scores {
        *value += *key + int32(index)
    }
    var total = 0
    for (_, value) in &scores { total += *value }
    total
}
```

共享遍历绑定 `&K` 和 `&V`；可变遍历绑定 `&K` 和 `&mut V`，key 始终只读。
这两个引用可以同时使用，仍不能在引用存活时推进独占游标、修改容器结构或重复可变借用 value。
编号是本次遍历次序，不能用它推断 Map 的排序或作为稳定键。
直接使用上述 for 二元模式时，编译器从游标取得两列地址，不逐项分配 Entry 描述符；
带编号、共享与可变遍历均如此。循环体自身的分配不受此保证约束。
`let (key, value) = entry` 使用同样规则；Entry 解构目前只接受两个名称或 `_`，
不创建可存储的引用元组。显式 `entry_key` / `entry_value_mut` 保留原有的保守借用规则。

### 共享遍历组合器

Array 的 `values.iter_shared()` 返回
`array.SharedIter<T>`，保留原数组的共享借用，元素为 `&T`。
这是用于组合的同步值状态，与现有 `iter()` 的 advance/current 游标并存。

| 入口 | 行为 |
| --- | --- |
| `iter.take_shared(input, count)` | 最多取 count 项，零项不推进输入 |
| `iter.skip_shared(input, count)` | 首次推进时跳过前 count 项，保留共享借用和原元素 |
| `iter.enumerate_shared(input)` | 交付 `(UInt64, Item)`，按普通 enumerate 的编号规则推进 |
| `iter.chain_shared(left, right)` | 顺序交付两个来源的项；两侧的 Item 必须相同 |
| `iter.filter_shared(input, predicate)` | 按原顺序保留满足条件的共享元素；输入元素须为 `&T` |
| `iter.zip_shared(left, right)` | 返回两侧元素的元组，任一侧结束即永久耗尽；先推进左侧 |
| `iter.step_shared(input)` | 返回 `(后继状态, Option<元素>)`，用于显式推进和泛型 helper |
| `iter.count_shared(input) -> UInt64` | 立即遍历该共享状态副本并计数，不消费原容器 |
| `iter.fold_shared(input, initial, combine) -> A` | 按顺序累积共享元素；空输入返回原 initial |

```joky
import joky/array.{type Array}
import joky/iter

fn keep(value: &String) @noescape -> Bool { value != "" }
fn sample() -> UInt64 {
    let values = ["first", "", "last"]
    let selected = iter.filter_shared(values.iter_shared(), keep)
    for value in iter.take_shared(selected, 2) { assert(value != "", "selected") }
    values.len()
}
```

共享状态实现标准 `SharedIterator`：关联 Item，`step(self) -> (Self, Option<Self.Item>)`。
泛型入口写 `I: Copy + SharedIterator`；for 按标准身份调用 step 并保存后继状态，
同名用户函数或 trait 不改变协议。状态按值复制，每份状态独立推进；所有副本继续借用同一数组。
借用型元素不依赖游标存储，可跨后续 step 使用，但仍阻止原数组的修改、释放或移动。
拥有型元素可在来源释放后继续使用。
适配器第一次返回 None 后永久耗尽；提前退出只结束适配器借用，不消费原数组元素。
chain_shared 在左源首次返回 None 时立即推进右源。切换后，状态及其副本继续借用两个来源，
直到最后一次使用。借用检查也将交付的元素引用视为可能来自任一侧，使用这些引用时需保留两侧的共享借用。

filter_shared 接收 `fn(&T) @noescape -> Bool`，仅允许同步、不保存参数借用的函数值；
不支持捕获环境的闭包，也不直接筛选 zip 产生的引用元组。可先分别筛选再 zip。
共享组合器状态目前不能跨普通语言挂起、进入并发分支、容器、arena 或持久状态；
解释器时间片与取消仍正常清理拥有者。借用不能逃出原数组的作用域。

现有 Iterator/IntoIterator、take/filter/zip/map 以及独占 advance/current 协议保持原有行为。
不隐式把 `&Array` 变成 SharedIterator；用 iter_shared 明确选择共享组合。
通用扩展方法与 Slice 组合视图仍未开放。日常数组共享组合优先使用下一节的流水线方法；
底层函数与显式推进见进阶示例 [shared_iterator_protocol.jk](../examples/shared_iterator_protocol.jk)。

### 共享流水线方法

`iter.shared(&values)` 借用 Array，返回 SharedPipeline；支持跨行
`.filter(predicate).skip(count).enumerate().map(transform).take(count).chain(other).zip(pairs)` 方法链。它实现 SharedIterator，
可用于普通 for、编号循环和 `I: Copy + SharedIterator` 泛型入口。
包装类型使用现有泛型固有方法，没有新增关键字或通用扩展方法。

- filter 接受 `F: Copy + Fn(Item) @noescape -> Bool`，要求 Item 为 Copy；初始 Item 为 &T。
- map 接受 `F: Copy + Fn(Item) @noescape -> U`，U 必须是受支持的无引用值，例如标量、`String`、
  `Array` 或拥有记录。`iter.shared(&names).map(|name| { name.clone() })` 每次推进生成一个独立拥有的字符串。
  元素按值交给循环体或下一个组合器；游标副本各自推进、重新执行回调。
- 回调可以是同步 noescape 函数指针，或只读 Copy 借用闭包；闭包可直接捕获局部阈值、
  偏移量、字符串等，不需要手写参数类型或 noescape 注解。编译器检查回调不保留元素引用。
  修改捕获变量的 FnMut 闭包和拥有型 move 环境不满足此接口的 Copy + Fn 要求。
- 拥有型 map 输出可继续 map、skip、enumerate、take、chain、zip、count、fold 或 collect。
  zip 的两侧输出须能组成合法的元素元组。筛选原元素可在生成拥有值之前调用 filter。
- skip 跳过的是前一个组合器的输出项；chain 和 zip 接收另一个 SharedPipeline，chain 要求双方输出的 Item 类型相同。
- enumerate 将后续操作的 Item 变为 `(UInt64, Item)`。直接对共享数组编号时得到 `(UInt64, &T)`，引用沿用原元素的借用范围。
- `.count() -> UInt64` / `.fold(initial, combine) -> A` 立即遍历当前管线副本，到第一个 None 停止。
  fold 接受 `FnMut(A, Item) @noescape -> A`，A 必须不含引用，支持拥有型累积值与可变捕获；回调不能保存或返回参数中的借用。
  例如可复制文本内容至 StringBuilder，但不能把借用元素收集进结果。count 和 fold 都不消费原容器；
  空管线返回 0 或原 initial。底层对应 count_shared / fold_shared，累计项数为 UInt64。
- `.collect() -> Array<Item>` 按顺序收集当前流水线副本的无引用输出，到第一个 None 停止。
  空管线返回空数组。可以用 `iter.shared(&names).map(|name| { name.clone() }).collect()`
  得到独立拥有的字符串数组，原数组释放后结果仍然可用。底层对应 `iter.collect_shared(input)`。
- 构造与组合不执行回调，也不创建中间数组。每次推进才按方法顺序执行；
  第一次 None 后永久耗尽。take(0) 不推进输入，失败与提前退出沿普通清理路径处理。
- 状态可复制，但所有副本仍借用原容器；最后使用结束后才允许修改原容器。
  仍不允许将借用状态存入容器、arena 或持久状态。

完整捕获示例见 [captured_pipeline.jk](../examples/captured_pipeline.jk)：filter 捕获及格线，
map 捕获加分值，原数组仍可读取。捕获变量在所有流水线副本最后使用前不能修改或失效；
回调环境的复制也不会解除借用。

SharedSource 的 `get_shared(&self, index: UInt64) -> Option<&Self.Item>` 接入共享源；
Array 已实现该协议。返回引用须来自源对象，首个缺失项表示结束；实现不得依赖调用方的 prelude。
`SharedPipeline<I, T>` 的 I 满足 Copy + SharedIterator<Item = T>；
可借助公开协议编写泛型 helper，而不必展开包装类型。

### 独占流水线方法

`iter.exclusive(&mut values)` 返回只可转移的 ExclusivePipeline，支持
`.filter(predicate).skip(count).take(count)`，也允许重复组合及交换顺序。filter 回调为同步
`F: Copy + Fn(&T) @noescape -> Bool`，支持函数指针和只读借用捕获。回调临时读取元素，
命中后循环体获得 `&mut T`，可就地修改。比如 `.filter(|score| { *score >= threshold })`
可以读取外层的运行时阈值。捕获的借用持续到流水线最后一次使用，并须与来源的独占借用兼容。
filter 后 take 计数命中项，take 后 filter 只检查前 count 个输入项。
filter 后 skip 跳过命中项，skip 后 filter 从未跳过的首项开始检查。被跳过的元素留在原数组中。
构造和组合不执行回调，take(0) 不推进来源，首次耗尽后保持结束。

流水线按值进入 for 后不能再次使用或复制，也不满足 Copy。支持编号、continue、break、
嵌套遍历不同数组及提前返回；当前元素最后使用前不能推进冲突游标，原数组也不能修改、
移动或释放。循环最后使用结束后可再次访问数组。拥有型元素可通过当前 &mut T 原地替换。
独占遍历可用 `for index, value in iter.exclusive(&mut values)` 为循环体提供编号。

for 与显式接口使用相同规则：`pipeline.into_parts()` 消费流水线，返回
`(&mut iter.Iter<T>, P)`；局部可用 `var (cursor, plan) = ...` 解构，
`iter.step_exclusive(plan, cursor)` 返回 `(后继计划, Bool)`，成功时可用 `iter.current_mut(cursor)` 取得当前项。
无引用 Copy 计划也可用 `iter.advance_exclusive(&mut plan, cursor)` 更新原绑定。
`P: Copy + ExclusivePlan<Item = T>` 描述适配器状态。`ExclusivePlan.step` 按值接收计划，
对游标参数有 `@noescape(cursor)` 契约。Array 实现 ExclusiveSource，以 exclusive_cursor 提供底层游标。
泛型 helper 可按值接收 `ExclusivePipeline<P, T>` 并直接 for，不依赖特殊名称。

局部记录和元组可包含 &mut Iter、无引用 Copy 元数据及含只读回调的 Copy 计划；读取或传递整个包会转移游标借用权限，
不能复制、存入容器/arena、作为枚举载荷，或对整个包取引用。
可失败的容器独占查询另见[可失败的可变借用查询](#可失败的可变借用查询)。其他可变引用聚合、共享游标聚合及这类混合游标包仍受原有约束。
流水线可用于同步语言函数，也可用于挂起函数内不跨挂起点的同步片段；不能跨普通 @suspends 调用或作为输入进入并发分支，
解释器时间片及取消仍使用既有清理规则。独占 zip/map 不在本阶段范围内。
无借用回调的独占遍历可在循环体内挂起，前提是实际保留的游标和元素满足跨挂起借用条件。

共享与独占的完整示例见 [borrowed_pipelines.jk](../examples/borrowed_pipelines.jk)，
使用已有函数调用、跨行方法链、泛型推导、for、& / &mut 与 @noescape 语法。

### 借用流水线的常见错误

| 遇到的限制 | 原因与替代写法 |
| --- | --- |
| map 返回引用或含引用的聚合，提示 reference-free storage | 返回无引用结果，例如数值或克隆出的 `String`，或在普通共享 for 内直接使用借用值 |
| 共享 filter/map 回调不满足 Copy | 只读借用捕获可用；修改捕获变量的闭包与拥有型 move 环境不满足复制要求，需要这些能力时使用显式 for |
| 独占 filter 回调不满足 Copy 或 Fn | 使用只读捕获。需要修改捕获变量时，可在显式 for 中判断并更新状态 |
| 独占 filter 的捕获与来源或后续修改冲突 | 筛选前把阈值计算到独立变量，或等流水线最后一次使用后再修改捕获变量 |
| 回调缺少 @noescape | 借用回调必须明确承诺不保存或返回参数借用；满足该契约后声明 @noescape，不能仅加注解绕过检查 |
| 回调带 @suspends | 流水线推进只调用同步回调；需要挂起时，在适用的普通 for 中组织工作，并遵守元素借用的挂起规则 |
| 独占流水线进入 for 或赋给另一绑定后再次使用 | 整个值会转移独占游标权限；使用接收移动的绑定，或在上次遍历结束后从原数组创建新流水线 |
| 借用流水线跨越挂起点 | 在挂起前完成遍历并结束借用；有拥有资源时先消费或退出作用域，再调用挂起函数 |

这些诊断不表示需要更多类型参数。标准库在实例化时发现的类型资格错误指向触发它的调用，
而不是要求修改 joky/iter 内部实现。当前尚未开放共享 map 的借用结果、
独占 map/zip 或 Slice 流水线。

### IntoIterator 与自动转换

普通 Iterator 自动实现 IntoIterator，转换返回自身；已有 `I: Iterator` 泛型循环继续有效。
Array 实现 IntoIterator，转换复用 Array.into_iter。用户容器可实现 IntoIterator，
也可用 `I: IntoIterator` 编写只要求可遍历输入的泛型函数。
元素类型由 IntoIter 的 Iterator.Item 决定；IntoIterator 没有重复的 Item 关联类型。
转换与 next 都不能挂起，同名固有 into_iter 方法不能替代标准协议实现。

| for 的输入 | 转换与元素 |
| --- | --- |
| `values: Array<T>` | 消费数组，逐项移交 T |
| `&values: &Array<T>` | 共享借用，元素为 &T |
| `&mut values: &mut Array<T>` | 独占借用，元素为 &mut T |
| `&Slice<T>` / `&mut Slice<T>` | 借用切片，元素为 &T / &mut T |
| `&List<T>` | 通过 `iter_shared()` 按逻辑顺序共享遍历，元素为 &T |
| `&Map<K, V>` / `&mut Map<K, V>` | 成对遍历，元素为 &Entry / &mut Entry，key 始终只读 |
| 现有普通 Iterator / 借用游标 | 保留原有遍历行为 |

```joky
fn three_forms() -> Int32 {
    var values = [1, 2, 3]
    var total = 0
    for value in &values { total += *value }
    for value in &mut values { *value += 1 }
    for value in values { total += value }
    total
}
```

显式 into_iter、iter、iter_mut 接口继续可用。借用转换按标准容器身份处理，复用既有
借用检查；它们不属于普通 IntoIterator trait，不可传给 `I: IntoIterator` 泛型入口。
本版不开放任意引用类型的 trait 实现、引用聚合存储或 GAT。借用游标仍采用下述
advance/current 协议；`joky/iter.slice_iter` / slice_iter_mut 与 joky/slice 的同名
iter / iter_mut 行为相同，供自动转换调用。
直接传入独占引用绑定会移动该绑定；需复用时写 `&mut *binding` 进行重借用。
Map 的按值循环仍需显式 `table.into_entries()`，得到拥有的 `(K, V)` 元组；固定数组不自动转换。

### Array 消费式迭代

`joky/array.IntoIter<T>` 是不可复制的拥有型迭代器，字段私有，实现
`Iterator<Item = T>`。也可直接调用 `values.into_iter()`。
即使元素是 Copy 或数组为空，转换也消费原数组；转换后不能再次使用原绑定。
存在活动元素/切片借用时不能转换，迭代器本身也不能重复移动。

```joky
fn sum_values() -> Int32 {
    let values = [10, 20, 30]
    var total = 0
    for value in values { total += value }
    total
}
```

元素按转换前的下标顺序交付，支持 Array 原有的 Copy、String、拥有记录和嵌套数组等元素。
每次 next 移交一个值的所有权，不 clone 元素；耗尽后继续 next 返回 None。
已交付的拥有值独立于迭代器存活；共享引用元素仍依赖其原始内容来源。
未消费的元素在迭代器退出作用域、被丢弃、发生失败或任务取消时恰好清理一次，
不承诺剩余元素的析构次序。循环体可挂起，存储树仍须满足原有跨挂起资格。

当前实现转换时原地反转一次，随后从末端移出，因此初始化 O(n)、每次 next O(1)，
不另建元素缓冲区，也不逐项从头部删除搬移后缀。转换和取项过程中均保持完整的已初始化前缀，
复用 Array 的失败与取消清理。耗尽后容量仍归迭代器所有，迭代器清理时才释放缓冲区；
这些复杂度描述不代表进行过性能测量。

### Array 借用式迭代

`values.iter()` 返回 `&joky/iter.Iter<T>`，`values.iter_mut()` 返回 `&mut Iter<T>`；

它们按下标正序借用原数组，分别给出 `&T` / `&mut T`，不消费数组或移出元素。
支持与 borrow_ref 相同的无引用元素，包括普通 Copy 数据、String、拥有记录和嵌套数组；
含引用的元素仍不支持直接引用遍历。

```joky
fn increment() -> Int32 {
    var values = [1, 2, 3]
    for value in values.iter_mut() { *value += 10 }
    var total = 0
    for value in values.iter() { total += *value }
    total
}
```

Iter 是编译器识别的借用目标，只能通过 `&Iter<T>` / `&mut Iter<T>` 使用。
它不实现普通 Iterator，不能作为 `I: Iterator` 的参数；独占引用不进入 Option，
共享游标仍不能进入聚合；独占游标可与无引用 Copy 状态及只读回调组成局部、移动式游标包，
用于上文的 ExclusivePipeline。游标包不能进入枚举、堆存储或宿主 ABI。
显式类型为 Iter 的借用参数可用于泛型转发。
`for` 通过游标类型选择下面的两步操作，同名用户函数不能改变生成调用：

| joky/iter 接口 | 行为 |
| --- | --- |
| `advance<T>(&Iter<T>) -> Bool` | 同步前进一步；成功后存在当前项，空游标及耗尽后始终 false |
| `current<T>(&Iter<T>) -> &T` | 借用当前元素，不改变位置 |
| `current_mut<T>(&mut Iter<T>) -> &mut T` | 独占借用当前元素，不改变位置 |

首次 advance 前或 advance 返回 false 后调用 current/current_mut 会产生受检运行时错误。
手动推进后再进入 for，会从下一项继续；break/continue/return 沿用普通循环语义。
共享游标可在本地复制，但副本共享位置；重新调用数组的 iter 才会创建独立游标。
独占游标按现有引用规则移动进循环；若循环后还要使用同一游标，写 `for value in &mut *cursor` 显式重借用。
advance 只修改游标位置，因此先前的共享元素引用可跨越后续 advance，仍指向原来的元素。
独占元素引用仍活跃时不能再 advance 或取得冲突借用；检查保守地借用整个数组，
不根据索引证明不同元素互不重叠。引用最后一次使用后可继续推进或再次借用。

游标和元素引用的来源始终追溯到原数组；借用存活期间不能移动、释放、扩容或结构性修改数组。
共享遍历允许其他共享读取，可变遍历期间禁止通过原数组进行冲突访问。
元素引用可比游标的局部绑定活得更久，但不能逃出其数组来源的有效期。
循环绑定本身不可重新赋值；`&mut T` 仍允许通过 `*value` 或字段修改元素。

循环体可挂起，游标和元素按现有无引用存储树规则保活；恢复不重放 advance。
正常结束、提前退出、失败和取消都不由游标析构元素，元素始终归原数组清理。
构造游标 O(1)，每次 advance/current 为 O(1)、不分配。能够证明不逃逸且旧游标别名
不会跨越同一构造点下一次执行时，描述符使用函数局部存储，循环复用，支持跨顺序挂起；
复制游标引用仍共享同一个位置，独立构造的游标仍有独立位置。当前覆盖直接调用和简单转发 helper。
`current` 返回的是元素地址，不依赖描述符继续存活；来源的借用和所有权限制保持不变。
真正逃出函数或无法证明安全的描述符仍计入任务 arena，在根任务结束时回收。
局部空间随函数帧回收，不承诺最后一次使用时立即释放；未进行性能测量。

### Slice 与 Map 单列遍历

`joky/slice` 提供两个模块函数，沿用上述 Iter 的推进、重借用、耗尽和元素资格规则：

| 接口 | 行为 |
| --- | --- |
| `iter<T>(&Slice<T>) -> &Iter<T>` | 按切片下标正序借用，每项为 &T |
| `iter_mut<T>(&mut Slice<T>) -> &mut Iter<T>` | 按切片下标正序独占借用，每项为 &mut T |

子切片的游标只访问该子区间，空切片不产生元素。创建游标不复制载荷、不消费 Slice 或源容器，
描述符适用上述局部存储和循环复用规则，未优化的构造仍计入任务 arena；每次取项 O(1)，不分配。
引用来源经 Slice/子切片继续追溯到原 Array 或 Map，元素引用可以超过局部视图绑定的作用域，
但不能超过来源的有效期。最后一次借用使用后才恢复源容器的冲突操作权限。

```joky
import joky/map.{type Map}
import joky/slice

fn update_values() -> Int32 {
    var table = Map.new::<Int32, Int32>()
    table.insert(1, 10)
    table.insert(2, 20)
    for value in slice.iter_mut(table.values_mut()) { *value += 1 }
    var total = 0
    for key in slice.iter(table.keys()) { total += *key }
    for value in slice.iter(table.values()) { total += *value }
    total
}
```

Map 的键始终只读，values_mut 只允许修改值；活动游标/元素借用仍依赖整个 Map，
不能同时插入、删除、移动、释放，或通过独占视图的其他来源冲突访问。
遍历顺序未指定；共享 keys/values 的相同下标在借用期间对应同一项，删除重插后不承诺保持旧顺序。
这三个入口提供单列借用遍历；成对遍历使用下面的 Entry 视图，不构造 `(key, value)` 借用元组。


### Map 成对借用遍历

`table.iter()` 返回 `&map.Iter<K, V>`，`table.iter_mut()` 返回 `&mut map.Iter<K, V>`。
使用单一名称的 for 每轮分别绑定 `&map.Entry<K, V>` / `&mut map.Entry<K, V>`，
顺序未指定，元素不复制、不移出 Map。K/V 均须满足直接元素引用的无引用存储资格。

```joky
import joky/map.{type Map}

fn update_entries() -> Int32 {
    var table = Map.new::<Int32, Int32>()
    table.insert(1, 10)
    table.insert(2, 20)
    for entry in table.iter_mut() {
        let delta = *map.entry_key(entry)
        *map.entry_value_mut(entry) += delta
    }
    var total = 0
    for entry in table.iter() {
        total += *map.entry_key(entry) + *map.entry_value(entry)
    }
    total
}
```

| joky/map 接口 | 行为 |
| --- | --- |
| `advance<K, V>(&Iter<K, V>) -> Bool` | 同步推进两列，耗尽后始终 false |
| `current<K, V>(&Iter<K, V>) -> &Entry<K, V>` | 取得当前项的稳定共享视图 |
| `current_mut<K, V>(&mut Iter<K, V>) -> &mut Entry<K, V>` | 取得当前项的稳定独占视图 |
| `entry_key<K, V>(&Entry<K, V>) -> &K` | 只读 key，包含可变遍历场景 |
| `entry_value<K, V>(&Entry<K, V>) -> &V` | 只读 value |
| `entry_value_mut<K, V>(&mut Entry<K, V>) -> &mut V` | 独占 value，可原地修改或 mem.replace |

首次推进前、耗尽后的 current/current_mut 受检失败。共享游标别名共享位置；每次 current
保存同一项的 key/value 地址，之后推进不改变旧 Entry 的身份。共享 Entry 及其元素引用
可以跨推进或局部游标绑定作用域存活，但始终依赖原 Map。独占游标用 `&mut *cursor` 重借用后
可在 for 提前退出后继续使用；活跃的独占 Entry/元素借用阻止推进及冲突访问。

Entry 是编译器识别的借用目标，不是拥有记录或普通元组；不能按值使用、解构成引用元组、
存入 Option/记录/数组或传给宿主。显式 entry_key/entry_value_mut 接口保留整 Entry 借用：
不能在 key 引用仍活跃时取得可变 value。先读取或计算 key，再调用 entry_value_mut，如上例；
二元绑定模式可证明两列不重叠，允许同时使用 key 与可变 value，见上文“Map 键值解构”。
共享读取 key 和 value 可同时进行；没有可变 key 接口。借用最后一次使用后恢复原 Map 的权限。

Iter/Entry 的实际类型别名分别是 `joky/iter.Entries<K, V>` / `Entry<K, V>`。
单一名称的 for 使用该模块的 entries_advance、entries_current、entries_current_mut 固定入口；
它们与 map 的手动接口语义相同，不实现普通 Iterator，也不改变其 @noescape 或 Item 契约。
符合现有存储资格时，Entry 与其元素可跨语言挂起，恢复不重放取项，取消只由 Map 清理拥有元素。

当前创建游标 O(1)，分配一个任务 arena 描述符；advance O(1)、不分配。
直接二元解构的 `for (key, value)` 和 `for index, (key, value)` 在成功推进后直接取得两列引用，
每项 O(1)、不分配描述符，遍历自身仅需 O(1) 描述符空间；两列均为 `_` 时也不构造 Entry。
显式 current/current_mut 和 `for entry in ...` 构造只保存两项地址的稳定 Entry 快照，
耗时 O(1)，不复制 key/value。能证明 Entry 不逃逸、且旧别名不跨过同一构造点下一次执行时，
描述符使用函数局部存储并在循环中复用，支持跨顺序挂起；循环体内的 let 解构也适用。
共享 Entry 及其副本仍指向同一个快照，之后推进游标不会改变旧快照；不同构造点保持独立。
返回 key/value 的元素引用不要求 Entry 描述符继续存活，原 Map 的借用和所有权限制不变。
真正逃出函数或无法证明安全的 Entry 仍逐项计入任务 arena，遍历 n 项可能累计 O(n) 描述符空间，
根任务结束时统一释放；局部描述符随函数帧回收，不承诺最后一次使用时立即释放。
预算不足时终止任务并正常清理 Map；尚未进行性能测量。

## 分号与表达式序列

`;` 是可省略的表达式连接运算符：`a; b` 从左到右执行，丢弃 `a` 的值，
以 `b` 的值和类型作为整个序列的结果。它的优先级低于赋值，也可用于显式分隔相邻表达式。
括号用于将序列作为一个表达式，例如放进循环条件：

```joky
var checks = 0;
var bodies = 0
while (checks = checks + 1; checks < 4) {
    bodies = bodies + 1;
    999
}
```

结束时 `checks` 为 4，`bodies` 为 3。同一行可以写 `var x = 1; x = x + 1;`，
同一行的独立表达式必须用分号分隔，`var x = 1 x = x + 1` 会报错。
`f(x)(y)` 连续调用两次；若要丢弃第一次调用结果再求值 y，写 `f(x); (y)`。
完整表达式后的换行分隔下一表达式。块内靠换行分隔的非末项如果只是简单计算，隐式丢弃其结果会报 `unused_value`。
例如 `let total = a` 下一行写 `- b`，再读取 `total`，错误指向 `- b`。要跨行相减，把减号写在 `a` 所在行末尾。
有意丢弃计算结果可用 `let _ = expr` 或 `expr;`。块末尾的负数仍是返回值。
这项检查覆盖普通标量字面量，以及以简单操作数做的算术、比较、逻辑运算、取借用和解引用。
函数调用、自定义加法和可能失败的运算允许单独求值。`let r = &mut *p` 后也可以直接换行写 `*r = *r - 1`。
未完整的表达式继续解析：`1 +` 换行接 `2` 仍是加法，`let value =` 后也可换行写初始化值。
圆括号、元组和调用参数列表内，换行仍是空白，`(1` 换行接 `+ 2)` 仍是加法；
数组字面量、调用实参和元组项中，跨行减法须将减号放在上一行末尾，或将整个减法用分组括号括起来。
例如 `[20,` 换行接 `-5]` 有两个元素，`[20 -` 换行接 `5]` 只有一个元素。普通分组和下标中的换行仍是空白。
实参之间仍须有逗号。嵌套的 `{ ... }` 块与记录初始化项恢复换行分隔。

直接丢弃标准 `Result` 或 `domain.Outcome` 会报 `unused_result`，包括块中的非末尾表达式、分号（含尾随分号）及循环体末值。
这项检查覆盖 Copy 和拥有型结果，也检查嵌套元组中的元素，包括 `join` 返回的元组。
可用 `match` 处理、`?` 传播、返回或保存结果；确实要忽略时写 `let _ = expression`，仅添加分号不能确认忽略错误。
显式丢弃仍执行副作用、失败和挂起，并按普通规则清理拥有值。
编译器按 `joky/result.Result` 和 `joky/domain.Outcome` 的声明身份识别这两种类型，导入重命名、透明别名及泛型实例均遵守同一规则。
这项诊断检查表达式值的丢弃，不追踪已保存到绑定或用户容器中的结果是否最终被处理，也不沿引用递归检查。

下一行以 `.` 开头时明确继续字段或方法链，允许中间有注释、空行和 CRLF：

```joky
let text = "abc"
let length = text
    // Continue the receiver above.
    .byte_length()
```

`.` 之前有分号时链条已结束，不能用 `.method()` 开始下一表达式。
圆括号外，被调用表达式或方法名与调用的 `(` 必须在同一行；
`f` 换行接 `(42)` 是两个表达式，`f(` 后的参数可以跨行。
二元运算符放在前一行末尾，或把完整计算放入圆括号；行首的 `-`、`*`、`&` 开始新的独立表达式。

尾随分号会丢弃最后一个值：`(1; 2)` 的结果是 Int32 的 2，`(1; 2;)` 和 `{ 42; }`
的结果是 Unit。因此循环条件最后不能加分号，否则会得到非 Bool 条件错误。
`let x = 1; next()` 中分号结束声明；要把序列放进初始值或赋值右侧，使用
`let x = (prepare(); value)` 或 `x = (prepare(); value)`。

序列及圆括号不创建新作用域，声明保留在当前作用域；`{ ... }` 引入块作用域。
条件和短路右侧的声明边界见上一节。
实参之间必须用逗号分隔，`f(prepare(); value, other)` 有两个实参，第一项是序列表达式；
也可写成 `f((prepare(); value), other)` 强调分组。
块内允许空分号，顶层 import、extern 和函数声明后也可加分号。
所有 import 必须在第一个 `type` / `fn` / `extern fn` 前，前导注释、空白和空分号不受限制。
`@suspends` 序列恢复时不会重放此前的表达式。

[examples/sequences.jk](../examples/sequences.jk) 演示该循环，依次输出 `4`、`3`。

## 提前返回与循环跳转

`return value` 结束当前函数，值必须匹配声明的返回类型。裸 `return` 返回 Unit。
返回值按非序列表达式解析：`return (a; b)` 返回整个序列的值；`return a; b` 中的 `b`
不可达并报错。块内 `return` 后换行解析为裸 return，下一行的值不属于返回值；
跨行返回值使用 `return (` 后换行写表达式，再关闭 `)`。圆括号内部换行仍为空白。
在 `;`、`}`、`)`、`,` 或输入末尾前也解析为裸 return。
二元或一元运算中使用跳转需加括号或块。

```joky
fn positive(value: Int32) -> Int32 {
    if value <= 0 { return 0 }
    value
}
```

`break` 退出当前函数最近一层 `while` 或 `for`，`continue` 回到该循环的条件检查或取下一项。
二者不带值或标签，循环外使用报错；不能跳到调用者的循环。循环条件也在该循环的跳转范围内。
若条件在所有路径上都提前跳转，循环体必须为空：`while (break) {}` 正常结束，
`while (return 42) {}` 返回函数，`while (continue) {}` 持续重试条件。
条件为字面量 `true`（可加圆括号），且没有退出当前循环的 `break` 时，循环没有正常结束路径，
不需要在循环后补返回值；后续表达式会报不可达错误。`return`、`?` 或 `panic` 可以退出函数或终止执行，
`continue` 只开始下一轮，内层循环的 `break` 不会让外层循环正常结束。
其他 Bool 条件仍保守地视为可能结束，不推导常量绑定或 `1 == 1`；`if false { break }` 也保守计作出口。

跳转不产生正常值；尾随分号只丢弃正常值，`return 42;` 仍返回 42，`break;` 仍退出循环。
类型检查拒绝结构上不可达的后续表达式，包括序列、运算右侧和后续实参；不按常量折叠删除路径。
例如 `(return 1) + 2` 报不可达错误，`1 + (return 2)` 返回 2。
`if` 两条分支都提前跳转时，整个 if 也不会正常结束；仍可正常结束的路径必须满足原有类型约束。

`@suspends` 返回值和跳转之前的调用可多次挂起，恢复不重放已完成的求值。
失败或取消不会转为成功返回。join/race 分支中的 return 仅结束该分支；调用者跳转前须等整个操作结束。
join 等全部分支完成，race 在首个分支完成并取消其他分支后结束。
调用分支的实参先于所有分支求值，实参中的跳转可以阻止整个并发操作启动；
块分支只在准备阶段捕获外部绑定，块内代码在子任务启动后执行，`return` 和 `?` 仅退出该分支。
完整示例 [examples/jumps.jk](../examples/jumps.jk) 依次输出 `0`、`4`、`13`。

## Rust 嵌入持久实例

`joky::vm` 提供 `InstanceId`、`InstanceValue`、`InstanceStatus`、`InstanceLimits` 和 `InstanceCleanupReport`。
JIT 与 Interpreter 都支持；游戏脚本可选 Interpreter，无需为脚本生成原生代码。
这是宿主 API，不是 `joky/vm` 模块内的语言函数。
[Godot G0–G2 适配器](../integrations/godot/README.md)使用此接口提供解释器脚本实例。

```rust
use joky::vm::{InstanceValue as V, VmEngine, VmMode};

let mut vm = VmEngine::with_mode(VmMode::Interpreter);
vm.load_source(r#"
    struct State { count: Int32 elapsed: Float64 }
    fn make(count: Int32) -> State { State { count: count elapsed: 0.0 } }
    fn tick(state: &mut State, delta: Float64) -> Int32 {
        state.elapsed = state.elapsed + delta
        state.count = state.count + 1
        state.count
    }
"#)?;
let id = vm.create_instance("make", &[V::Int32(10)])?;
assert_eq!(vm.call_instance(id, "tick", &[V::Float64(0.016)])?, V::Int32(11));
vm.close_instance(id)?;
Ok::<(), joky::Error>(())
```

构造函数必须返回无引用的记录；允许所有现有数值类型、Bool、Rune、Unit，以及 String、
元素递归无引用的 Array、Map、StringBuilder、含这些字段的嵌套记录/枚举/元组和递归拥有树。类型筛选穿透别名、
具体泛型实参、零大小字段和全部嵌套元素；任何层级的引用、视图、Ptr、宿主 opaque、
函数值均不允许。缓冲区浅层元素身份会按完整定义检查；Map 的 key/value 均须通过完整检查，空 Map 也不能隐藏不合格类型。
构造参数、方法额外参数和结果都是 `InstanceValue` 标量，
严格同型，不隐式做数值转换；Unit 参数仍需显式传入 `V::Unit`。

方法入口是顶层同步函数，首参为该实例名义类型的 `&State` 或 `&mut State`，且编译器
证明首参借用不逃逸。通常由函数体自动推导，无需写 `@noescape`；显式标注仍可作为契约。
可以在此入口内调用固有方法；宿主暂不直接查找 impl 成员。
普通 `function_signature` / 标量调用不暴露这类引用入口；`instance_type(id)` 返回根类型快照。
`instance_function_signature(name)` 只读取当前模块经编译器检查的实例入口签名，不执行构造、
不创建根、不暴露地址；不合格或不存在的入口返回 None。旧实例的方法仍由其旧模块决定。

`create_instance` 成功才发布 ID。每次 `call_instance` 使用独立临时存储，根状态持续到关闭。
签名、句柄或重入检查失败保持原状态；进入方法后的执行错误标记 Failed，停止所属任务后在安全出口释放根，
不能继续调用，外部副作用不回滚。用 `instance_status` 和 `instance_error` 查询状态/首错。
状态有 Ready、Busy、Failed；关闭后查询报错。同实例同步重入被拒绝，不同实例可交叉调用。
回调中关闭立即使 ID 失效，实际存储在当前调用及活跃任务 stop 结束后释放，该调用不发布成功结果；
方法已报错时保留该错误，否则返回关闭错误。

ID 绑定所属 VM，关闭后不复用；重复关闭和跨 VM 使用均报错。VM 销毁释放全部实例。
重载成功后新实例使用新代码，旧实例继续绑定旧布局和方法；加载失败保留原模块。
P1–P3 不支持接收者跨挂起、保状态热迁移或 C VM 实例 API。

拥有字段重借用沿用既有规则，替换使用 `mem.replace(&mut state.field, next)`，
Array 可原地 push、replace、clear；Map 可扩容、插入、替换、删除和 clear，StringBuilder 可追加、
reserve、clear，移出后可消费式 finish；直接按值读取借用字段仍被拒绝。clear 保留容器容量，
用 mem.replace 换成空容器或关闭实例才释放预留容量。调用不会深复制状态，
只迁入拥有分配的 arena 登记，并在出口保留最终可达的拥有图；临时值不延长到实例寿命。
入口转移预检失败保持 Ready，执行或出口预算/转移失败进入 Failed，不发布结果。

`set_instance_limits` 的 `max_instances`、`max_bytes`、`max_call_bytes`、`max_peak_bytes`
默认分别为 4096 个身份、64 MiB 活根、64 MiB 调用额外分配、128 MiB 实例与活跃调用合计。
导入已有拥有分配不重复计费，出口计入新持有的载荷；释放旧值退还 arena 计费。
Failed 身份占数量，安全出口清理后不占活根字节，需关闭才能退还身份配额。计费包含分配载荷、对齐与
逻辑登记项、实例及根/Buffer 元素清理描述项；不包含 Rust 容器预留容量、解释器局部栈、编译代码、诊断
和其他普通 VM 调用/异步任务，不代表进程 RSS。普通任务的预算保持原有规则。
`instance_count` / `instance_bytes` 返回身份数量和最近持久出口的活根计费，
`instance_peak_bytes` 返回实例及其活跃调用当前的合计计费，不是历史最高值。
解释器执行限额独立；JIT 调用不受解释器指令预算抢占。

`close_instance` 先使 ID 失效并取消/stop 所属任务，再释放根拥有字段和资源。
VM 销毁也继续清理全部实例；可预先保存 `vm.instance_cleanup_report()`，销毁后通过
`report.error()` 检查首个根清理错误。`instance_cleanup_error()` 可在 VM 存活时查询同一报告。

## when 状态域操作

`when` 在具名、非泛型 `@suspends` 函数中访问 1–64 个域；需要导入 `joky/domain`。
静态访问列表使用已经绑定的句柄名，也支持下面的动态访问路径。外层名字表示句柄，块内同名名字表示状态引用：

```joky
import joky/domain

#state
struct Counter { value: Int32 }
fn make(value: Int32) -> Counter { Counter { value: value } }
impl Counter {
    fn add(&mut self, first: Int32, second: Int32) -> Int32 {
        self.value += first + second
        self.value
    }
}
fn main() @suspends -> Int32 {
    let owner = domain.create(make, 10)
    let counter = owner.handle()
    let amount = 2
    let result = when "increment" (mut counter) {
        counter.value += amount
        counter.value
    }
    result + counter.add(1, 2)
}
```

- `when (counter) { counter.value }` 是匿名形式；`when "increment" (...) { ... }` 是具名形式。
  标签为非空普通字符串字面量，不支持插值。按解码后的内容区分大小写，同一所属函数内唯一，
  包括不同分支和嵌套作用域；循环反复执行同一个块不算重复。不同函数可以使用相同标签。
- `mut counter` 需要 `WriteHandle<S>`，块内获得 `&mut S`；不写 `mut` 时，读／写句柄都只授予 `&S`。
  访问列表最多 64 个绑定位置。不同绑定可以指向同一只读域，任何涉及写入的别名在执行前拒绝。
- 块体同步执行，复用完整可达调用链的域操作证明。不能挂起、调用宿主或网络效果、嵌套 `when`、
  捕获函数值或让状态引用逃逸。首版不支持块内闭包及 `return`；`break`、`continue` 只能作用于块内循环。
  `scope { branch { ... } }` 和 `join`／`race` 分支块中的 `when` 标签仍归属于外层具名函数。
- `outbox.emit(handle, &bytes)` 在当前操作内登记 `Array<UInt8>` 消息，可通过同步业务辅助函数调用。
  消息暂存在有界批次中，块体正常返回后检查目标容量，再统一入队并唤醒接收者。返回业务 `Err` 也会发送已登记的消息。
  运行时失败或 Reject 队列拒收会丢弃本批消息并使调用失败。Disconnect 队列沿用出站信箱的溢出策略。
  每次操作默认最多 1024 条、1 MiB 消息，由宿主的 `DomainLimits.max_operation_messages` 和 `max_operation_bytes` 配置。
- 其他外层局部变量按名称排序，按传递值规则封装成独立捕获包，在入队前固定；Copy 值复制，
  String／Array 等拥有值按值移动，调用方不能继续使用被消费的值。可变 Copy 捕获在块内的赋值不修改外层变量。
  捕获包及块末尾结果支持 String、Array 及合格组合，不允许引用、资源或函数值；
  队列保存独立数据，不转移活根内部引用。
  多个捕获共同计入下述 64 个结构项、64 槽、8 层聚合限制，编译器生成的外层捕获记录也计入。
  枚举允许 `Option<T>`、`Result<T,E>` 等具体实例，所有分支载荷和类型参数都须符合传递值资格。
- 块体、`else` 与 `aliased` 分支以及整个表达式具有同一结果类型。返回 `Result<T,E>` 时，调用方直接得到该 Result。
  `?` 可提前结束业务计算，先前的写入及消息登记仍然有效。预计会拒绝的业务应在首次写入或登记消息前完成检查。
- 运行时一次授予完整的访问集合。共享读可以并行，写入独占并直接修改域的原始存储。正常返回后每个声明可写域的修订推进一次。
  访问前失败（如域关闭或写别名）使当前任务失败，块体不会执行。进入块体后发生运行时错误会隔离声明可写的域，只读及无关域仍可访问。
  需要恢复时用 `isolate` 捕获任务失败。排队时取消不会修改域，已执行完的写入不因等待者取消而撤销。

`when` 是上下文关键字：`when (...) { ... }` 或 `when "标签" (...) { ... }` 才识别为状态操作。
普通标识符／函数仍可叫 `when`；条件中的普通调用紧邻 `{` 时，使用 `(when(...))` 消除歧义。

### 动态访问路径

访问列表可使用 `binding: State = directory[key]`；`mut` 授予写访问。目录表达式必须是
外层 `DirectoryHandle` 变量或字段投影，键为外层 UInt64／String 变量、字段或字面量，或前面状态绑定
的 UInt64／String 字段投影。路径不能调用函数或执行用户副作用，状态类型须显式标注。

```text
when "move" (mut account,
             mut next: Room = host.rooms[key],
             mut old?: Room = host.rooms[account.room]) {
    // account、next、old 都存在，且写引用互不别名。
} else {
    // old 不存在；仅提供 account、next。
} aliased {
    // 最后的 old 与前面的域发生写别名；仅提供 account、next。
}
```

可选路径用绑定名后的 `?` 标记，只能位于最后，且必须提供 `else`；前面至少有一个域。
`aliased` 同样仅处理最后一个绑定与前面绑定的写别名，前缀自身的写别名仍拒绝。
`aliased` 是分支位置的上下文关键字，普通标识符仍可使用这个名字；旧 `alias { ... }`
语法会报告迁移诊断，需改写为 `aliased { ... }`。
路径键也可为标准库 `Option<UInt64>`／`Option<String>`，包括前面状态字段的投影和外部捕获。
Option 键只允许用于最后的 `?` 可选路径，不能用于必需路径或 `get_or_stage`。
`None` 不读取载荷、不查目录，直接进入 `else`（即使该目录已经关闭）；`Some(key)` 与普通键相同，
因此 `Some(0)`／`Some("")` 不等于缺失。排队期间状态键的 `None`／`Some` 变化仍参与重新解析，
沿用身份、代际、别名和重算上限规则。可执行用例见 [可选路径](../tests/fixtures/state_domain_optional.jk)。

只读别名可直接执行。必需路径缺失时任务失败，原因为 `Missing(index)`；未处理的写别名原因为
`Aliased(first * 64 + second)`，索引从零开始。访问已关闭目录或隔离域也会导致任务失败。
分支不获得缺失或别名绑定的引用，各分支返回同一类型。

运行时在入队前解析路径并记录域身份，在执行前重新解析完整访问集合；排队期间不持有部分权限。
身份包含域代际，因此删除后同键重建也会触发重算。Rust 宿主可通过
`DomainLimits.max_path_retries` 配置上限，默认 64，超过上限以 `RetryLimit` 使任务失败。
当前 Local 执行器在同一注册表访问区间完成重算与原地执行，一次重算即稳定；
设为零时拒绝排队期间变化的路径。块体只在最终解析成功后运行一次，不因重算重放副作用。
路径校验不替代账户存活、成员资格等业务校验。

动态形式的所有分支共享入队前形成的独立捕获包；Copy 捕获按值提供，String／Array 等拥有
捕获在块内只提供共享借用，需要拥有值时显式 `.clone()` 或构造副本。调用方的拥有捕获仍被消费，
队列不借用调用方栈帧。静态形式保持原有按值捕获语义。捕获包、路径描述和结果计入请求预算，
取消释放全部排队数据。可执行示例见 [state_domain_paths.jk](../tests/fixtures/state_domain_paths.jk)。

### 路径缺失时创建

`room: Room = rooms.get_or_stage(name, make_room(name.clone()))` 仅在键缺失时计算构造表达式。
这是 `when` 访问列表语法，第二参数为同步表达式，无需闭包；必须满足状态构造器的纯操作证明，
不能挂起、调用宿主、登记 outbox 消息或访问前面绑定的状态引用。拥有捕获仍需显式复制。
不能同时标记 `?`，也不能让后续路径的键依赖一个带创建回退的绑定。

运行时在整个目录的同步协调区间内重新解析路径、检查容量、暂存新根并原地执行块体。
同名请求后执行者取得已发布的域。目录已满或已关闭会使任务失败，诊断会区分这两种情况。构造或消息预检失败时丢弃新根与目录条目。块体正常返回业务 Err 也会登记新根。
新根、目录拥有条目及消息一起发布；新根的 `#every` 任务提前预留，成功发布后才激活。
目录条目接管唯一 Owner，条件删除或目录关闭会关闭域并取消其任务。

String 键按完整内容比较，与 UInt64 键分属不同键空间；名称存储计入预算。
`domain.lookup_named::<S>`／`lookup_named_write::<S>` 接受 `&String`；目录方法
`insert_named`／`insert_owned_named`／`remove_named` 对应数字键版本的权限和拥有规则。
`domain.remove_named_if(directory, &name, predicate)` 接受受检具名纯函数 `fn(&S) -> Bool`，
在同一目录协调区间检查当前状态并删除，返回 `Result<Bool, DomainAccessError>`。
缺失或谓词为 false 返回 `Ok(false)`，适合空房回收，避免检查与删除之间插入新成员。

创建与块体使用同一版本：优先使用第一个已存在参与域的代码；全部为新域时，使用调用模块
最近成功发布的兼容版本。旧流程保留原捕获值，构造器或操作契约不兼容时拒绝。
普通 `domain.create` 仍保留原有冻结构造器语义。可执行示例见
[state_domain_creation.jk](../tests/fixtures/state_domain_creation.jk)。

### when 身份与热更新

具名块的稳定身份由逻辑模块名、所属函数限定名和标签组成，独立于行号、块顺序和编译进程地址。
参数捕获字段名／顺序／类型、域顺序／权限／布局、结果类型另作兼容契约检查。
移动代码或插入其他块不改变具名身份；改名、删除或不兼容契约使访问失败。
兼容更新后，旧流程仍使用原捕获值，由第一个参与域当时绑定的最新实现执行。

入口模块的逻辑名默认 `main`，表示当前发布入口，与物理文件名无关；Rust 宿主可在解析后设置
`parser::ast::Module.logical_name`，再交给 `load_module` 或对象编译入口。逻辑名须满足用户模块路径规则。
导入模块使用规范 import 路径。临时文件路径、源码展示名称都不参与操作身份。
匿名块仅在同一次模块编译中匹配；提供实现的模块发生替换后，旧匿名请求返回 `Incompatible`。
AOT 中两种形式均可用；AOT 中的块不会自动成为另一个 Script 模块的实现，应由 Script 自己声明业务块。

### #state 与句柄方法

`#state` 可标在非泛型 struct 上，声明时检查整个状态存储图：允许合格的 String、Array、Map、
嵌套记录等拥有存储，禁止引用、资源、函数和用户清理钩子。不自动创建域；未标注但合格的旧记录仍可使用。
属性不表示所有方法都合格，作为域操作调用的方法仍须通过效果及不逃逸证明。

`handle.method(arg1, arg2)` 可调用状态类型的非泛型固有方法，接收者必须为 `&self` 或 `&mut self`。
它在 `@suspends` 流程中等待，沿用 `when` 的原地访问规则，直接返回方法声明的值。
参数在调用方按顺序求值，再合成有界传递值包；
读句柄不能调用可写方法。方法按模块／类型／方法身份匹配当前实现，旧独立函数 API 保持可用。
句柄本身已有的固有方法和可见 trait 方法优先，例如 `read_only()`；发生名称遮蔽时用 `when`
访问状态方法。首版不通过句柄转发状态 trait 方法、泛型方法或按值消耗状态的方法。
普通状态值及 `when` 内的状态引用仍使用普通同步方法调用。

### 业务流程中的选择

- 单域已有合格固有方法时，用句柄方法；多个域需要一起读取或修改时，用 `when`。
  跨热更新继续执行的业务块使用有稳定含义的标签，需要恢复访问失败时显式使用 `isolate`。
- 网络读取、等待和目录查询放在块外，先得到所需句柄和纯值输入，再进入同步块。
  捕获固定的是申请时的输入，块体则可能来自新版本；发布者仍须保证业务含义兼容。
- 用标准 `Result<T,E>` 表达业务决定，在修改前检查可能返回业务错误的条件。
  `domain.write_to` 等显式原地短操作保留旧语义，不因返回业务 `Err` 而回滚。
  若要在挂起计算后验证依赖并一次发布多个候选，使用快照与候选 API。
- 应答必须与状态提交绑定时，通过候选的 `with_outbox` 附加消息，提交成功后由宿主发送。
  单独的 `when` 写入加后续发送不具有这一保证，发送失败或调用者取消不会撤销已完成的修改。

[完整服务端示例](aot-script-hot-reload.md#111-hr7-服务器联合功能验收已实现)组合目录、具名块、句柄方法、
候选信箱、代码发布和连接关闭；[Script 源码](../tests/fixtures/server_reload_script.jk)保留两种提交路径以说明边界。

## Rust 宿主状态域

SC1 提供 Rust 状态域所有者、独立请求任务，以及下节的源码 `joky/domain` 生命周期入口。
源码短操作支持单个有界纯值输入与结果（见下节）；Rust 宿主入口保持下述标量参数列表。
`joky::vm` 导出 `DomainOwner`、`DomainHandle`、`DomainRequest`、`DomainOutcome` 和 `DomainLimits`。
JIT 与 Interpreter 可使用 Rust 接口；源码生命周期同时支持独立 AOT，尚未开放 C 状态域 API。

`VmEngine::create_domain(constructor, args)` 返回唯一 Owner；构造函数必须返回普通、非泛型的
记录；允许字段递归包含标量、String、嵌套记录、元组、载荷符合状态资格的枚举与
受检 Buffer 容器，包括 `Array<Record>`、`Map<K, Record>`，记录内还可拥有其他容器。
嵌套泛型记录按完整字段和实参检查，不靠容器名字获取资格；泛型最外层根仍未开放。
参数与操作结果仍使用 `InstanceValue` 的标量类型。整个存储图（含空容器的元素类型）拒绝
引用、视图、裸指针、闭包、外部资源 及递归类型。类型展开深度
最多 32、访问节点最多 65,536；超限不能成为域入口。
`owner.read_handle()` 或 `write_handle()` 产生可复制句柄；`handle.read_only()` 只能降级权限。
句柄不保活状态，跨 VM 使用、关闭后使用及不匹配的名义类型都会被拒绝。

`vm.queue_domain_call(handle, method, args)` 验证类型和权限，复制输入并返回唯一 Request，
此时不执行操作体。方法的首参必须是对应记录的受检不逃逸引用，余参和结果为标量。
编译器还必须证明操作及其直接调用链同步且没有宿主调用、间接调用或任务操作。
受检 String/Buffer 操作和标量 `alloc` 临时存储可以使用；临时值也不能带用户清理。
每次同步调用结束后只保留完整根拥有图，临时分配回收；普通同步函数不自动合格。
只读句柄不能调用 `&mut` 方法；拥有字段的替换沿用 `mem.replace` / `mem.swap` 借用规则。

短操作与请求根统一由 `vm.poll_tasks(max_polls)` 驱动，旧的 `poll_domains` 入口已移除。
每次轮询只处理有限就绪快照，短操作也消耗一个 poll 配额；完成后唤醒等待它的请求，
请求在后续轮询恢复。内部短操作不出现在 `PollReport.completed` 中，也不提供时间预算或 CPU 抢占。
`request.take_result()` 返回 `Option<DomainOutcome>`：`Value`、`Failed`、`Cancelled` 或 `Closed`；
None 表示仍在排队或已经领取，结果只能领取一次。`request.cancel()` 撤销未执行操作，
自动清理移除登记；已经完成的结果不被取消覆盖。

`vm.domain_revision(handle)` 查询当前修订，初值为 0。正常返回的写操作推进一次，业务返回
false 也一样；只读操作不推进。写操作运行时失败隔离并释放该域根，关联排队项失败，其他域继续；
只读失败保留域。操作不提供失败回滚。`owner.close()` 或 Owner 自动清理 释放根并使排队项返回 Closed；
VM 销毁后尚未领取的 Request 返回 Closed，Owner 和 Request 不延长 VM 生命周期。

`set_domain_limits` 设置后续准入限制，不能缩小到排除仍存活的登记。默认最多 4096 个域、
64 MiB 状态存储峰值（活根、候选及同步调用临时存储）、4096 个请求和 4 MiB 请求逻辑存储。已完成未领取的结果仍占配额；
请求逻辑存储包括固定登记项、方法名和输入位槽，不是进程内存上限。
当前没有等待配额的隐含队列；额度不足直接返回 ResourceLimit。

`vm.publish_domain_code()` 把结构兼容的既有域切换到当前模块并返回切换数量；单纯
`load_source` 只影响之后创建的域。兼容要求同名记录的字段名、可见性、布局与类型逐一相同；
任一同名记录结构变化时返回 `TypeMismatch`，所有域保持原样。发布不改变根数据、修订号和句柄。
之后的兼容单域调用执行新代码；已挂起的请求继续运行启动时的代码，其单域操作按调用方签名
检查兼容，发布前已排队、签名已变化的单域调用以 `TypeMismatch` 失败而域保持可用。
具名 pair/access 从第一个参与域的当前模块解析操作，其他域可以绑定不同模块；参数顺序也决定代码归属。
准入及执行前都检查完整参数／返回签名、引用读写模式、同步无宿主无逃逸证明，以及全部域的当前布局与权限。
入口缺失或签名／布局不兼容时以 `TypeMismatch` 拒绝整次调用，不写入、不推进修订、不隔离域。
单域与联合快照在执行时保存数据修订、代码版本
和 schema 身份；写目标或只读依赖的数据、代码、schema 变化都会使旧候选提交返回
`Conflict`，不因参与域的读写角色改变分类。代码版本耗尽时整批发布返回 `ResourceLimit`，
不回绕。具名晚绑定不适用于已经完成的候选计算，也不透明重放流程；实现范围见[热更新调用规则](aot-script-hot-reload.md#33-调用侧规则)。

`spawn_domain_task(handle, name, args)` 在状态当前绑定的模块中创建未启动的标量请求根；它继承句柄
的读写权限，具有独立 arena 和 fail-fast 组，首次执行前登记到域所有者。普通请求运行时失败
只结束该请求及其结构化子任务；受检写操作失败仍隔离状态域并取消关联请求。
`cancel_domain_task(id)` 取消单个请求，`domain_task_count(handle)` 查询关联请求数，
`task_count()` 查询执行器总登记数（包括内部短操作）。`configure_tasks` 只允许在任务、域和
结果登记均为空时更换执行器。请求根与短操作共用执行器任务额度，满额在执行操作体前失败。

Rust 自定义挂起适配器可用 `queue_current_domain_call` 提交所属域的操作，将 `DomainRequest`
放入自己的帧清理，并调用 `register_current_wait()` 登记当前根的唤醒 token。该方法拒绝
其他执行器和第二个等待根；stop 中必须销毁 Request，撤销排队与结果额度。直接运行没有
域任务环境的 continuation 不能使用此上下文，宿主在回调中嵌套运行另一个 continuation
也不会把外层权限传给内层。

## 内置域访问 `joky/domain`

`joky/domain` 在 JIT、解释器及独立 AOT 中使用同一执行器、状态注册表和关闭协议。
S 必须是普通非泛型记录。单域、双域及集合均支持上节所述受检嵌套记录和 String、Array/Map 拥有图。
标量输入 A 与结果 R 支持 Int8/16/32/64、UInt8/16/32/64、Float32/64、Bool、Rune 和 Unit；
`create` 的输入、具名短操作及异步请求的输入／结果另支持有界嵌套传递值，具体范围见下述能力表。
构造、带参查询、写入及请求各接收一个输入，用 `Unit` 表示无数据输入；该实参表达式仍只求值一次。
拥有值支持 String 和元素满足传递值契约的 Array；不接受 Map、借用、函数或资源作为输入/结果，也不支持可变参数。
以下入口除 `handle.read_only()` 外均为 `@suspends`：

| 入口 | 行为 |
| --- | --- |
| `create<S, A>(fn(A) -> S, A) -> Owner<S>` | 调用受检构造函数，建立独立根 arena |
| `owner.handle() -> WriteHandle<S>` | 取得可复制的写句柄 |
| `owner.read_handle()` / `handle.read_only() -> ReadHandle<S>` | 取得读句柄；后者同步收窄权限，不访问执行器或活状态 |
| `owner.close()` | 消费唯一 Owner，取消关联工作并等待关闭完成 |
| `read_from<S, R>(ReadHandle<S>, fn(&S) -> R) -> Result<R, DomainAccessError>` | 排队执行同步只读短操作 |
| `query_from<S, A, R>(ReadHandle<S>, fn(&S, A) -> R, A) -> Result<R, DomainAccessError>` | 排队执行带独立输入的同步只读查询 |
| `write_to<S, A, R>(WriteHandle<S>, fn(&mut S, A) -> R, A) -> Result<R, DomainAccessError>` | 排队执行同步独占短操作 |
| `request<S, A, R>(WriteHandle<S>, fn(A) @suspends -> R, A)` | 启动独立请求并等待其结果 |
| `request_read<S, A, R>(ReadHandle<S>, fn(A) @suspends -> R, A)` | 同上，请求只获得读权限 |

Owner 不可复制，作用域退出或任务取消时自动关闭。句柄不保活状态，可传递或存入容器，
不能从整数构造，也不能提升权限。关闭后旧句柄永久失效；仍可同步调用 `read_only()`，实际访问时检查关闭、失败及执行器归属。
`request` 与 `request_read` 返回 `Result<R, RequestError>`。成功载荷支持有界传递值，保留完整标量位模式，
包括 UInt64 最大值、浮点负零和 NaN 载荷，不占用成功值作为错误哨兵。

当前入口能力如下；表中“传递值”采用下节的统一资格与上限，允许 String 和合格 Array，不允许 Map 或资源：

| 入口 | 状态根 | 输入／结果 |
| --- | --- | --- |
| `create` | 受检拥有图 | 构造输入支持传递值；返回完整状态根 |
| 单域候选构造 | 受检拥有图 | 构造输入支持传递值；返回完整状态根 |
| 单域 `read/query/write`、`read_from/query_from/write_to` | 受检拥有图 | 查询、写入的输入和所有操作的结果支持传递值；`read*` 无额外输入 |
| 双域短操作 | 受检拥有图 | 查询、写入的输入和所有操作的结果支持传递值；`read_pair` 无额外输入 |
| `snapshot_from` | 受检拥有图 | 投影结果支持传递值 |
| `snapshot_pair`、集合快照和候选 | 受检拥有图 | 投影结果和候选构造输入均支持传递值 |
| `request/request_read` | 所属域沿用单域根资格 | 异步入口输入与结果支持传递值 |
| `after/every` | 所属域沿用单域根资格 | 操作输入支持传递值，结果为 Unit |
| `lookup::<S>/lookup_write::<S>` | 受检拥有图 | 显式指定状态类型，无投影参数 |

| RequestError | 含义 |
| --- | --- |
| `Failed` | 普通请求运行时失败，所属状态仍可用 |
| `Cancelled` | 请求被取消；其清理完成后才发布 |
| `Closed` | 域已关闭、正在关闭，或句柄已失效 |
| `ResourceLimit` | 请求/任务额度、逻辑字节预算或解释器执行限制不足 |
| `InvalidAccess` | 请求访问的入口、名义状态类型或读写权限不符合要求，或签名与域当前代码不兼容 |
| `DomainFailed` | 受检写操作运行时失败，域已被隔离；后续请求仍能区别于关闭 |

域关闭或失败导致请求终止时，优先报告该域的终态；已经发布的结果不被随后关闭覆盖。
创建错误仍终止当前任务。异步请求的 RequestError 与下面的短操作访问错误独立；
这里不携带错误文本或用户自定义的业务错误载荷。

请求具有独立根 arena 和失败组。结果在请求清理完毕后才交给调用者；调用者被取消时
同步撤销请求，域关闭也会取消请求。API 不提供脱离调用者的启动；并发启动使用既有
`join`、`race` 或 `branch`。普通请求失败不会关闭状态；写短操作运行时失败会隔离该域，
取消关联请求，已发生的写入不回滚。请求回执和短操作共同占用有界请求数量与字节额度。

单域 `read/query/write`、`read_from/query_from/write_to` 与双域
`read_pair/query_pair/update_pair/write_pair` 均返回
`Result<R, DomainAccessError>`；成功值保留完整标量位模式或传递值。`Err` 保证操作体未执行：

| DomainAccessError | 执行前拒绝原因 |
| --- | --- |
| `Closed` | 域正在关闭、已关闭，或源码句柄在当前执行器中不可用 |
| `DomainFailed` | 域已因之前的写操作失败而隔离 |
| `InvalidAccess` | 没有所属请求上下文、权限不足或存在可写别名 |
| `Incompatible` | 入口、输入／结果契约或状态 schema 与当前代码不兼容 |
| `ResourceLimit` | 请求／任务准入额度、请求字节预算或修订余量不足 |

源码句柄不携带执行器身份；其他执行器的 token 与已关闭 token 同样返回 Closed。
Rust 宿主仍沿用 `DomainRequest` / `DomainOutcome` 错误通路，可区别错误执行器身份。
执行前拒绝的分类在确定时记录，后续关闭或发布不会改写已确定的结果。调用方实参求值、
值包准备和操作体内的运行时失败仍沿任务失败通道传播；操作体失败不会变成可捕获的访问 Err，
失败写操作仍隔离全部声明可写的域。可显式匹配 Err；若拒绝应视为任务失败，可调用
`Result.unwrap()`。取消等待撤销排队项或丢弃已完成结果，不自动重试操作。

请求内部可用 `read<S, R>(fn(&S) -> R)`、
`query<S, A, R>(fn(&S, A) -> R, A)` 和 `write<S, A, R>(fn(&mut S, A) -> R, A)` 访问启动时授予的域；
Rust `spawn_domain_task` 也提供同一上下文。下面是无需 Rust 宿主的完整程序：

```jk
import joky/domain
import joky/task
struct Room { count: Int32 }
fn make(count: Int32) -> Room { Room { count: count } }
fn add(room: &mut Room, delta: Int32) -> Int32 {
    room.count = room.count + delta
    room.count
}
fn count(room: &Room) -> Int32 { room.count }
fn request(delta: Int32) @suspends -> Int32 {
    domain.write(add, delta).unwrap()
    task.yield_now()
    domain.read(count).unwrap()
}
fn main() @suspends {
    let room = domain.create(make, 10)
    let handle = room.handle()
    domain.request(handle, request, 2).unwrap_or(-1)
    domain.read_from(handle.read_only(), count).unwrap()
    room.close()
}
```

构造函数与读写操作必须是直接指定的命名函数，编译器检查同步、不逃逸和无宿主调用；
请求入口也必须是命名函数，但允许挂起。支持导入的命名入口，不接受闭包或动态函数值，
这些 intrinsic API 自身也不能保存为函数值。排队环境仅包含模块与操作身份、句柄和独立
传递值输入，不包含状态借用。泛型调用在具体实例化时再次检查载荷资格；String、Array 及其嵌套拥有捕获按值移动。
请求的环境权限与操作名义类型在运行时再次检查；重载后，旧域和请求继续使用旧代码与类型，
直到宿主发布结构兼容的新代码（见 Rust 宿主状态域一节）。

### 构造与短操作的传递值载荷

`read_from/query_from/write_to`、请求内的 `read/query/write` 与
`read_pair/query_pair/update_pair/write_pair` 支持标量，
以及由标量、String、Array、元组、具体记录与枚举嵌套组成的输入 A、结果 R。记录允许普通记录和已实例化的
泛型记录，例如 `Pair<Int32>`；元组按元素顺序传递，包括 `(Unit, Empty)` 等零槽组合。枚举可以是无载荷枚举，
或所有分支载荷均为传递值的具体实例，包括 `Option<Int32>`、`Result<Reply, BusinessError>` 和自定义泛型枚举。
所有具体类型参数也须满足资格，即使参数没有出现在载荷中；不能用 `Phantom<Ptr>` 绕过限制。

每个包分别最多 64 个结构项、64 个标量槽、8 层聚合（记录／枚举／元组／Array，最外层为第 1 层）。
记录的每个字段和具体类型参数计一项，元组每个元素计一项；枚举的标签、每个分支和每个具体
类型参数各计一项，再递归累计参数契约、字段、元素和分支载荷中的结构项。同一类型在参数与
字段／载荷处出现时分别计数；Unit／空记录字段、零槽元组元素和无载荷分支也计数。
只使用某一个分支不会免除其他分支的检查或计费，普通记录原有 64 字段边界不变。
允许 String 作为拥有叶，包括 `Option<String>`、`Result<String, BusinessError>` 及嵌套记录／元组。
Array 元素递归满足同一契约，支持 `Array<String>`、`Array<Option<String>>` 和嵌套 Array；
空数组同样检查元素类型。传递保留元素和长度，不保留额外预留容量；接收数组的容量等于长度。
数组类型本身计一个结构项和一层聚合，再递归计算元素契约；
动态元素个数不展开到 64 项／64 槽上限，数组数据和字符串字节按实际存储计入既有预算。
String 和 Array 按值移动；需保留原值时显式构造副本，String 可用 `.clone()`。
不接受 Map、原始 Buffer、引用、指针、函数、资源 或未实例化类型参数。
单域与双域根均可持有受检拥有图。可执行示例见
[state_domain_values.jk](../tests/fixtures/state_domain_values.jk) 和
[state_domain_queries.jk](../tests/fixtures/state_domain_queries.jk)；枚举覆盖见
[state_domain_enum_values.jk](../tests/fixtures/state_domain_enum_values.jk)，组合类型覆盖见
[state_domain_composite_values.jk](../tests/fixtures/state_domain_composite_values.jk)；String 生命周期覆盖见
[state_domain_text_values.jk](../tests/fixtures/state_domain_text_values.jk)，数组与嵌套拥有值覆盖见
[state_domain_array_values.jk](../tests/fixtures/state_domain_array_values.jk)。

`query_from` 与请求内 `query` 接收 `fn(&S, A) -> R`，`query_pair` 接收
`fn(&S, &T, A) -> R`。带输入不授予写权限，`request_read` 内也能使用 `query`；
查询不推进任何参与域的数据修订。无输入查询继续使用 `read`、`read_from`、`read_pair`。

输入在入队前封装为独立数据，操作执行时建立域内拥有值；队列不保留调用方的 String 或 Array 地址。
结果在操作 arena 清理前封装，返回调用方时建立新的拥有值。排队输入和未收取结果按实际字节占用请求额度。
结果交付失败发生在操作执行之后，不作为“操作体未执行”的 DomainAccessError 返回。
晚绑定比较完整输入与结果契约，包括嵌套名义类型、字段名、顺序、可见性和类型，
以及记录／枚举的具体类型参数、枚举分支名／顺序和每个分支的载荷类型、元组元素顺序与类型；
算法变化且契约兼容时，旧流程及排队项执行当前发布的实现，不兼容则在操作体运行前拒绝。
执行前取消不写状态；执行完成后取消只丢弃结果，已完成的写入不会回滚。

`create(fn(A) -> S, A)` 的输入 A 也支持上述传递值，完整状态根 S 仍可包含受检拥有图。
输入表达式只求值一次，构造前复制到调用方拥有的值包；构造在一次 poll 内同步完成，成功后
才登记新域并交付 Owner。值包占用调用方 arena，根与构造临时分配占用状态预算；构造、预算
或 Owner 交接失败均清理已分配资源，沿任务错误通道传播，不返回 DomainAccessError。
构造器绑定调用流程的模块版本；热更新不会把旧流程中的构造调用重定向到新模块。
可执行示例见 [state_domain_create_values.jk](../tests/fixtures/state_domain_create_values.jk)。

`request` / `request_read` 的输入 A 和结果 R 支持同一传递值契约，可分别与标量组合，
包括空记录与 Unit。输入表达式只求值一次，在启动子任务前逐值复制；跨挂起期间不借用调用方记录。
结果存储在准入时预留并计入请求字节额度，子任务及其 arena 清理完成后才交付 `Result`。
取消等待者会取消子任务并释放输入、结果和回执；已经完成的域写入不会回滚。
`request_read` 仍只授予读权限，记录载荷不能提升权限；请求失败与状态域写失败继续分别处理。

新请求启动前检查调用方与域当前代码的完整输入／结果契约，不兼容返回 `RequestError.InvalidAccess`，
不执行请求体。兼容时以域当前代码启动，已经启动的请求始终保留其模块；请求内的具名短操作
仍按执行时的兼容代码晚绑定。调用方值包分配失败沿任务错误通道传播；请求准入或子任务预算不足
返回 `RequestError.ResourceLimit`。可执行示例见
[state_domain_request_values.jk](../tests/fixtures/state_domain_request_values.jk)。

变量注解或外层函数的返回类型可直接约束 `when` 的所有分支，例如 `Result<T,E>`、`Option<T>` 或普通值。
块返回业务错误时仍保留写入。可执行示例见[块体结果](../tests/fixtures/state_domain_outcome.jk)。

`domain.Outcome<T,E>` 可以显式构造。Outcome 的方法如下；消费结果时按值转移载荷，无需 Clone／Copy：

| 方法 | 行为 |
| --- | --- |
| `is_committed(&self) -> Bool` | 借用查询是否成功，不消费载荷 |
| `committed(self) -> Option<T>` | Committed 转为 Some；消费并丢弃两类失败，返回 None |
| `unwrap(self) -> T` | 解出 Committed；Rejected／Failed 触发带分类消息的任务失败 |
| `into_result<F,R: FnOnce(E)->F,A: FnOnce(DomainAccessError)->F>(self, rejected:R, failed:A) -> Result<T,F>` | Committed 转为 Ok；失败时仅调用对应的同步映射函数 |

Outcome 支持单个 `!`；在返回相同业务错误类型的 Outcome 函数中，可用一次 `?` 传播两类失败。
转换为普通 Result 时由调用方用 into_result 显式决定两类错误的表示，不做隐式错误转换。

Timer 的输入也支持上述传递值契约；重复触发时每次建立独立拥有输入，具体生命周期见[定时域调用](#定时域调用-jokydomain)。
`when` 使用同一传递值载荷资格；Rust `InstanceValue` 公共入口保持标量。

### 传递值投影快照

单域投影快照支持有界传递值结果，并携带不透明版本凭据；JIT、解释器与独立 AOT 均支持。
以下入口均为 `@suspends`：

| 入口 | 行为 |
| --- | --- |
| `snapshot_from<S, R>(ReadHandle<S>, fn(&S) -> R) -> Snapshot<S, R>` | 排队执行受检只读投影，在同一次访问中保存传递值结果、域修订、代码版本和 schema 身份 |
| `snapshot.value() -> R` | 从快照复制标量或记录结果，不重新读取状态 |
| `snapshot.check() -> SnapshotStatus` | 检查所属执行器、域身份、生命周期、数据修订、代码版本与 schema 身份 |

投影沿用同步、不逃逸和效果检查，R 支持上述有界传递值。快照不是整个状态的隐式副本，
也不携带状态借用；它可跨挂起保存，关闭原域后仍可读取保存的值。凭据封装在不可复制的
快照资源中，不能从整数或用户记录构造、修改或拆出版本。快照不保活原状态。
快照退出作用域或任务取消时释放自身存储，其存储计入调用任务的 arena 预算。

`SnapshotStatus` 为 `Current`、`Conflict`、`Closed`、`DomainFailed` 或 `InvalidAccess`。
只读操作不改变修订；正常完成的写操作即使写入相同值也使旧快照变为 `Conflict`。
关闭后重新创建的域不能恢复旧快照的有效性；写失败隔离的域返回 `DomainFailed`。
跨执行器检查返回 `InvalidAccess`。获取快照时的准入、投影或分配失败仍终止当前任务。

`Current` 只表示检查发生时版本仍一致，不预留权限，也不能与后续普通写入组合成原子提交。
单域提交使用下述候选入口消费完整快照，并在发布时重新验证版本。
可执行行为示例见 [state_domain_snapshots.jk](../tests/fixtures/state_domain_snapshots.jk) 与
[state_domain_snapshot_values.jk](../tests/fixtures/state_domain_snapshot_values.jk)。

每次 `value()` 都独立复制字段并建立新的 String／Array 拥有值，修改返回记录不会改变快照。传递值结果与完整
读取凭据在同一次执行中捕获，领取时不刷新版本；记录结果在执行前预留并计入请求额度，
交付快照后计入调用任务预算。构造候选可消费记录快照并使用其投影结果，仍保留全部依赖。
捕获前的兼容代码发布可改变实际投影实现；捕获后的值固定，不因后续发布重新计算。

### 候选根与单域原子提交

下列 `joky/domain` 入口均为 `@suspends`，JIT、解释器及独立 AOT 语义一致：

| 入口 | 行为 |
| --- | --- |
| `candidate_from<B, R, S, A>(Snapshot<B, R>, WriteHandle<S>, fn(A) -> S, A) -> Candidate<S>` | 消费完整快照及全部读取凭据，以命名、同步、受检的构造器在独立 arena 中创建目标域的完整候选根 |
| `commit_to<S>(WriteHandle<S>, Candidate<S>) -> CommitReceipt` | 消费候选，预留回执并申请 FIFO 提交；返回时不保证已经发布 |
| `deadline_after(Duration) -> CommitDeadline` | 从当前执行器时钟创建不可伪造的截止凭据，参数为非负时长，`0ns` 表示立即到期 |
| `commit_before<S>(WriteHandle<S>, Candidate<S>, &CommitDeadline) -> CommitReceipt` | 消费候选，按同一 FIFO 提交；发布前检查截止凭据 |
| `receipt.wait(&mut self) -> Result<UInt64,CommitError>` | 等待终态，可重复读取；不消费回执 |
| `receipt.cancel(&self)` | 请求取消尚未发布的提交；已确定的终态保持不变 |
| `receipt.identity(&self) -> UInt64` | 返回执行器内唯一的受理序号；未能准入时为 0，不是域句柄 |

`Candidate<S>` 与 `CommitReceipt` 都是不可复制的拥有值，内部存储不向用户开放。
S 支持上述 HR1 无引用的拥有记录图，A 支持标量与上述有界传递值；候选构造器
遵守与 `create` 相同的无挂起、无宿主调用资格。
投影可以只包含业务所需的传递值字段，构造器必须显式生成完整 S；运行时不会从投影隐式补齐其余字段。
候选构造时必须显式提供写句柄，目标须在原快照的完整读取集合中。候选绑定所选域的身份、类型、代码版本与修订；提交还必须提供该域的写句柄。
目标缺失、重复写目标、错误执行器或类型／模块不匹配均在构造器执行前拒绝；这些构造错误沿任务错误通道传播。

`candidate_from`、`candidate_pair_from`、`candidate_set_from` 与 `candidate_set_add` 的输入
沿用上述有界传递值限制，包含空记录和嵌套 Unit。输入表达式只求值一次，记录逐值复制
到调用方值包，构造同步执行且保留完整原始读取凭据。构造器仍绑定调用流程模块，须与
目标域的模块和状态类型精确匹配；不会按新代码重新解释旧输入或刷新原快照版本。
示例见 [state_domain_candidate_values.jk](../tests/fixtures/state_domain_candidate_values.jk)。

候选构造不传入活状态地址；异常、预算失败和取消只释放候选存储，不修改旧根或隔离原域。
候选使用独立 arena，和旧根、构造临时存储共同计入 `max_state_bytes` 峰值；根的拥有槽
描述也计费。候选资源与回执资源的元数据计入调用任务预算。构造返回后筛选根、String 与
递归容器控制块及载荷，回收其余临时分配；发布整体移动候选 arena，不保留请求 arena，
不复制载荷，也不重复计费。拒绝、关闭及替换后的旧根只执行受信任的存储释放。

`wait()` 成功返回 `Ok(UInt64)`（本次提交的新修订），失败返回 `Err(CommitError)`。
单域、双域和集合共用 `CommitError`：`Conflict`、`Closed`、`DomainFailed`、`InvalidAccess`、
`Cancelled`、`ResourceLimit`、`Expired`、`OutboxFull` 或 `OutboxClosed`。
后两者用于附带出站消息的提交，详见出站信箱一节。提交和短操作共享受理队列；发布前验证
完整单域凭据、生命周期与修订余量，再于无挂起、无分配、无用户代码的区间替换根并记录结果。
拒绝会销毁候选，旧状态保持不变；没有自动重试。构造候选或分配回执资源失败仍终止当前任务，
发生在提交准入之前。排队额度或执行器任务额度不足通过回执返回 `ResourceLimit`。

回执及其已完成请求记录持续占用额度，直到回执释放。丢弃待执行回执会移除排队项并回收候选；
丢弃已提交回执只释放结果记录，不撤销提交。仅取消借用回执的等待分支，不等于取消回执拥有的
提交；可显式调用 `cancel()`。取消和关闭按执行器处理顺序与发布排序，发布后的取消、后续写入
或域关闭均不改写既有回执。回执不保活状态，也不提供执行器关闭后的结果查询或持久化历史。

`CommitDeadline` 是不可复制的拥有值，绑定创建它的执行器及其单调时钟，不保活执行器或状态。
可在计算、网络等待或候选构造之前创建，随后多次借用；借用或提交不会延长截止时间。
`commit_before` 将凭据内容复制进候选包，返回后无需保留原凭据。跨执行器使用返回
`InvalidAccess`；`deadline_after` 的负数参数或时间加法溢出会终止当前任务。
凭据资源计入调用任务预算；分配失败发生在创建阶段，不产生提交。

发布前重新读取该执行器的 `Clock`，`now >= deadline` 时返回 `Expired` 并回收候选；
旧状态与修订不变，不依赖到期定时器已触发。检查不自动取消计算或唤醒尚未提交的任务。
默认时钟为真实单调时间；嵌入宿主配置模拟时钟后，有效期随该时钟推进，暂停时也暂停。
当前不支持同时选择多个时钟或业务阶段凭据。该时长仅相对绑定时钟，不是墙钟时间戳。
截止时间只约束最后一次检查，不保证发布及后续清理在截止之前完成。

关闭、域失败或取消若已先成为提交终态，不改写成 `Expired`；有效凭据的发布检查在修订冲突
判断之前检查到期。已经成功或返回 `Err(Expired)` 的回执不因随后到期、取消或关闭而改变。
`commit_to` 保持无有效期限制；它仍检查版本、权限与生命周期。

可执行示例见 [state_domain_commits.jk](../tests/fixtures/state_domain_commits.jk) 与
[String/Array 示例](../tests/fixtures/state_domain_owned.jk)、
[嵌套记录与 Map 示例](../tests/fixtures/state_domain_nested.jk)、[有效期示例](../tests/fixtures/state_domain_deadlines.jk)。
候选构造输入和快照投影结果均支持有界传递值；`snapshot_from` 只记录单域依赖，`snapshot_pair` 可记录完整双域依赖（见下节）；尚不支持自定义提交期谓词。
当前私有 AOT 模块描述格式为 v3，保留记录字段可见性；旧 v1/v2 描述对象须重新编译。拥有值桥扩展了私有 CPS 帧，AOT 对象须与匹配的运行时一起构建。

### 双域短操作

SC3 的首个切片提供同一执行器内的两个域访问，JIT、解释器、独立 AOT 均可使用。
当前两个根都必须是普通非泛型、满足受检拥有图资格的记录；两者可以是不同名义类型，也可以绑定
不同模块版本。操作由第一个域的当前模块解析，其余域须与对应参数的状态布局兼容；
参数顺序决定实现归属，调度不能改变该顺序。受检拥有图可参与双域短操作，权限与所有权检查保持一致。

| 入口（均为 `@suspends`） | 权限与输入 |
| --- | --- |
| `read_pair<S,T,R>(ReadHandle<S>, ReadHandle<T>, fn(&S,&T)->R) -> Result<R, DomainAccessError>` | 两个只读参数，无额外输入 |
| `query_pair<S,T,A,R>(ReadHandle<S>, ReadHandle<T>, fn(&S,&T,A)->R, A) -> Result<R, DomainAccessError>` | 两个只读参数，接收独立查询输入 |
| `update_pair<S,T,A,R>(ReadHandle<S>, WriteHandle<T>, fn(&S,&mut T,A)->R, A) -> Result<R, DomainAccessError>` | 第一个只读、第二个可写 |
| `write_pair<S,T,A,R>(WriteHandle<S>, WriteHandle<T>, fn(&mut S,&mut T,A)->R, A) -> Result<R, DomainAccessError>` | 两个可写参数 |

A、R 支持上述传递值；操作必须是命名、同步、无宿主调用、状态借用不逃逸的受检入口，不能用
普通闭包、函数变量或 `@noescape` 声明绕过证明。输入在排队前独立保存，状态地址到执行时
才解析，操作中不能挂起或追加域访问。可使用受检临时存储，计入状态峰值并在调用后回收。

两个域共享一份有界 Request、一个受理序号和现有执行器 FIFO，不在各域分别排队，也不
占有第一个域等待第二个。一次 poll 同步执行整个操作，没有可见的半次运行；这个切片不
提供并行读执行或针对等待访问集合的绕行调度。同域双读合法，保留两个只读参数绑定；
任何涉及可写参数的同域别名都在执行前拒绝，包括一个只读加一个可写的情况。

执行前检查全部参与域的身份、权限、类型、代码版本、状态及可写域修订余量；任一预检失败
不执行操作体。正常返回后每个可写域推进一次修订，包括返回 false 或没有实际修改；只读域
修订不变。短操作没有失败回滚：运行时失败隔离全部声明可写的域并释放其根，终结涉及它们
的排队申请和所属请求任务；只读参与域和无关域继续可用。任一域在执行前关闭会终结整份
申请，取消/丢弃申请也一次移除全部依赖。执行前拒绝返回 DomainAccessError；操作体失败
沿任务失败通道传播，不返回提交回执。

Rust 宿主使用 `vm.queue_domain_pair([first, second], method, args)`，返回已有 `DomainRequest`。
方法前两个引用参数决定读写模式，余参和返回值为标量；宿主允许标量参数列表。
生命周期和限额沿用单域 Request，尚未收取的结果继续占用请求额度。

可执行示例见 [state_domain_pairs.jk](../tests/fixtures/state_domain_pairs.jk)。这些入口的成功分支返回
传递值结果，不产生版本凭据或候选提交；需要凭据时使用下述联合快照。三域及以上使用后述有界访问集合；
双候选原子发布见下节。

### 联合快照与完整读取凭据

`domain.snapshot_pair<S,T,R>(first: ReadHandle<S>, second: ReadHandle<T>, projection: fn(&S,&T)->R)`
为 `@suspends` 入口，返回 `Snapshot<S,R>`。根类型和实现归属与 `read_pair` 相同：
两个普通受检状态记录、同一执行器、首域当前模块提供受检同步只读投影，其余域布局须兼容；
投影结果支持有界传递值。允许同域重复读。捕获完成后保存原投影结果与版本凭据，不晚绑定重算。

投影值与两个域的修订在同一次 FIFO 短操作中捕获；稍后收取结果时不重新读取修订。
类型参数 S 保留首域的类型信息，不限定候选写目标；构造时可显式选择任一参与域，
包括与首域类型不同的第二域。重复域只保留一份版本依赖。

`value()` 返回独立保存的值，关闭后也可读取；`check()` 检查整个依赖集合。身份和生命周期
检查先于修订检查；任一域修订变化均可返回 Conflict，相同值写入也会推进修订。
`candidate_from(snapshot, target, constructor, input)` 消费整个快照并携带全部读取凭据，不能从快照
中取出部分凭据构造候选。现有 `commit_to` / `commit_before` 在发布前验证全部读取依赖，
只读依赖变化也会拒绝发布；只读依赖在排队期间关闭或失败会终结整份申请。
提交成功后只替换显式所选域的根并推进它的修订；之后依赖关闭不会改写已提交回执。

读取集合为有界的不透明运行时数据，保存在快照、候选及排队结果中，随相应资源计费和释放；
它不保活状态根，也不阻止域关闭。当前没有合并分时快照或拆分依赖的 API，
更多域使用后述有界访问集合，也不自动追踪快照之外的业务数据。
单目标发布与下述双候选原子发布使用同一完整读取验证。
三后端可执行流程见 [state_domain_joint_snapshots.jk](../tests/fixtures/state_domain_joint_snapshots.jk)。

### 双候选原子发布

联合快照的两个域必须为不同身份。先以 `candidate_from` 消费联合快照，显式指定首个写目标；
再以 `candidate_pair_from` 消费该候选，显式指定另一个写目标，得到唯一拥有的
`CandidatePair<S,T>`。写目标顺序可以与快照读取顺序不同。第二个构造器仍须命名、同步、
无宿主调用且受检；其返回类型和模块版本在运行时与显式目标精确匹配。两份完整候选根各有独立存储，构造中可挂起
的只有外围流程，构造器本身不能挂起。第二次构造失败会释放第一份候选，旧状态保持不变。

| 入口（均为 `@suspends`） | 结果与约束 |
| --- | --- |
| `candidate_pair_from<S,T,A>(Candidate<S>, WriteHandle<T>, fn(A)->T, A)` | 返回 `CandidatePair<S,T>`；A 为有界传递值，显式选择原读取集合中尚未写入的域，保留完整读取凭据 |
| `commit_pair_to<S,T>(WriteHandle<S>, WriteHandle<T>, CandidatePair<S,T>)` | 消费整包，返回 `PairCommitReceipt`；两个句柄须依次对应两个确切域身份 |
| `commit_pair_before<S,T>(WriteHandle<S>, WriteHandle<T>, CandidatePair<S,T>, &CommitDeadline)` | 同上，发布前检查执行器时钟截止时间 |

不接受单域快照、同域重复读快照扩展出的双写包；不提供拼接独立候选、拆包、提交时交换已绑定目标或删除
读取依赖的接口。此双域接口沿用 `snapshot_pair` 的根资格；更多域使用下述有界访问集合。
构造与提交之间可以任意等待，任一域修订变化均使整个提交 Conflict，不自动重试。

一包只占一份有界队列申请。发布前完成全部身份、权限、模块、类型、生命周期、读取修订、
截止时间和修订溢出检查；任一失败都不替换任何根、不推进任何修订。全部通过后，同一次
同步操作替换两个根并各推进一次修订，中间不分配、不运行用户代码、不挂起；两份旧根在
完整提交事实记录后才释放。排队前及排队中取消/丢弃释放整包；任一参与域关闭或失败终结
整份申请。联合读取只能观察提交前或提交后的状态。

`PairCommitReceipt.wait()` 返回 `Result<(UInt64,UInt64),CommitError>`：成功的两个新修订
按候选构造顺序对应确切写目标，失败使用公共 `CommitError`。`identity()` 和 `cancel()` 与单域回执一致；成功后再次等待、取消或
关闭任一域都不会改写原有修订对。回执仍存活时继续占用请求配额。

三后端完整示例见 [state_domain_pair_commits.jk](../tests/fixtures/state_domain_pair_commits.jk)。

### 有界多域访问集合

`joky/domain` 提供动态、异构访问集合，最多包含 **64 个不同域**，域根均须为普通非泛型的受检状态记录。
`AccessSet.include` 保存域身份，重复读归一化；空集合拒绝捕获，第 65 个不同成员受控拒绝。
集合不能拼接不同时刻的快照，也不能删除读取依赖。单域、双域接口继续可用。

| API | 行为 |
| --- | --- |
| `access_set() -> AccessSet` | 创建独占的有界访问集合 |
| `AccessSet.include<S>(&mut self, ReadHandle<S>)` | 登记只读成员；不读取状态、不持有借用 |
| `snapshot_set(AccessSet) -> SnapshotSet` | 消费访问集合，一次 FIFO 操作深复制全部拥有根并捕获完整修订集合 |
| `read_snapshot<S,R>(&SnapshotSet, ReadHandle<S>, fn(&S)->R) -> R` | 对指定成员的冻结副本运行受检同步只读投影；R 为有界传递值 |
| `query_snapshot<S,A,R>(&SnapshotSet, ReadHandle<S>, fn(&S,A)->R, A) -> R` | 在同一冻结副本上运行带参投影；A、R 均为传递值，输入求值一次并按值传入 |
| `SnapshotSet.check() -> SnapshotStatus` | 检查全部成员的当前身份、生命周期与修订；不授予提交权限 |
| `candidate_set_from<S,A>(SnapshotSet, WriteHandle<S>, fn(A)->S, A) -> CandidateSet` | 消费完整快照，构造第一个独立候选；A 为有界传递值 |
| `candidate_set_add<S,A>(CandidateSet, WriteHandle<S>, fn(A)->S, A) -> CandidateSet` | 消费整包，添加另一个成员的独立候选；A 为有界传递值，失败释放整包 |
| `edit_snapshot<S,A>(SnapshotSet, WriteHandle<S>, fn(&mut S,A)->Unit, A) -> CandidateSet` | 消费冻结快照，移动指定冻结根到候选并局部编辑；保留其余冻结根与完整依赖 |
| `edit_candidate<S,A>(CandidateSet, WriteHandle<S>, fn(&mut S,A)->Unit, A) -> CandidateSet` | 消费冻结派生的整包，继续编辑已选目标或加入另一个冻结目标；A 为标量或传递值 |
| `commit_set(CandidateSet) -> SetCommitReceipt` | 消费整包并申请原子发布 |
| `commit_set_before(CandidateSet, &CommitDeadline) -> SetCommitReceipt` | 同上，发布前检查执行器截止时间 |

上述入口均为 `@suspends`，便于在宿主驱动任务内使用；冻结复制和实际发布各自同步完成，
不跨挂起点持有活根引用。命名投影与构造器须通过编译器的 domain_entry 证明，不能使用
函数变量、宿主回调或可挂起操作。投影使用冻结模块中精确匹配状态类型的入口；
调用方可来自兼容的另一版本，运行前按名称校验完整接收者、输入与结果契约，不能只凭相同槽数重解释值。
候选构造器仍须匹配目标域。冻结副本保留原模块，原域关闭后仍可读取旧值。
副本与动态元数据计入状态字节预算，不能靠快照绕过存储上限。
`read_snapshot`／`query_snapshot` 的结果独立封装到调用方值包，不引用冻结根；结果包计入调用
任务预算。投影始终使用冻结副本保留的模块，原域写入、代码发布或关闭不会改变投影来源；
投影失败不修改冻结根或在线状态，错误仍沿任务失败通道传播。

写目标可以是快照中的任意成员，与 include 顺序无关；必须提供该域的写能力。构造入口不能重复添加
同一个域；编辑入口允许多次编辑同一个候选，但只登记一次写目标。两者均不能扩展到快照之外。每个候选保留原始完整读取集合，未写入的第四、第五域
同样参与冲突、关闭与失败检查。构造及等待期间不改动活根；发布前预检全体候选，任何失败
都保持所有旧根和修订。成功后在同一次操作中替换全部写根，各推进一次修订，记录完整回执
后释放旧根；只读成员的修订不变。不自动重试，也不自动发现未登记的业务依赖。

冻结采用保留容器容量和清理描述的深复制，不调用用户 Clone，也不使用写时复制。
状态预算覆盖活根、所有冻结根、候选、复制与调用临时存储的同时峰值；复制失败清理所有部分副本。
投影快照 `snapshot_from`／`snapshot_pair` 只保存结果与凭据，不复制根。

`edit_snapshot`／`edit_candidate` 使用捕获时的代码、精确类型及受检同步可写入口，编辑结果须为 Unit。
选中冻结根的所有权直接移动，派生和后续编辑不再复制整个根；其余冻结根保留到包被丢弃或提交，
用于后续选择目标。提交时释放未选中的冻结存储，但其读取版本仍参与验证。编辑可跨任务挂起分步调用，
每次编辑本身同步完成，不开放 HR5 的迁移能力。跨模块版本的调用须与冻结模块中的命名编辑入口契约完整兼容；
实际仍用冻结模块的代码修改候选，不改动读取凭据。旧任务因此可在冲突后重新捕获并编辑兼容的新快照；
发布前捕获的候选在发布后提交仍会冲突。目标关闭、权限、类型或输入契约错误通过任务失败通道报告；
编辑运行时失败或预算耗尽清理整包，均不改变活根。编辑 API 用于冻结派生的包，构造候选继续使用
`candidate_set_from`／`candidate_set_add`。投影结果支持上述传递值，包括 String、Array 及其嵌套组合。

`Snapshot.value()` 等保存值读取继续为 `@suspends`：需要检查托管资源租借并按任务预算分配结果包，
不因数据已保存而绕过资源访问协议。拥有型冻结、跨根移动及分步编辑示例见
[state_domain_storage.jk](../tests/fixtures/state_domain_storage.jk)。

`SetCommitReceipt.wait()` 返回 `Result<Unit,CommitError>`。
`revision(ReadHandle<S>) -> Result<Option<UInt64>,RevisionError>` 查询本次提交保存的修订：
成功且属于写目标返回 `Ok(Some(revision))`，成功但不是写目标（含只读依赖）返回 `Ok(None)`；
未完成返回 `Err(Pending)`，提交失败返回 `Err(Failed(CommitError))`，跨执行器查询回执返回
`Err(InvalidAccess)`。状态与修订分开传递，完整 UInt64 范围可用，不再以 0 代替查询状态。`identity()` / `cancel()` 沿用已有回执规则；
发布后的取消、域关闭不会改写成功事实或保存的修订，回执存活期间仍占请求配额。

Rust 宿主另可使用 `queue_domain_access(&[DomainHandle], method, args)` 对 2–64 个参数执行一次
受检短操作。入口的连续引用参数声明读写模式，后续参数与结果为标量；由第一个域解析当前实现，
其余参与域须与该入口的对应引用类型结构兼容，
拒绝任意位置的可写别名。读取、候选发布与单域工作共用现有单线程 FIFO，没有部分持权等待、
并行读或绕行调度。源语言使用集合快照与候选 API 表达多域协调，不提供可变长度引用回调。
直接联合操作允许在可写根之间用受检移动／交换转移拥有值，调用结束后按实际拥有图归还各根。
只读图不可转出拥有值；失败恢复只读域，隔离并清理全部可写域，不提供写操作回滚。

三后端可执行换房示例见 [state_domain_many.jk](../tests/fixtures/state_domain_many.jk)：
同时写玩家、旧房间、新房间，房间规则作为只读第四域；规则变化使三份候选整体冲突。

## 有界请求准入

`joky/admission` 提供同一执行器内的活动请求名额。创建昂贵请求、捕获快照或构造候选之前
先取得许可，之后可跨挂起保留；许可不授予状态读写权限，也不持有活根引用。

| API | 契约 |
| --- | --- |
| `create(capacity: UInt64, max_waiters: UInt64) -> Pool` | 创建拥有者；capacity 必须大于 0，max_waiters 可以为 0 |
| `Pool.handle(&self) -> Handle` | 返回可复制的非拥有申请句柄；句柄不保持池开放 |
| `Pool.close(&self)` | 幂等关闭，拒绝新申请并唤醒全部等待者 |
| `Handle.try_acquire(self) -> Result<Permit, AcquireError>` | 不排队；满时返回 Full，关闭或句柄不属于当前执行器时返回 Closed |
| `Handle.acquire(self) -> Result<Permit, AcquireError>` | 有空位立即取得，否则 FIFO 等待；等待名额耗尽返回 WaitLimit，关闭返回 Closed |
| `Permit.release(self)` | 消费许可并同步归还一个名额 |

除 `Permit.release` 外，上表入口均为 `@suspends`，在宿主驱动任务内使用；`try_acquire`
不会因为容量不足而等待。Pool 和 Permit 为不可复制的拥有值。Pool 离开作用域或其任务
取消时自动关闭；Permit 离开作用域、任务失败或取消时自动归还，不要求显式 release。
AcquireError 包含 Full、Closed、WaitLimit；容量非法、整数溢出或内存预算不足是运行时错误。

等待只登记当前任务的唤醒信息，不为每个申请创建额外任务，也不轮询空队列。释放名额时
先为最早等待者预留，再通知其恢复，新申请不能抢走已预留名额。等待者取消后立即移除登记；
若已预留但尚未交付许可，取消会将名额转交下一位。预留尚未交付的申请仍占等待名额，直到
恢复收取或取消；`max_waiters=0` 表示容量不足时 acquire 立即返回 WaitLimit。

关闭会使尚未交付的等待申请返回 Closed，包括已经预留名额的申请；已经交付的 Permit
保持唯一释放责任，可以继续保留到原工作结束并安全释放。关闭不取消已准入业务，也不回滚
已经提交的状态；需要取消业务时由上层请求组负责。句柄身份不复用，旧句柄不能申请新池。

池元数据、预分配等待槽及每槽挂起上下文计入执行器共享状态字节预算
（Rust 宿主通过 `DomainLimits.max_state_bytes` 配置）；池和许可的语言资源包装计入所属
任务预算。所有等待槽在创建池时预留，配额不足在发布池之前拒绝；许可交付分配失败会归还
名额并继续唤醒队列，不留下悬空预留。

首版只限制活动名额；候选字节和域请求记录仍由原有配额独立检查，不预留它们。
不提供跨执行器申请、多池原子预约、Channel、单次应答或业务世代自动联动。
完整三后端示例见 [admission.jk](../tests/fixtures/admission.jk)。

## 域目录 `joky/domain`

域目录按 `UInt64` 业务 ID 或完整 `String` 名称查找状态域。`Directory` 唯一拥有目录存储，`DirectoryHandle`
是可复制、可通过 `Vm.call` 平面记录契约传递的访问能力。模块不因此获得可变全局状态；
AOT 服务作用域持有 Directory，把句柄传给 Script 或业务上下文即可。
目录可以包含不同状态类型，查找通过显式状态类型参数检查布局和访问权限。
普通 `insert` / `insert_read` 仅保存弱路由；`insert_owned` 消费域 Owner，将关闭责任交给目录。
拥有条目使状态保留到条目移除或目录关闭，无需挂起一个初始化任务来持有状态。

以下操作均为 `@suspends`，每次目录访问在一个运行时调用内完成，不等待容量。
删除、替换或关闭拥有条目时还会按域关闭协议取消关联工作并释放状态。

| API | 语义 |
| --- | --- |
| `domain.directory(capacity: UInt64) -> Directory` | 创建正容量的有界目录，预分配条目存储并计入执行器共享状态预算 |
| `Directory.handle(&self) -> DirectoryHandle` | 返回当前执行器内的非拥有能力，身份不复用 |
| `Directory.close(self)` | 关闭并释放目录及其拥有的域；离开所有者作用域也会关闭，普通弱条目的目标不受影响 |
| `DirectoryHandle.insert(key, WriteHandle<S>)` | 插入可写域；存活的同名键返回 Occupied，不覆盖 |
| `DirectoryHandle.insert_read(key, ReadHandle<S>)` | 插入只读域，不可通过查找提升为写权限 |
| `DirectoryHandle.insert_owned(key, Owner<S>)` | 消费唯一所有者并插入拥有型可写条目；成功后由目录关闭域，失败时关闭传入域 |
| `DirectoryHandle.replace(key, expected: ReadHandle<S>, target: WriteHandle<T>)` | 仅在当前条目指向 expected 域时替换，否则 Conflict |
| `DirectoryHandle.replace_read(key, expected: ReadHandle<S>, target: ReadHandle<T>)` | 条件替换为只读域 |
| `DirectoryHandle.remove(key, expected: ReadHandle<S>) -> Bool` | 仅删除仍指向 expected 域的条目；拥有条目同时关闭域，避免旧路由清理误删另一个域的新路由 |
| `domain.lookup::<S>(directory, key) -> Option<ReadHandle<S>>` | 检查存活与状态布局兼容性，返回只读句柄 |
| `domain.lookup_write::<S>(directory, key) -> Option<WriteHandle<S>>` | 同上，且要求注册的目标具有写权限 |

插入和替换返回 `Result<Unit, DirectoryError>`，错误有 `Closed`、`Full`、`Occupied`、
`InvalidTarget`、`Conflict`、`ResourceLimit`。关闭或来自其他执行器的目录视为 Closed；目标必须属于当前执行器且
存活、健康。关闭/失效域的旧条目在查找时移除，插入前也会统一清理，以回收未再查找条目的容量。

`insert_owned` 不返还失败的 Owner；无论结果如何，调用者都不能再次使用已移入的所有者。
同一个域只能有一个所有者，但可以另建弱路由。替换拥有条目为另一个域会关闭旧域，
新目标仍是弱路由；替换为同一域（包括收窄为只读）保留原关闭责任。
拥有条目的关闭会使所有指向该域的句柄失效，并取消所属请求，不只影响本目录内的路由。
目录本身仍是独占资源；`DirectoryHandle` 不延长目录寿命。

拥有条目不保存初始化 continuation 的代码。兼容发布可更新域的当前实现，
已结束初始化流程的旧模块可在其他持有者释放后退役。交接本身不执行代码发布：
旧流程在发布期间创建状态的情况仍需在对业务开放前完成相应的发布校验。

查找在目录关闭、跨执行器、键不存在、域关闭/隔离或缺少写权限时返回 None；目标存在但与
显式指定的 S 不兼容时产生 `TypeMismatch` 运行时错误，不返回错误类型的句柄。
S 必须满足单域状态根资格；查找不执行用户操作，不读取字段，也不要求声明投影函数。
兼容判断沿用域代码发布的记录名称、字段、布局和类型规则；代码热更新不改变目录身份和路由。
返回的域句柄仍受后续域操作的存活、类型、权限及代码版本检查，查找不延长其有效期。

```joky
import joky/domain
struct Room { members: Int32 }
fn open(n: Int32) -> Room { Room { members: n } }
fn count(room: &Room) -> Int32 { room.members }
fn install(directory: domain.DirectoryHandle) @suspends {
    directory.insert_owned(1001, domain.create(open, 3))!
}
fn main() @suspends {
    let rooms = domain.directory(1024)
    let directory = rooms.handle()
    install(directory)
    match domain.lookup::<Room>(directory, 1001) {
        Some(handle) => { println(domain.read_from(handle, count).unwrap()) }
        None => { println("room unavailable") }
    }
}
```

DirectoryHandle 允许持有者修改整个目录，宜按业务权限拆分目录。条件替换/删除比较的是域身份，
不是连接会话或每次绑定的世代；同一域 A→B→A 后，旧 A 句柄仍满足身份比较。需要会话世代隔离时
应在业务路由状态中记录并验证会话身份。重绑定不会撤销此前查到的、仍然存活的域句柄。

目录变更即时生效，不随候选提交成功或失败回滚，也不自动成为候选读取凭据。如果房间成员变更与
路由变化必须作为同一事务提交，应把权威路由关系放在状态域中并参与联合验证；目录仅作为查找入口。
当前不提供泛型键、枚举、自动创建域、隐式模块目录或 Context/配置快照 API。
完整路由、权限、销毁与替换示例见[目录测试](../tests/fixtures/directory.jk)。

## 定时域调用 `joky/domain`

`Timer` 唯一拥有一个执行器内定时器，`TimerHandle` 是可复制、不保活所有者的平面记录。
AOT 可以持有 Timer，把句柄交给 Script 登记业务操作。登记只捕获目标域、具名入口、受检
签名及有界传递值输入，不捕获闭包、域根或 Script 模块。所有者退出作用域即取消。

| API（均为 `@suspends`） | 行为 |
| --- | --- |
| `domain.timer() -> Timer` | 创建 Idle 定时器，元数据计入执行器共享状态预算 |
| `Timer.handle(&self) -> TimerHandle` | 取得当前执行器的弱能力 |
| `Timer.close(self)` | 关闭、取消排队调用并释放所有者 |
| `domain.after<S,A>(timer: TimerHandle, target: WriteHandle<S>, duration: Duration, operation: fn(&mut S,A)->Unit, input: A) -> Result<Unit,TimerError>` | 登记一次调用，延迟非负；`0ns` 表示排队执行，不在登记期间调用 |
| `domain.every<S,A>(timer: TimerHandle, target: WriteHandle<S>, duration: Duration, operation: fn(&mut S,A)->Unit, input: A) -> Result<Unit,TimerError>` | 登记周期调用，间隔必须大于 `0ns`，第一次在一个间隔后到期 |
| `TimerHandle.cancel(self)` | 取消尚未开始的调用，Active 变为 Cancelled；其他终态不变 |
| `TimerHandle.status(self) -> TimerStatus` | 观察 Idle / Active / Completed / Cancelled / Closed / InvalidAccess / ResourceLimit / Failed |

操作必须是编译器受检的同步域写入口，A 支持上述有界传递值，结果为 Unit；
不允许宿主调用、闭包或挂起。空记录与嵌套 Unit 也遵循同一资格及计数限制。
输入表达式只求值一次。Copy 输入保存独立副本；String／Array 拥有值按值移动，需保留原值时显式构造副本。
每次调用使用同一份保存值，不保留操作内对输入副本的修改，也不自动计算实际经过时间。业务需要 dt 时自行选择固定步长或显式建模时间。
时长支持纳秒精度；周期为零或无法表示单调截止时间时返回 InvalidDelay。
时钟是登记所在执行器的单调 Clock：普通运行使用真实单调时间，嵌入宿主可用模拟时钟控制暂停。
不提供每个定时器单独选择时钟、持久化或重启恢复。

每个 Active 定时器最多有一个待处理短调用，完成后才安排下次到期。周期以本次登记的节拍为准，
下一截止时间严格晚于完成处理时的当前时刻；跳过错过的节拍，不补发积压。协作式调度不能保证
准时或抢占长操作。状态轮询不会自行等待，确需循环观察时应使用 `task.yield_now()` 让出执行权。

TimerError 包含 Closed、Busy、InvalidDelay、InvalidAccess、ResourceLimit。正在使用的定时器
返回 Busy，不隐式替换原登记。Completed、Cancelled、InvalidAccess、ResourceLimit、Failed
可在旧调度任务清理后重新登记；关闭不可重开。取消若发生在当前调度栈中，清理完成前仍返回 Busy。
未知、跨执行器或已销毁的句柄查询为 Closed。登记失败不改动原定时器状态。

每次到期及排队调用开始前都核对当前代码的签名；兼容发布后的下一次调用执行新代码。
入口删除或签名不兼容令定时器终止为 InvalidAccess，不修改域；配额不足终止为 ResourceLimit，
不自动重试。域关闭取消其定时器并产生 Closed；写操作失败沿用域隔离规则，定时器终止为 Failed。
已经开始的同步调用运行到返回或失败，取消不回滚其状态变更；一次调用成功后取消也不撤销修订。

Timer 登记/取消即时生效，不参与候选事务。tick 是普通短域写操作，不自动附带出站消息；
需要状态与消息一起发布时，业务仍须通过候选与出站信箱提交。执行器 task 数、共享状态预算和
每次到期的请求数/字节额度共同约束资源。保存的记录位槽计入共享状态预算，排队副本另计入请求字节额度；
完成、取消、关闭和失败均释放保存值与排队副本。调用方值包分配失败沿任务错误通道传播，
登记预算不足返回 `TimerError.ResourceLimit`，到期时请求准入不足则终止为 `TimerStatus.ResourceLimit`。
完整示例见[标量定时器测试](../tests/fixtures/domain_timers.jk)和
[记录定时器测试](../tests/fixtures/domain_timer_values.jk)。

### 周期声明 `#every`

`#every(1s)` 标注 `#state` 类型的固有方法，声明一秒周期。方法必须是非泛型、
同步、无宿主调用的受检域写操作，只接受 `&mut self`，返回 Unit。尚不支持额外输入、dt、
泛型 impl、trait 方法或顶层函数。配置从状态字段读取；普通方法调用仍正常执行一次方法体。
属性参数须为一个正 Duration 字面量，例如 `#every(250us)`、`#every(1.5s)`；精确存储为 UInt64 纳秒。
不接受无单位整数、零、负值、常量名或运行时表达式，
不得重复或与其他方法属性组合。即使没有创建实例，也会检查声明资格。

每个状态域实例创建成功时自动登记该类型的全部周期方法，由状态域拥有登记；
无需创建 Timer 或手动调用 schedule。普通结构体值、快照、候选及迁移中间状态不启动任务。
模块加载本身不启动任务。首次在一个周期后到期，沿用上文的节拍跳过、同域串行执行和写失败隔离规则。
Owner 销毁、显式关闭或域隔离会取消相应任务；自动调度仍需宿主驱动执行器，没有独立后台线程。
Parallel 模式下，到期 tick 与 `when (mut handle)` 申请同一个域的独占写权限。不同域的 tick 可以在不同 worker 同时执行，同域的 tick 和其他写入按授权顺序执行。每个登记最多有一个待执行或执行中的 tick，遇到延迟时跳到原节拍上晚于当前时间的下一次到期。域关闭会撤销排队的 tick，已授权的 tick 也无法在关闭后发布修改。
实际写法见[周期声明测试](../tests/fixtures/domain_every.jk)和[双域并行示例](../tests/fixtures/parallel_every.jk)。

兼容代码发布会同时更新周期声明：只改方法体时保留原节拍，排队 tick 兼容晚绑定到新版实现；
新增方法自动启动；删除属性或方法会取消其登记及排队 tick；改名视作删除旧方法并新增方法。
改变周期会取消旧登记和排队 tick，按发布时钟重新计时。迁移候选在成功发布前没有周期任务，
发布时用新状态类型的声明重新建立调度；批量迁移和不改 schema 的代码发布也整批处理。

创建和发布均先准备全部新任务，再安装状态与调度。失败时创建不留下实例，发布则保留原代码、
状态和周期登记。准备阶段的新旧任务同时计入峰值资源预算，预算不足不会先取消旧任务腾位置。
已经终止的登记不会因只改方法体而自动重试；改变周期或删除后重新添加声明会建立新登记。

`domain.periodic_status<S>(target: ReadHandle<S>, method: String) @suspends -> TimerStatus`
按方法短名查询，例如 `domain.periodic_status(room.read_handle(), "tick")`。
Active 表示正在调度；到期准入不足报告 ResourceLimit，写失败报告 Failed；关闭报告 Closed，
不存在该周期方法报告 InvalidAccess。查询不推进 tick、不授予写权限，也不重新启动任务。
Rust 宿主使用 `VmEngine::domain_periodic_status(handle, method)` 和 `joky::vm::PeriodicStatus`。
需要动态间隔、输入或独立取消控制时继续使用显式 Timer 与 `domain.after/every`。

## 提交式出站信箱 `joky/outbox`

信箱保存独立的 `Array<UInt8>` 消息，用于连接写出任务。长期所有者 `Mailbox` 由连接作用域
持有，`Handle` 是不保活信箱的复制句柄；它可以作为 HR2 平面记录参数传给 Script。句柄身份
在进程内不复用，操作只查当前执行器的注册表；旧句柄不会指向重建的连接。句柄也具备显式
关闭能力，不能把它当作跨进程连接 ID。

| API（除 `identity`／`send` 外均为 `@suspends`） | 行为 |
| --- | --- |
| `outbox.create(messages: UInt64, bytes: UInt64) -> Mailbox` | 创建数量与有效载荷字节双限额的 Reject FIFO；数量必须大于 0，允许零字节容量 |
| `outbox.create_with_policy(messages, bytes, overflow: Overflow) -> Mailbox` | 显式指定 Reject 或 Disconnect(control) 策略 |
| `Mailbox.handle(&self) -> Handle` | 返回弱句柄 |
| `Handle.identity(&self) -> UInt64` | 返回不复用的身份，用于匹配提交失败的目标 |
| `Handle.send(&self, bytes: &Array<UInt8>)` | 在当前 `when` 内暂存消息，等价于 `outbox.emit`；普通同步写入不允许调用 |
| `Handle.close(&self)` | 等价于 `outbox.close` |
| `Handle.seal(&self)` | 幂等停止入队，保留已提交的消息并唤醒接收方；排空后 receive 返回 None，不关闭关联 control |
| `Mailbox.receive(&mut self) -> Option<Array<UInt8>>` | 取出一条消息并立即归还数量与字节容量；未封口的空队列挂起并注册唤醒；关闭或封口且排空后返回 None，空消息返回 Some(empty) |
| `outbox.close(handle: Handle)` | 幂等关闭，丢弃队列中的消息并唤醒接收方；Mailbox 析构也会关闭 |
| `outbox.batch(messages: UInt64, bytes: UInt64) -> Batch` | 创建暂存批次；按给定消息数预分配，无固定条数上限，允许零条空批次；字节上限独立于信箱上限 |
| `outbox.stage(batch: &mut Batch, target: Handle, bytes: Array<UInt8>) -> Result<Unit, StageError>` | 消费输入数组，复制到批次独立存储；不发送、不等待队列容量 |

`StageError` 为 Full 或 Closed。一次暂存失败会使整个批次失效，之后不能提交成功；即使忽略
返回错误，也不会只发布此前暂存的消息。Reject 的失效或其他执行器目标视为 Closed；
Disconnect 的不可用目标只丢弃消息，句柄仍不授予其他执行器的访问权。批次资源
本身跨执行器使用则报运行时错误。分配失败也走运行时错误通道。所有暂存字节、排队消息和
预分配的队列/批次元数据纳入当前执行器的 `DomainLimits.max_state_bytes`，任务侧资源包装
另计 arena 配额；不把消息挂在永久任务 arena 上。

`when` 块可以用 `outbox.emit` 登记消息。使用显式快照与候选时，可将批次附在候选上随提交发布。

```joky
import joky/domain
import joky/outbox
import joky/array.{type Array}

struct State { count: Int32 }
fn make(n: Int32) -> State { State { count: n } }
fn read(s: &State) -> Int32 { s.count }

fn update(h: domain.WriteHandle<State>, target: outbox.Handle) @suspends -> domain.CommitReceipt {
    let snapshot = domain.snapshot_from(h.read_only(), read)
    let next = domain.candidate_from(snapshot, h, make, 42)
    var payload = Array.new::<UInt8>()
    payload.push(42)
    var messages = outbox.batch(1, 4096)
    let _ = outbox.stage(&mut messages, target, payload)
    domain.commit_to(h, next.with_outbox(messages))
}
```

`Candidate<S>`、`CandidatePair<S,T>` 与 `CandidateSet` 均提供 `.with_outbox(batch)`，
消费候选与 Batch，返回附带消息的同类型候选，然后调用对应的 commit/commit_before API。
每个候选或候选集合只接受一个批次；给单候选附加后再扩展为双候选时，批次随整个提交保留。
批次可含多个目标，同一目标的消息按暂存顺序发布。

`Overflow` 提供 `Reject` 与 `Disconnect(control: Handle)`。控制信箱必须是当前执行器中
仍打开的 Reject 信箱；连接作用域持有其所有者，输出信箱只保存弱关联，不延长它的生命周期。
显式关闭或销毁 Disconnect 信箱也会关闭其控制信箱。多个输出可关联同一控制信箱，关闭其中
任意一个即停止共同的接收方。
`seal()` 只封口，不清空消息、不关闭 control。Reject 封口后拒绝提交并返回 OutboxClosed；
Disconnect 封口后丢弃新消息，但保留原队列继续排空，不触发溢出或控制关闭。
之后仍可用 close 或所有者析构立即丢弃剩余消息。

提交先验证完整读取凭据、代码版本、截止时间和状态生命周期，再汇总同一目标的消息数和字节数：

- `Reject` 保持状态与全部目标消息联合入队的保证：目标关闭或封口返回 `OutboxClosed`，容量不足返回
  `OutboxFull`；显式 Batch 曾暂存溢出也返回 `OutboxFull`。拒绝时所有根、消息和溢出处理均不发布。
- `Disconnect` 的目标满、关闭或所有者已销毁，不拒绝提交。本次提交发往该目标的消息全部丢弃，
  未封口且仍存活的目标标记溢出并关闭，丢弃旧排队消息，同时关闭关联的 control 信箱。其他目标照常投递。
  这明确放宽为“状态已提交，部分收件人未收到本次消息”，不允许同一目标只收到本批的一部分。
- 混合批次必须先通过全部 Reject 检查，才允许投递或断开任何目标。control 的关闭不发送通知消息，
  不占容量，也不分配资源；即使 control 已满，关闭也会丢弃其消息并唤醒等待者。
  同批次若还向 control 发送消息，关闭优先，消息不会留在已关闭的 control 中。

显式候选提交在全部验证通过后一起发布根、消息、溢出状态与回执。验证失败或提交前取消会丢弃候选与消息。

`when` 原地写入，块体正常返回（包括业务 `Err`）后发布已登记的消息。运行时错误或 Reject 队列拒收会丢弃整批消息，
并隔离本次声明可写的域。消息条数和字节数受 `DomainLimits` 限制，达到批次上限后再登记会使操作失败。
Local 在同一轮次检查与发布，Parallel 由协调线程完成这两步。两种模式下，发布后取消都保留已生效的修改与消息。

三种回执都提供 `failed_outbox(&self) @suspends -> Option<UInt64>`：在 `wait()` 返回
OutboxFull／OutboxClosed 后，Some(identity) 指出本次检查遇到的一个失败目标，可与
`Handle.identity()` 比较。它是该次拒绝的历史事实，接收释放容量、关闭邮箱或迟到取消不会
改变它；不会重新检查邮箱，也不保活邮箱。批次自身的消息数／字节上限溢出没有失败邮箱，
返回 None；尚未完成、成功提交或因非邮箱原因拒绝也返回 None。多个目标失败时不保证一次
列出全部，调用方处理目标后应重新准备并提交。暂存阶段的 Closed 同样保留失败目标。

批次元数据大小计算检查整数溢出，预分配或预算不足仍报告运行时错误；取消固定条数上限
不取消存储预算。容量只由信箱在入队、出队和关闭时管理，业务状态无需维护另一份发送额度。

等待提交前丢弃候选或取消未完成回执，会清理消息批次；取消已经提交的回执不会撤销消息。
接收只出队一次；取消可能丢弃已经出队、尚未写完的消息。出队后字节所有权归接收任务，
信箱关闭不会回滚在途网络发送。Reject 保证内存中的联合发布，Disconnect 允许丢弃目标整批消息；两者均不保证网络送达或 exactly-once。
写出任务可直接把收到的数组交给 `TcpWriter.write_all`，完整示例见
[出站信箱 TCP 测试](../tests/fixtures/outbox_tcp.jk)。

## Rust 宿主驱动任务

`runtime::executor::HostExecutor` 提供非阻塞推进；完整实例示例见
[host_tasks.rs](../examples/host_tasks.rs)，运行 `cargo run --example host_tasks`。
不增加脚本关键字，任务内部继续使用 `join`、`race`、`scope` 和 `branch`。

- `VmEngine::prepare_async(name, &[InstanceValue])` 验证精确标量签名并准备根任务，不执行用户代码。
  支持混合数值、Bool、Rune、Unit 参数与标量结果；Unit 参数仍显式传入，并保留既有 CPS 占位槽。
  不接受引用、拥有输入或引用结果。原有 `call_async*` 保持首次调用即推进的行为。
- `HostExecutor::new(clock, max_tasks)` 接受 `Rc<dyn Clock>`；`Clock::now()` 返回单调前进的 Instant；只有声明
  `allows_blocking_wait()` 的真实单调时钟能使用阻塞等待，SystemClock 已声明，虚拟时钟默认拒绝。
  执行器可 Clone，副本共享同一任务表、状态域和额度；最后一个副本释放时停止剩余任务。
  默认执行器使用系统时钟、4096 个活根限额。自定义时钟可暂停；`sleep` 使用当前执行器时钟。
  用 `TaskGroup::new()` 建组，`spawn(&group, task)` 登记任务。组首次使用后绑定一个执行器。
- `poll(max_polls)` 只推进本次就绪快照，每个根至多一次，按 FIFO 就绪顺序执行。
  返回 `PollReport`：实际轮询数、已释放任务资源的完成结果、是否仍有就绪工作、最近截止时间。
  结果是标量原始位；失败保留结构化 Error。终态自动移出，执行器不积累历史结果。
- 宿主挂起回调中用 `current_waker()` 取得 `TaskWaker`；事件结果发布后调用 `wake()`。
  令牌可跨线程，只登记就绪，不执行脚本；重复通知合并，根任务取消/完成后的迟到通知无效。
  宿主仍须履行同步 stop 契约。一个根中任意分支的事件可使同根其他 Pending host 再次被询问，
  宿主轮询必须幂等，不能重放已经完成的操作。
- `cancel(id)` 取消一个根及其结构化后代；`cancel_group(&group)` 永久关闭组并取消全部根。
  同组首次失败也关闭组、取消尚未推进的兄弟根。不同组互不影响。
  执行中重入取消延迟到当前 poll 返回；组取消返回 false 表示尚有活跃 poll/stop，或组属于其他执行器。
  外部取消通常同步完成，销毁执行器会取消全部任务。

宿主自己决定每帧、事件到达或截止时间到达时调用 poll；poll 不休眠或启动后台线程，
它使用内置 Mio Reactor 有界收取 I/O 就绪。`wait()` 可阻塞等待最近截止时间、I/O 或
保留的 TaskWaker，返回后再 poll；虚拟时钟继续由宿主非阻塞推进。
未知外部等待安静保持 Pending，只有通知才再次就绪。`max_polls` 是根轮询额度，不是毫秒限制；
一个根可执行多个分支或长 native 调用。解释器的指令切片可补充限制，不能抢占 native 回调。
已启动任务可被接管，但注入时钟及捕获首次唤醒应使用 `prepare_async`，避免首次 poll 发生在执行器之外。

实例所属任务使用以下 VM API：

| API | 契约 |
| --- | --- |
| `configure_tasks(clock, max_tasks)` | 无活任务时配置 VM 执行器；max_tasks 必须大于零 |
| `spawn_instance_task(id, name, args)` | 从该实例绑定的模块准备标量根，检查 Ready 状态；不执行脚本 |
| `spawn_instance_task_with_limits(id, name, args, limits)` | 解释器专用：覆盖该任务的生命周期/切片限额，短 State 访问仍使用 VM 同步限额 |
| `current_instance_id()` | 任务推进、任务析构和 State 清理期间的所属身份；不持有 State 借用，其他上下文返回 None |
| `poll_tasks(max_polls)` | 零等待收取有界 I/O 事件并推进就绪实例任务；禁止递归推进或在同步实例调用中推进 |
| `wait_tasks()` | 等待 I/O、外部唤醒或最近截止时间；不运行脚本，返回后再 poll_tasks；逐帧宿主只用 poll |
| `cancel_instance_task(task_id)` | 取消一个根，保留实例可用状态 |
| `instance_task_count()` | 当前登记的根数，不含结构化子任务 |
| `call_current_instance(method, args)` | 仅在实例任务的同步 host 适配器中调用所属实例的受检方法 |

`call_current_instance` 的身份由执行上下文提供，脚本不能构造 State 指针；只调用同步、
已证明接收者借用不逃逸的同名义类型入口。返回标量，不保留借用；等待期间实例为 Ready，可通过
正常 `call_instance` 更新。适配器须用 `runtime::error::record_error` 把调用错误传回运行时，并立即返回；示例展示了这个约定。
同实例重入仍拒绝；旧实例的新旧任务均使用它绑定的旧代码版本。

实例任务首次失败使该实例 Failed，取消其其他根；State 在任务 stop 后释放。
`close_instance` 立即使身份失效并禁止新工作，先取消/stop 所属任务，清理任务临时资源，再析构 State。
执行中关闭会保留状态至当前 poll 或同步方法退出；迟到唤醒不能触达新实例。VM 销毁遵守相同顺序。
异步任务的临时 arena 与实例额度仍分开，执行器根数限额不代表 RSS 或所有后代的总内存限额。

JIT、解释器和 AOT 共用执行器。Rust AOT 宿主可用 unsafe `Continuation::from_native` 包装
未运行的生成入口及完整 CpsFrame，必须保持代码存活，并让生成对象与宿主链接同一份运行时。
目前未提供 C 执行器封装；Godot 的帧、信号和游戏/真实时间适配见
[Godot G2 用法](../integrations/godot/README.md#g2-异步任务)。

## Script 入口预检与共享模块

`Vm.require<A,R>(name: String) @suspends -> Result<vm.Entry<A,R>, LoadError>` 登记必需的完整入口契约。
建议在首次加载前登记所有宿主入口；已加载时还会先检查当前版本，失败不改变已登记契约。
后续 load／publish 必须同时满足全部登记项：入口存在、一个输入、挂起约定、完整输入和结果 schema。
不兼容版本返回 `LoadErrorKind.Incompatible`，当前入口和域代码均不改变；重复同一契约允许，
同名但不同的契约拒绝。普通调用仍检查实际契约，未登记的入口也可以按原有规则调用。

成功返回的 `Entry<A,R>` 保存私有入口名，调用 `entry.call(&engine, input)` 或
`entry.try_call(&engine, input)` 时无需再次填写名称和类型参数，分别返回 R 与 `Result<R, CallError>`。
Entry 是可跨挂起保留的拥有值，不持有 VM、不固定代码版本；调用时显式选择 VM，仍校验该 VM
当前入口的完整签名。它可以用于另一 VM，但不代替对该 VM 的 require 登记；不兼容调用正常拒绝。
兼容发布后同一 Entry 调用新实现，失败发布保留旧实现。

`Vm.module_source(name: String, source: String)` 和 `Vm.module_file(name: String, path: String)`
均为挂起方法，返回 `Result<Unit, LoadError>`，为后续编译提供显式依赖快照。
前者不执行文件 I/O；后者沿现有文件能力读取并关闭文件。模块名使用用户导入路径规则，
不允许覆盖 `joky`。更换依赖快照不改变运行中的代码，只有下次成功 load／publish 才使用它；
依赖文件也不会在每次调用或发布时自动重读。源 VM 的 load_source 不搜索磁盘。

宿主与脚本可导入同一个契约文件，见 `examples/chat/contract.jk`：宿主先用 module_file
登记该源文件，再用 require_contract 登记三个入口并返回类型化入口表。每次操作固定选中的实现；源 Script 的
publish 还检查上一版具名 when／句柄方法的身份与完整捕获契约，以及全部仍存活的域 schema。
删掉具名操作、改变其访问／捕获／返回契约或遗漏活域类型都拒绝整个发布。匿名 when 仍只属于
创建它的版本，不提供跨版本晚绑定。底层 Rust publish_domain_code 仍保留按匹配类型选择的规则。

## 类型化 Script 调用 `Vm.call<A, R>`

`Vm.call<A, R>(&self, name: String, input: A) @suspends -> R`
在当前执行器上调用最近成功加载模块中的 `fn(A) @suspends -> R`。加载、兼容域代码发布和
显式关闭仍使用 `joky/vm`；不需要在业务侧编写 Rust 宿主。

```joky
import joky/vm

struct Request { player: UInt64, action: Int32 }
struct Reply { accepted: Bool, revision: UInt64 }

fn dispatch(h: &vm.Vm, request: Request) @suspends -> Reply {
    h.call::<Request, Reply>("handle_message", request)
}
```

`Vm.try_call<A, R>(&self, name: String, input: A) @suspends -> Result<R, vm.CallError>`
使用相同契约，显式处理调用边界内的失败：`Unavailable` 表示 VM／执行器不可用，
`Incompatible` 表示入口缺失或类型不符，`Failed` 表示执行、分配或结果传递失败。
失败先清理子 continuation、局部资源和错误通道，再返回 Err；之后可继续调用同一 VM。
子调用已经完成的外部效果不会回滚。业务返回 Result 时，成功调用仍得到 `Ok(业务结果)`。
输入打包和返回值解包在此边界之外，其失败仍传播给调用任务；父任务取消仍取消整个子调用，
不转换为业务 Err。原有 `call` 继续沿运行时错误通道传播失败。

Script 应声明同名、同字段契约的 Request/Reply，以及 `handle_message` 入口。A/R 分别支持
全部整数宽度、Float32/Float64、Bool、Rune、Unit、String、Array，以及由它们和元组、具体记录、枚举
嵌套组成的值，包括 `Option<String>`、`Array<Pair<String>>` 和业务 `Result<T,E>`。64 结构项／64 头部槽／8 层限制与
[域操作传递值载荷](#构造与短操作的传递值载荷)相同；所有分支和具体类型参数都要检查。
这些类型结构限制不限制字符串字节数或数组元素数，实际存储仍受现有运行时预算约束。
Map、引用、原始指针和资源所有者不能传递；双方递归检查存储资格，包括数组元素。
普通 `Context` 记录可组合目录、信箱与定时器
的复制句柄；这些句柄仍不保活对应资源，资源由宿主持有。

调用方编译时检查可桥接类型，运行时在执行目标代码前比较完整入口契约：一个输入、
`@suspends`、输入/输出类型；记录还比较类型名、字段名及顺序、每个字段的类型、可见性与
repr(C) 属性与具体类型参数；枚举比较名义名称、具体参数、分支名称／顺序和载荷契约，
元组比较元素数量、顺序和类型，嵌套逐层比较。
跨加载的内部名义 ID 不参与比较，布局相同但名称、分支顺序或载荷类型不同仍拒绝。
纯值逐标量复制；String 与 Array 按值序列化，在接收方建立独立拥有值，不传递 Buffer 或记录地址。
输入按值消费，需要保留时先 clone；数组只传递有效元素，容量不保留。结果在 VM 关闭后仍可使用。
含拥有型聚合值的源文件入口可通过该方法调用，不因此开放普通 C/Rust 宿主 ABI。
签名不符为 InvalidCall、入口缺失为 NotFound，
通过当前任务的运行时错误通道传播。

挂起调用
继续使用启动模块，新调用使用当前模块。结果在子流程清理后交付，取消同时回收桥接包；
取消借用它的子调用不关闭外层拥有者；拥有者所在任务被取消时自动关闭 VM。
加载编译仍为同步操作。语言侧调用统一使用该方法，原 `joky/script` 模块和
`vm.call_async_int32` 自由函数已移除。

## 内置标准库 `joky/vm`

直接在 Joky 程序中创建 VM、加载源码并调用函数：

```joky
import joky/io.{println}

import joky/vm

fn main() -> Int32 {
    let engine: vm.Vm = vm.Vm.new()
    let source = "fn add(x: Int32, y: Int32) -> Int32 {{ x + y }}"
    let name = "add"
    vm.load_source(engine, &source)
    println(vm.call_int32_2(engine, &name, 20, 22))
    vm.close(engine)
}
```

`vm.load_source` / `reload_source` 的源码、`register_int32_N` / `call_int32_N` 的名称均使用 `&String`。
`vm.call_int32_0/1/2` 分别接收 VM 借用、借用函数名和零到两个 Int32 参数。目标函数必须同步返回 Int32，
调用前检查完整签名。源码字符串中的字面花括号使用 `{{` / `}}` 转义。
`vm.Vm.interpreter()` 创建不生成机器码的解释器 VM；构建时的依赖仍见架构说明。
当前原生模块中的同步 Int32 函数可以作为宿主函数注册：

```joky
fn host_add(a: Int32, b: Int32) -> Int32 { a + b }
let name = "host_add"
let status = vm.register_int32_2(engine, &name, host_add)
```

`vm.register_int32_0/1/2` 分别支持零到两个 `Int32` 参数；被加载的源码用同名 `extern fn` 声明即可调用。
此特殊注册语法的函数名必须来自 JIT/AOT 原生代码；解释器函数不能转换成原生指针。
它与语言内函数值分开：后者支持三个后端，但不能传给此原生注册接口。
目标 VM 可以使用 JIT 或解释器，Rust 宿主也可以向两者注册受支持的原生函数。
注册和已加载的调用模块都会保留 JIT 代码所有权；替换注册只影响后续加载，
已有模块及 continuation 仍可调用旧入口。

| 接口 | 返回值与行为 |
|------|--------------|
| `vm.Vm.new()` | 创建默认 JIT `vm.Vm` |
| `vm.Vm.interpreter()` | 创建解释器 `vm.Vm` |
| `value.share()` | 挂起方法，创建共享同一 VM 控制身份的拥有句柄 |
| `vm.close(value)` / `value.close()` | 消费当前句柄并关闭同一身份的全部别名，正常返回 0；其他别名后续调用失败 |
| `vm.load_source(handle, source)` | 加载源码，成功返回 0，失败返回 1 |
| `vm.reload_source(handle, source)` | 替换模块，失败保留旧代码，状态码同上 |
| `vm.register_int32_0/1/2(handle, name, function)` | 注册当前模块中的同步 Int32 函数，成功返回 0 |
| `vm.call_int32_0/1/2(handle, name, ...)` | 返回函数结果；失败返回 0，并设置错误 |
| `handle.call::<A, R>(name: String, input: A) @suspends -> R` | 以当前执行器推进 `fn(A) @suspends -> R` 子流程，支持上述纯值契约；失败走当前任务的运行时错误通道 |
| `vm.module_count(handle) -> Int32` | 当前入口及仍被持有的历史已加载模块数量；未加载为 0，失败 -1 并设置错误 |
| `vm.print_modules(handle) -> Int32` | 向 stderr 按版本输出模块及已识别持有者，返回模块数；失败 -1 并设置错误 |
| `vm.publish_domain_code(handle) -> Int32` | 在该句柄绑定的当前执行器上发布兼容域代码，返回切换数量；失败返回 -1 并设置错误 |
| `vm.domain_schema(handle) -> UInt64` | 返回该 Script 唯一存活状态域的 schema 身份；失败返回 0 |
| `vm.prepare_migration(handle, schema: UInt64, source: &String, method: &String) -> Int32` | 暂存新模块并构造独立迁移候选；成功 0，失败 1 |
| `vm.begin_migration(handle, schema: UInt64, source: &String, start: &String, advance: &String) -> Int32` | 创建分步迁移候选；成功 0，失败 1 |
| `vm.step_migration(handle, budget: UInt64) -> Int32` | 推进一个同步批次；0 已完成，1 仍需推进，-1 失败；budget 必须大于 0 |
| `vm.begin_migration_batch(handle, source: &String) -> Int32` | 捕获该 Script 的完整域集合并暂存新模块；成功 0，失败 1 |
| `vm.stage_migration(handle, start: &String, advance: &String) -> Int32` | 为 start 返回类型的全部域实例构造候选；advance 为空表示同步完成，否则指定分步函数；成功 0，失败 1 |
| `vm.publish_migration(handle) -> Int32` | 校验后一起切换域根、类型和 Script 入口；成功 0，失败 1 |
| `vm.cancel_migration(handle) -> Int32` | 释放尚未发布的候选；有效句柄即使没有候选也返回 0，非法句柄返回 1 |
| `vm.error_code()` | 当前线程最近一次同步 VM 操作的状态：0 成功，1 失败 |
| `vm.print_error()` | 将最近一次错误写到 stderr |

同步操作开始前清除上次错误，两个错误查询接口不清除错误；异步调用的失败沿 CPS 传播，
不通过线程级 `vm.error_code()` 交付结果。
同步调用结果为 0 时，通过 `vm.error_code()` 区分正常结果与失败；应在下一次同步操作前查询。
`vm.Vm` 是源码库声明的拥有型记录，内部 `vm.Owner` 与 TCP owner 共用 Resource 存储。
它不能隐式复制，移动转移所有权；`share()` 显式增加拥有句柄。作用域退出、提前返回、
运行失败与任务取消释放当前句柄，最后一个句柄释放时自动关闭 VM。
除消费型 close 外，各操作接受 `&vm.Vm`；同步函数允许隐式借用，`Vm.call` 使用共享方法接收者。
多个共享借用允许挂起调用与加载/重载并行；借用存活期间不能移动或关闭拥有者。
底层 VM 仍绑定创建线程，Rust/C 的数值句柄接口保持原有显式关闭协议。
模块与成员别名见[导入与 prelude](#导入与-prelude)。Joky 内的 `vm.load_source` 不隐式搜索文件，
显式依赖快照使用 `Vm.module_source`／`module_file` 或 Rust API；同步 `Int32` 宿主函数可通过 `vm.register_int32_0/1/2` 注册。

`Vm.call` 的名称是拥有型 String，不跨模块保留业务借用。首次异步调用或发布将句柄
绑定当前执行器，此后从另一执行器或原执行器销毁后调用均拒绝。Local 不创建额外事件循环；
Parallel 通过任务树的唯一控制执行器执行这些调用。
Script 使用宿主的时钟、唤醒和域注册表，调用帧在完成、失败或取消时清理子 continuation。
关闭 VM 后挂起调用在下一次推进或取消时清理；取消某次借用调用不会关闭外层 VM 拥有者。
已有流程保留启动模块，新调用使用最近成功加载的模块。加载和编译仍是同步操作。

模块诊断不需要正在执行的任务，也不会首次绑定执行器。`module_count` 与 `print_modules`
只观察该句柄成功安装过的模块，不包括尚未发布的迁移暂存模块。输出字段为句柄内的 `module`
版本、`current`、`references`（观察时强引用数）、`script_calls`、`domains`、`domain_tasks`、
`queued`、`results`（已完成未领取）、`migrations`。分类计数不等于 Rc 引用数；已交给流程的
快照／候选、宿主函数注册等额外引用当前不逐对象归因。模块历史、调用观察均不保活代码，
旧版本最后一个持有者释放后从下一次查询消失；字段不表示字节数或 RSS。

语言侧 `publish_domain_code` 只选择该 VM 句柄曾加载且仍存活的模块所拥有的域，其他 Script
或 AOT 宿主中同名状态不受影响；仅加载不发布不会替换域代码。跨版本布局与调用兼容规则同
前述状态域接口。标量范围与验收见[热更新计划](aot-script-hot-reload.md#61-hr2-标量异步探针已实现)。

### 文件加载与原子兼容发布

`Vm` 提供返回 `Result` 的便利方法；以下方法均为 `@suspends`，接受拥有型 `String`：

| 方法 | 返回值与行为 |
| --- | --- |
| `engine.load_source(source)` | `Result<Unit, vm.LoadError>`；成功替换当前 Script 入口，已有状态域继续使用其原代码 |
| `engine.load_file(path)` | 同上；使用调用任务的文件服务读取完整 UTF-8 源码，并在编译前关闭文件 |
| `engine.publish_source(source)` | `Result<UInt64, vm.LoadError>`；编译暂存模块，校验并一起切换当前 Script 入口与所属兼容域的代码，返回切换域数 |
| `engine.publish_file(path)` | 同上；先读取并关闭文件，再执行同一原子发布路径 |

加载失败保留当前入口。原子发布的编译、兼容性检查或周期任务预备失败时，当前入口与
目标域代码均保持原版本；预备任务被取消。成功时即使没有待切换域，也安装新入口并返回 0。
域的选择沿用 `publish_domain_code`：只处理该 Script 历史模块所属、仍存活且新版声明了同名
状态类型的域；其他 Script 的域不受影响。布局变化必须显式迁移。数据根和数据修订不因
兼容代码发布改变；已启动流程仍使用启动版本，之后的域操作按已有晚绑定规则执行。

文件入口沿用 `fs.File.read_text()`，不提供额外的 `_limited` 方法；任务存储与文件服务
预算仍生效。路径按宿主文件服务解析，CLI 本机服务以启动工作目录为基准。没有文件能力时
返回 `Io(Unsupported)`；读取脚本不会给子 VM 自动授予文件能力。读取或 UTF-8 校验失败后
仍关闭文件；读取与关闭同时失败时报告读取错误，读取成功而关闭失败时不编译、不发布。
文件内容读取完毕后固定为本次编译输入，但不保证并发写入期间的文件系统快照一致性。

第一版保持单源码导入范围，不自动搜索文件依赖。错误的 `path` 保存读取路径；源码方法
使用 `<source>`。诊断文件名不改变根模块默认逻辑身份 `main`，因此同一 Script 从另一条
文件路径加载兼容实现，不会仅因路径不同改变 `when` 操作身份。

`vm.LoadError` 包含拥有型 `path: String` 与 `kind: vm.LoadErrorKind`：

- `Io(fs.IoError)`：打开、读取或关闭失败；保留文件错误分类和消息。
- `Utf8(Utf8Error)`：文件内容不是合法 UTF-8。
- `Compile(vm.Diagnostic)`：解析、导入解析、类型检查或代码生成失败。
- `Incompatible(vm.Diagnostic)`：活跃目标域的状态 schema 不兼容。
- `Conflict(vm.Diagnostic)`：执行器／操作状态不匹配，或发布准备期间域凭据发生变化。
- `Runtime(vm.Diagnostic)`：其他运行时失败，包括发布的资源不足。

`LoadError.message(&self) -> String` 返回独立消息副本：Io 保留原消息，Utf8 返回
`Script is not UTF-8`，其他分类返回 Diagnostic.message；不消费错误值，路径和位置仍可单独读取。

`Diagnostic` 含 `message: String`、`has_span: Bool`、`start/end: UInt64`；有位置时为源码
UTF-8 字节的半开区间，无位置时两端为 0。错误值独立保存，可跨挂起保留，不依赖
`vm.error_code()` 或 `vm.print_error()`。任务取消、任务预算不足以构造结果以及内部 ABI
违约仍走任务失败／清理通道，不保证都能分配出业务 `Err`。提交完成后、调用方领取结果前
发生取消或任务失败，不撤销已经提交的代码更新。

旧的自由函数 `vm.load_source(engine, &source)`／`vm.reload_source` 保留状态码协议；
`engine.load_source(source)` 是新的拥有型、可挂起、`Result` 方法。文件 I/O 可挂起，
编译和最终发布仍同步执行，不提供编译线程池、文件监视或自动重载。

Rust 嵌入方可使用 `VmEngine::load_named_source(name, source)` 保留诊断文件名；
`VmEngine::publish_source(source)` 对该引擎域注册表执行同样的原子兼容发布。
行为示例见 [文件加载／发布 fixture](../tests/fixtures/vm_source.jk)。

### 拥有型迁移会话（Local／Parallel）

`Vm.migration() @suspends -> Result<Migration, MigrationError>` 独占该 VM 的迁移槽。
同一 VM 的 `share()` 别名再次申请会返回 `Busy`；已有旧接口候选时也不能申请。
会话保留 VM 的拥有权，可在同一 Parallel 任务树内移动到其他 worker，但不能共享或复制。
显式关闭任一 VM 别名会使会话失效，后续命令返回 `Unavailable`。

| 会话方法（均 `@suspends`） | 返回值与行为 |
| --- | --- |
| `schema(&mut self)` | `Result<UInt64, MigrationError>`，读取唯一存活域的 schema |
| `prepare(&mut self, schema: UInt64, source: String, method: String)` | `Result<Unit, MigrationError>`，构造单根候选 |
| `begin(&mut self, schema: UInt64, source: String, start: String, advance: String)` | `Result<Unit, MigrationError>`，开始增量迁移 |
| `begin_batch(&mut self, source: String)` | `Result<Unit, MigrationError>`，捕获完整批次 |
| `stage(&mut self, start: String, advance: String)` | `Result<Unit, MigrationError>`，为批次类型构造候选；空 `advance` 表示一次性构造 |
| `step(&mut self, budget: UInt64)` | `Result<Bool, MigrationError>`；`true` 已完成，`false` 尚需推进 |
| `publish(self)` | `Result<Unit, MigrationError>`；消费会话，校验并原子发布 |
| `cancel(self)` | `Result<Unit, MigrationError>`；消费会话并释放未发布候选 |

`MigrationError` 含 `kind: MigrationErrorKind` 和 `diagnostic: Diagnostic`。
分类为 `Compile`、`Incompatible`、`Conflict`、`Runtime`、`Busy`、`Unavailable`；
其中 `Conflict` 包括旧 schema、修订、模块绑定、候选阶段等迁移前置条件不再成立，具体原因看诊断。
迁移操作失败直接返回完整诊断，不读写 `vm.error_code()`／`vm.print_error()` 的线程局部错误槽。
任务预算耗尽或执行器终止仍可能直接中止任务。
错误后的候选保留／消费规则与下述旧迁移接口一致；无论成功或失败，消费型 `publish` 都结束会话。
丢弃会话、任务取消、VM 关闭会回收未发布候选，不需要显式 `cancel`。

Parallel 下，读取 schema、准备、stage、step、publish 会挂起等待已授权 `when` 尝试排空，
期间阻止新授权；不等待普通 VM 流程结束，也不阻塞控制线程等待 worker。
编译、构造与一次 step 仍是同步工作，`budget` 仍是业务提示，不提供抢占或自动重试。
发布前预留固定回执空间，成功回传不再分配数据包；但调用者在提交点之后仍可能被取消或失败，
所以任务取消不等于“没有发布”，已提交的数据不会回滚。

旧的 `vm.prepare_migration` 等同步自由函数继续保持 Local；会话占用槽时这些函数拒绝操作该槽。
完整可执行覆盖见 [迁移会话 fixture](../tests/fixtures/migration_session.jk) 与其
[源码组装器](../tests/fixtures/migration_session.rs)。以下旧接口说明中的布局、纯度、冲突和预算规则同样适用于会话。

### 显式状态迁移

迁移入口是 `fn upgrade(old: &PreviousState) -> Room`。`PreviousState` 由运行时根据
实际旧根的类型生成，再与新源码一起编译；业务源码不能重复声明该名字。新根必须与旧根同名，
且 schema 确实变化；根仍限非泛型记录。HR5-B1 支持有限拥有图：嵌套记录、
String、Array、Map、元组及载荷符合状态资格的枚举（包括 `Option<String>`）。只改变容器元素字段也算 schema 变化。
编译器证明迁移同步、旧引用不逃逸、不修改旧图且不调用宿主；旧容器必须借用读取并逐项
构造新容器，String 可显式 clone，不能从旧借用中搬走拥有者。借用、外部资源、
递归拥有图仍不支持；多域批次入口见下文。

旧根名固定为 `PreviousState`。嵌套用户类型按声明名生成 `PreviousPlayer` 等旧视图；同名
冲突时使用按遍历顺序分配的 `PreviousTypeN`。它们只保留旧字段/变体，不继承旧业务方法，
生成名不能由业务重复声明。Array/Map 和标准 Option/Result 视图复用当前标准类型，
其元素或载荷递归映射为旧视图；不会生成遮蔽标准 Some/None、Ok/Err 的构造器。运行前递归验证
实际旧图与生成视图的布局，包括容器元素，不能把新版 Player 当作旧元素读取。
实际示例见[拥有图迁移 fixture](../tests/fixtures/migration_owned_new.jk)：
`upgrade_player(old: &PreviousPlayer)` 为旧元素构造新版 Player，然后填入独立的新容器。
新源码沿用 `load_source` 的单源码导入范围，不隐式搜索本地文件。

使用顺序是取得 `domain_schema`，调用 `prepare_migration`，检查成功后再调用
`publish_migration`。准备期间当前入口和旧根不变；最终发布检查域身份、存活状态、修订、代码
版本、schema 身份及 Script 当前模块，任何冲突都拒绝发布，保留已完成的正常业务写入。
进入发布校验后无论成功或失败都会消费候选；进入前的句柄或执行器检查失败可能保留候选，
可显式取消。每个 VM 最多保存一个候选，再次准备会失败。准备后 `load_source` 改变当前模块
会使原候选发布失败。

HR5-B2 可改用 `begin_migration`，新源码提供两个受证明的同步入口：
`fn start(old: &PreviousState) -> Room` 构造初始候选，
`fn advance(next: &mut Room, old: &PreviousState, budget: UInt64) -> Bool` 逐批修改候选，
返回 true 表示可以发布。进度由候选字段或容器长度表达。两个引用均不得逃逸，旧引用只读；
拥有图与宿主效果限制和一次性迁移相同。完整示例见
[分步迁移 fixture](../tests/fixtures/migration_incremental_new.jk) 及
[三后端宿主测试](../tests/cli.rs) 的 `script_incremental_migration_yields_conflicts_cancels_and_publishes`。

宿主检查 begin 成功后，循环调用 step；返回 1 时可 `task.yield_now()`，返回 0 后才 publish，
返回 -1 时停止。1 是正常进度，`error_code()` 仍为 0。已经完成的候选再次 step 只做凭据检查，
不会重跑回调；一次性 prepare 的候选不接受 step。提前 publish 会失败并消费未完成候选。
进入 step 候选校验后的任何错误（包括零预算）都会丢弃候选；进入前的句柄、执行器或重入检查
失败可能保留候选。begin 和 prepare 共享“至多一个候选”的限制。

每批开始和最终发布都验证最初捕获的完整读取凭据、当前入口及唯一域选择。每批同步借用
当前旧根，返回后不保留旧指针；批次间旧根写入、关闭或代码/schema 变化会使下一步失败。
这里不复制或保活旧版本快照，不会在不同修订间拼接新图，也不自动重试；持续写入的域可能
需要业务暂缓写入再重建。budget 是业务解释的工作量提示，不是时间片；编译、start、每次
advance 及候选图扫描/回收仍同步执行。解释器指令限额按回调生效；JIT 不提供强制抢占。

除 `cancel_migration` 外，这些接口要求当前执行器。单域接口按 Script 模块归属选中恰好一个存活域；
零个或多个都拒绝，不影响其他 Script 的域。schema 身份是进程内不复用的非零令牌，不能作为
持久化 schema 版本使用；迁回旧布局也获得新令牌。成功后域身份与目录注册保持不变，新代码
可重新按新类型查找；旧布局调用被拒绝，旧快照/候选凭据失效，既有目标定时器终止为
`InvalidAccess`，需显式重新登记。已启动的流程仍保留旧代码，状态访问继续接受契约检查。

HR5-C 的批次接口与单域候选共享 VM 的唯一迁移槽。begin_migration_batch 在同一同步区间捕获该
Script 所有存活域（1–256 个）的身份、修订、代码与 schema 凭据；顺序按域创建序号固定。
它编译暂存新模块，尚不执行迁移构造。旧根按名生成 `PreviousRoom`、`PreviousLedger` 等
只读视图，嵌套类型共用去重视图。根类型短名冲突、同名旧根存在不兼容布局，或业务重复声明
生成名时拒绝整个批次；单域入口继续使用 `PreviousState`。

新模块通过已证明的构造/域操作声明了同名同布局类型时，这类域自动作为保留原根的读取依赖；
发布时更新其代码与 Type，修订、schema 与根地址不变。其余类型必须逐类 stage：
`fn start(old: &PreviousRoom) -> Room` 的返回名选中批次内全部 Room，不能只遗漏其中某个实例。
提供 advance 时要求 `fn(&mut Room, &PreviousRoom, UInt64) -> Bool`；空字符串表示 start
已完成整个候选。同一类型重复 stage、目标不在批次内、旧视图不匹配或构造中途失败均拒绝。
业务名称作为字符串传入，不需要命名约定或新关键字。

所有类型 stage 后可用 `step_migration` 推进，每次最多执行一个未完成根的回调，按轮转顺序
选择；0 表示整个批次就绪，1 表示仍有工作。未 stage 完就 step 或 publish 会失败。每次 stage、
step 和最终 publish 都校验完整集合（包括保留原根的域）、集合成员及当前 Script 绑定。
阶段校验或用户迁移失败后消费整批，之前成功构造的候选也一起释放；不会撤销期间正常业务
写入。进入前的句柄/执行器/文本参数检查失败可能保留批次，可显式 cancel。

最终发布先检查所有域的计数余量，再在不交错域操作的区间一起切换全部目标根、域代码和
Script 当前入口；清理旧根、模块与失效定时器在区间外执行。变更布局的域获得新 schema 与
递增修订，保留原根的域也递增代码版本。域身份/目录项保持不变，只有变更布局域的既有
定时器失效；兼容域的定时器继续按新代码执行。用例见
[批次旧源码](../tests/fixtures/migration_batch_old.jk) 与
[批次新源码](../tests/fixtures/migration_batch_new.jk)：两个 Room、一个 Ledger 同批迁移，
Rules 保留原根且参加冲突校验。

批次目前限同一 VM 句柄拥有的完整域集合；不包含其他 Script 的域，不提供跨 Script 原子发布、
显式子集选择、跨域聚合迁移函数、冻结/自动重试或旧版本快照。构造函数只读自己的旧根，所有
候选基于同一次捕获且始终重新验证的域版本集合。按类型 stage 会同步构造该类型的所有骨架，
step 中的单次回调、图扫描及回收也同步执行；不保证硬时间片。

候选归 `vm.Vm` 所有。取消借用 VM 的子任务时，外层拥有者仍保留候选；可用 `cancel_migration` 放弃。
拥有者退出或其任务取消时，自动关闭 VM 并释放未发布候选；也可消费型 `close` 提前关闭。
旧根、候选及迁移中的临时分配同时计入状态预算。分步接口允许宿主在批次间让出执行权，
编译及单批计算仍同步占用执行器，不提供后台编译或强制超时；
解释器沿用指令预算，JIT 计算不抢占。准备失败自动清理部分候选。三种宿主与两种 Script 后端的
可执行验收见 `migration_script_staging_and_atomic_publication_run_in_all_backends`；
[新版 fixture](../tests/fixtures/migration_new.jk) 依赖准备时注入的旧类型，不能单独加载。

## 任务执行模式

macOS arm64 的 JIT／独立 AOT 在同步调用进入正文前检查原生栈空间，深递归超限通过
`ResourceLimit` 返回，失败后仍执行已覆盖的拥有值清理。纯标量函数也可能触发这个错误；
C 宿主须在读取结果前查询错误，并链接配套 runtime。这个保护不等于任意宿主回调、CPS 递归
或其他平台已有相同保证，具体覆盖与限制见[原生栈保护](architecture.md#k1-3-原生栈保护提案)。

默认 `ExecutionMode::Local` 在宿主线程顺序推进任务；Godot 继续主线程驱动。
显式 `Parallel { workers }` 使用 1–256 个固定 worker，把同一根任务的 join/race/branch
及后代独立调度。受检的只读借用静态 join/race 可以跨 worker，具体边界见下文；
其他合法的借用 join/race 整组留在当前 worker 顺序推进，拥有型动态分支仍可分配到其他 worker。
CLI 的 run/build 使用 `--parallel` 或 `--task-workers N` 显式启用 Parallel；
N=1 仍要求完整并行资格，不等同于 Local。入口可以是同步或 `@suspends` 的 `main`，参数为空，返回 Unit 或 Int32。
同步入口在一个 worker 上执行，普通循环仍按源码顺序执行。调用图采用相同的 Parallel 资格检查。

`run --parallel` 在启动时按进程可用的 CPU 并行度选择 worker 数，最多 256 个，无法获取时使用 1 个。
`build --parallel` 生成的程序在每次启动时按同一规则选择，使用运行机器的可用并行度。
`build --task-workers N` 则把 N 写入产物作为固定默认值。
同一份生成程序可用 `./program --task-workers N` 或 `JOKY_TASK_WORKERS=N ./program` 在启动时覆盖数量，
单文件与项目产物规则相同。优先级是启动参数 > 环境变量 > 构建默认值；未生效的低优先级值不解析。
`run --parallel` 也读取该环境变量，显式 `run --task-workers N` 优先；两个选项可同时出现，
同一选项重复则报错。不指定模式仍为 Local，环境变量不能单独启用 Parallel。
`build` 不读取此变量，check／explain-parallel／fmt／帮助／版本查询也不受影响。

数量仅接受十进制数字且值为 1–256；空值、正负号、空白、溢出与越界均拒绝。
Local 执行收到 worker 环境配置会报错，Local 原生程序也拒绝 worker 启动参数。
生成程序在 `--` 前解析启动选项 `--task-workers N`，重复、缺值及未知选项均报错。`--` 后的参数交给程序。
这些配置错误在业务入口和线程池创建前报告。线程池创建失败直接退出，不降低数量重试或回退 Local。
本次启动后数量固定，不支持运行中扩缩容；它只计算 task worker，不包含 reactor、控制线程或 I/O 服务线程。

配置解析属于 CLI 启动层；Rust/C 嵌入调用仍只采用显式配置，不读取环境变量。
`ParallelEntry::standalone_main_v1` 保留固定数量语义；`standalone_driver_v1` 为自定义启动包装
提供接收数量的 C 函数，由运行时在执行受检入口前验证数量，生成器本身不读取参数或环境。

### 并行资格诊断

`joky explain-parallel <file.jk | project-dir | joky.toml>` 检查普通 CLI 入口与静态并行资格。
省略路径时向上发现最近的项目，可用 `--no-prelude` 关闭隐式导入。
命令只解析、检查和规划源码，不执行程序、创建 worker 池或调用链接器；不读取 `JOKY_TASK_WORKERS`。
例如在仓库根目录运行 `target/debug/joky explain-parallel examples/chat`。

报告先显示 `main` 的入口资格，再按文件与源码位置列出具体代码依赖可达的 `join`／`race`／`branch`／`isolate`：

| 状态 | 含义 |
| --- | --- |
| `eligible` | 拥有输入与结果包满足派发条件；动态 isolate 内仍保持本地路径 |
| `runtime-check` | 只读输入形状与直接调用图合格，执行时仍须证明来源属于当前任务或已收到的有界借用 |
| `local` | 该位置需要本地执行；说明不支持的参数／捕获类型、间接调用或阻断调用链；isolate 主体本身也标为本地 |
| `rejected` | 完整 Parallel 调用图不合格，不能把它当成已获 Parallel 资格后的本地回退 |

`join`／`race` 任一分支不满足跨 worker 条件时整组回退；动态 `branch` 则每次登记独立决定。
参数和捕获从 1 编号；捕获顺序为分支首次使用绑定的顺序。
报告复用当前编译器与运行时准入规则，但不是执行轨迹：实际 worker 数量、动态 isolate 上下文、
借用来源和调度均在运行时确定。具体依赖可达不等于实际执行路径，间接调用也不进行路径敏感展开。
报告只采用标准宿主绑定；CLI 仍拒绝未知 extern，不从声明推断自定义宿主的 ParallelSafe 契约。
嵌入宿主可用 Rust `explain_parallel` 获取结构化报告，但该 API 同样采用标准绑定上下文。

入口合格时退出码为 0，即使有本地回退；入口不合格或源码／参数错误时为 1。
资格报告写 stdout，源码与命令错误写 stderr。

### 宿主提交与任务包

Rust 在本地 VM 中 `prepare_parallel_task` 冻结代码及拥有输入，通过
`PreparedParallelTask::submit(&ParallelExecutor)` 或可跨线程的 `ParallelSubmitter::submit`
提交；直接 `start` 只在线程本地创建执行状态。`ExecutionMode::create(max_tasks)` 返回
Local HostExecutor 或 ParallelExecutor；Local 沿用根任务上限，Parallel 的任务上限包含所有活跃根和子任务。
控制对象保持本地；`request_close` 拒绝新提交并请求取消，`is_closed` 观察清理屏障，
`wait_closed` 与控制对象 Drop 等待线程退出。提交句柄 Drop 不等待；任务句柄 Drop 请求取消。
`ParallelTask::wait` 仅可在非 worker 的宿主线程调用，`take_result` 一次性收取终态。

当前跨任务包支持标量、String、Array、List、Map/Set，以及递归嵌套这些类型的元组、普通 struct 和 enum
（包括 Option/Result）。普通数据在 join/race 的参数与结果、branch 移动捕获及宿主根入口
复用拥有存储交接；String/Array/List/Map/Set 交接移动真实拥有 Buffer 树，数组保留有效元素及容量，
List 保留整数链与空闲槽，Map/Set 保留桶、缓存哈希、反向位置及删除标记。完整类型树必须无引用、无未获资格资源，
包括未激活枚举变体及实际泛型参数；裸指针仍拒绝。同树内部包支持通过资格检查的拥有型 dyn；宿主 TaskValue 根边界继续拒绝 dyn。
无引用 `move` 闭包及其包装记录可作为同树 `join`／`race` 的拥有输入或 `branch` 移动捕获，
捕获树须满足同一内部包准入规则。支持 Fn／FnMut／FnOnce、嵌套拥有环境和
未调用即丢弃；闭包的具体目标及完整调用图必须通过资格检查，即使接收者不调用它也不例外。
代码与任务共同保活，VM 重载或释放不改变已准备任务使用的闭包目标。
这不开放捕获借用的跨 worker 闭包或共享闭包，也不开放闭包作为并发结果、容器元素或宿主 TaskValue。
示例见 [parallel_owned_closures.jk](../tests/fixtures/parallel_owned_closures.jk)。
在同一 worker 内，普通同步调用可传入无捕获闭包或符合借用规则的局部捕获闭包，
包括带 callable 约束的泛型调用；这不授予借用环境跨 worker 传递或共享资格。
编译器检查该闭包的具体调用目标，包括它调用的函数和清理操作。
非捕获语言函数值可作为同树内部输入或聚合字段传入 worker，并用于普通或挂起间接调用。
资格保守检查冻结模块中所有同签名、同挂起效果的函数值目标，任一目标依赖 Local 代码即拒绝
该间接调用；没有可验证目标也拒绝。`join`／`race` 的结果仍不能包含函数值或引用。
Rust TaskValue 和宿主函数 ABI 不接纳函数值，不能用原始地址或仅有签名的描述伪造证据。
FixedArray 及包含它的普通无引用聚合使用独立位置快照；其中 String／Array／List／Map／Set 拥有字段移动真实 Buffer 树。
Array／List／Map／Set 可存储这些值，混合普通拥有字段与 FixedArray 的记录也支持；仍遵守固定数组元素限制。
Array/List/Map/Set 的键与元素递归满足同一规则；空容器和 Unit 元素可用。
仅传递 Map/Set 不调用键协议；实际查询、插入和删除的 Hash/Eq（含泛型转发）必须通过同一调用图检查，不能借容器类型资格绕过 Local 绑定限制。
一般 Transfer/Share 分析通过不能代替包准入。分支内可使用已获资格的临时数据。

静态 `join`／`race` 的直接语言函数调用和受检函数值入口支持私有作用域借用输入：`&String`、`&Array<T>`、`&Slice<T>`，
以及普通数据的 `&T`。支持整数、浮点数、Bool、Rune、Unit、普通 struct、元组和符合现有元素限制的
FixedArray，以及普通 enum、Option、Result；也支持 String 字段、Array/String 元素，以及这些拥有类型的有限递归组合。
也支持 `&List<T>`、`&Map<K, V>`、`&Set<T>` 及符合语言存储规则的有限嵌套组合。
完整字段树与名义类型实参须无引用、原始指针、函数值、未获资格的资源或 dyn；
不能仅凭 Copy 或一般 Share 资格放行。空容器、空切片和零大小普通元素也支持。
FixedArray<String, N>、含 List／Map／Set 的固定数组、嵌套拥有数组和混合拥有字段与 FixedArray 的普通记录也可借用，
存储与借用资格分别检查。借用视图不获得清理责任；来源任务等待所有读者结束后才释放拥有存储。
此能力不开放独占借用或 dyn 的跨 worker 共享。
受检共享资源借用支持 `&shutdown.Controller` 和 `&vm.Vm`（内部 `&vm.Owner`）。VM 借用还支持已有合法存储中包含 VM 的普通记录、枚举和容器。
接收 worker 获得指向同一个控制线程 VM 的临时代理，支持静态 join/race、动态 branch 和嵌套再借用。
这里的“只读”指共享借用 VM 句柄；`call`、`load_source` 等仍可以改变 VM 内部状态，语义与 `share()` 一致。
显式 `share()` 产生独立拥有别名；临时借用结束只归还代理引用，不执行 `Vm.close()`。
完整调用图仍须受检；VM、TCP、stdout、DNS、文件内置适配器，以及 admission、outbox 接收与 directory 生命周期集合
获准在借用任务内调用。普通宿主引用 ABI、outbox 事务批次和未列入控制桥的 domain 操作不因此获准。
共享 Mailbox、TCP、迁移 owner、任意外部资源，以及 Mailbox 之外的 `&mut` 借用仍不在跨 worker 输入范围内。
`&mut outbox.Mailbox` 支持结构化 join/race 与 branch：来源必须是当前任务拥有的队列，接收端临时独占接收权，
不复制或转移队列的关闭责任。其他 Handle 仍可以发送／关闭；借用停止并排空控制请求后，来源可继续接收。
收到的独占借用不能再次跨 worker 借出，其内部子组可按原规则本地执行；返回值、普通 TaskValue 和公开引用 ABI 均不接受该借用。
取消不会把已经消费的消息重新入队，未交付的消息结果沿原路径释放；队列关闭仍丢弃排队消息并唤醒接收者。
借用任务内部可以创建或接收拥有型 admission 资源，并调用 `Pool.handle`、`Pool.close`、
`Handle.try_acquire`／`acquire` 和内部 permit 状态查询；这些操作通过既有控制桥传递标量 token 或代理身份。
此处开放的是调用资格，`&Pool`／`&Permit` 仍不能作为跨 worker 借用输入，也不改变原来的关闭和许可归还语义。
同样，借用普通设置的任务可创建或接收拥有型 TCP 端点，执行 bind／connect／accept、读写、地址查询、
split、shutdown 与 close。TCP 引用仅在调用任务内部使用，挂起操作在取消时先停止，再归还普通数据借用。
这不开放来源任务的 TCP 端点或 BufferedTcpReader 的跨 worker 借用，也不改变已发生 I/O 的外部效果。
借用任务也可使用 `print`／`println`；每次 stdout 写入同步完成且不保留文本引用，`Show` 实现及清理代码
仍须通过调用资格检查。普通外部文本函数不会自动获得此权限。stdout 可能阻塞当前 worker，取消等待正在执行的输出返回。
借用任务可拥有本地 Mailbox／directory／文件并调用受检接口；outbox 的消息字节经控制桥复制，
资源参数只携带控制树内的代理身份。DNS 的主机名与结果由 resolver 持有副本，错误输出槽仅由调用任务写入。
文件与 DNS 取消会撤销任务访问，但已运行的系统调用可能继续完成，由服务持有自己的数据并完成清理；
不保证外部效果回滚，也不要求服务额度与脚本预算同时归零。
枚举检查全部变体及类型实参的资格，运行时只读取当前活动载荷；空变体也不能绕过类型限制。
来源须为当前任务的受检存储，或当前任务收到的受检只读借用；普通数据验证独立分配的任务身份、
有效区间和对齐，不能只凭共享存储根中的地址通过。挂起函数的局部数据与任务帧分开保存，循环重入复用存储。
不含枚举与拥有字段的数据继续共享原地址；含拥有字段的记录／容器在发送方检查整个可达拥有图，
接收方复制必要的字段和指针表、重建本地非拥有视图头，文本字节及无拥有元素的叶子负载仍共享。
枚举复制标签与当前活动载荷的初始化字段，不读取非活动载荷或填充字节；其中 String 字节与普通 Array 叶子仍共享。
每个视图和游标属于接收 worker，不直接读取其他 worker 的控制块；视图销毁不执行原对象的析构。
Array 的 `capacity()` 保留来源容量，切片与索引访问仍受初始化长度限制。
List 的顺序／空闲槽、Map 的桶／缓存哈希／键值列、Set 的内部 Map 使用相同字段图保存，容量与删除标记保持原义。
查询和已有遍历 API 可在读者 worker 中调用；Map/Set 实际调用的 Hash/Eq 及泛型转发
仍须通过完整调用图检查，容器类型获准不会授予用户协议额外权限。
各读者本地创建游标；已有游标和 Entry 不能作为跨 worker 借用输入，投影出的合格键／值引用可继续再借用。
字段／元素和 slice 再借用只能保持或缩小收到的区间，可继续交给静态 join/race 或动态 branch 子任务。
单次拥有图检查最多访问 65,536 个字段，类型描述的递归深度最多 32；超出范围回退本地。
List 的已初始化槽位和 Map 的桶表也计入图检查与快照预算，不仅计算逻辑元素个数。
可混合现有拥有参数，结果仍须满足拥有／值包规则。
分支可挂起；全部读者与清理结束后父任务才恢复，因此 join/race 后可再次修改、移动或销毁来源。
race 选出结果后先取消并排空败方；局部 join/race 分支和 isolate 中也可启动符合条件的借用组。
局部取消或 isolate 恢复会先等待该子树的远程读者及未领取结果清理，再释放来源或继续父任务。

这一准入同时检查完整 Parallel 调用图、来源和当前并发上下文。分支入口及其内部可以使用普通语言函数值，
包括同步／挂起间接调用、泛型转发和递归。编译器检查冻结模块中全部同签名、同挂起效果的候选目标及其
传递调用和清理依赖；任一候选不能证明只读调用资格，整个借用组仍回退本地，即使当前实参只选择安全目标。
引用实参仍须符合已有的不逃逸规则，例如挂起回调类型 `fn(&Array<Int32>) @suspends @noescape -> Int32`。
间接 join/race 入口还要求全部候选具有相同的展开后任务布局；运行时选中的实际入口必须属于该冻结候选集。
可混合直接与间接入口，也可在动态 branch 内使用间接 join/race；不新增语法或公共借用参数。
没有冻结目标、宿主函数值、动态方法分派及宿主引用 ABI 仍不获得这一资格。
无受检租约的外部来源、上述范围以外的拥有类型、名义宿主能力、
`&mut`、借用结果及通用借用闭包不在跨 worker 范围内。
任一分支无法证明资格时整个 join/race 沿用本地执行，前端借用与逃逸规则仍然生效。
动态 `scope/branch` 的引用捕获也支持上述只读类型与来源检查。每次登记独立决定是否跨 worker；
通过 Parallel 调用图检查、但不能证明跨 worker 借用条件的分支保留在当前 worker，
不丢弃此前已登记的远程分支。同一 scope 可以混合本地和远程分支，
汇合须等待两者及其后代清理完毕；本地分支在远程读者等待期间仍会获得推进机会。
只读捕获允许多个分支及父主体共同读取来源，修改、移动、覆盖及释放须等所属 scope 汇合。
捕获仍按整绑定决定：要共享读取拥有值，先绑定其引用再捕获该引用；直接捕获拥有绑定仍会移动该值。
借用也可在 isolate 内登记，失败恢复前排空所属读者，不取消隔离区外的兄弟分支。

公共 `TaskValue`、根任务参数与普通 Packet 不接受引用。示例见
[scoped_borrow_join.jk](../tests/fixtures/scoped_borrow_join.jk) 和
[scoped_borrow_callbacks.jk](../tests/fixtures/scoped_borrow_callbacks.jk)、
[scoped_borrow_plain.jk](../tests/fixtures/scoped_borrow_plain.jk)、
[scoped_borrow_owners.jk](../tests/fixtures/scoped_borrow_owners.jk)、
[scoped_borrow_indirect.jk](../tests/fixtures/scoped_borrow_indirect.jk)。

worker 内部使用资格单独检查：Array／Slice 的 Iter、Map 的成对 Iter 与 Entry 支持共享和
可变借用遍历、泛型辅助函数及循环内挂起。游标只在创建它的 worker 使用，挂起恢复不迁移。
含游标借用的 join/race 在同一 worker 顺序推进；共享游标别名仍共享位置。
这不授予游标 Transfer／Share：宿主根参数和结果、跨 worker 参数和结果、branch 捕获仍拒绝
游标及其引用。原有来源、独占借用、结构性修改和逃逸限制保持不变；取消由容器拥有者清理元素。
完整调用图必须证明安全；内置 stdout 绑定已获并行资格，`print`／`println` 还要求实际使用的
Show 实现及其调用图通过检查。未知 extern、持久实例和 Godot 对象仍保持 Local。
内置 DNS 支持 Parallel：解析线程只持有输入副本和完成通知，任务存储仍由所属 worker 访问。
内置 VM 类型化调用／源码方法、文件操作、目录拥有者、准入池和邮箱通过下述 Local 控制桥接开放。

R7b 开放同一 Parallel 任务树内的 TcpListener／TcpStream／TcpReader／TcpWriter 拥有转移，
也可放入满足上述规则的容器或聚合。连接始终绑定同一共享 I/O 驱动；读写端可由不同 worker
持有，各自仍只允许一个活动操作。交接不包含活动借用或 I/O 请求，也不把共享借用变成可转移包。
取消只撤销该操作；任务结束时按拥有规则关闭其端，另一方向可继续使用。池关闭等待全部操作
注销及驱动线程退出。该能力要求通过 ParallelExecutor 提交，直接 start 不创建 I/O 驱动。
Rust TaskValue 继续只承载数据，准备时拒绝包含资源或控制句柄的宿主输入／输出类型；本次不提供跨树或
Local ↔ Parallel 的 socket 导入／导出。实网用例见 [parallel_tcp.jk](../tests/fixtures/parallel_tcp.jk)。

R7c 的控制代理绑定同一任务树。`Vm.share()` 返回独立拥有句柄，适合移入连接 `branch`；
共享的是控制身份，跨线程包不包含 `&Vm`、Rc 或调用帧地址。最后一个句柄释放时关闭 VM，
显式 `close` 关闭所有别名；给已关闭的身份再创建别名不会重新打开它。
`Vm.call`／`try_call`、类型化 Entry 的普通流程以及源码加载／契约声明／发布由该树唯一控制线程驱动。
Parallel 主程序可以直接 `domain.create`、取得读写句柄，并在 `when` 中列出 1–64 个静态域绑定。
Owner 归创建任务所有，子任务可携带弱句柄。控制线程一次授予整个访问集的权限，worker 在独占的域根上原地写入。
块体正常返回时保留写入，并直接返回块值，包括业务 `Err`。例如，扣库存后返回 `Err` 会保留已扣的数量。
需要拒绝订单时应在扣库存前检查条件。排队时取消会撤销请求，块体已完成的写入会保留。重复只读绑定有效，可写别名返回
InvalidAccess；任一参与域已关闭时返回 Closed。带 `#every` 的域支持直接创建及 `domain.periodic_status` 查询。直接动态目录路径仍要求 Local。
见[库存竞争](../tests/fixtures/parallel_single_domain.jk)和[跨账户转账](../tests/fixtures/parallel_multi_domain.jk)。

R8 将业务脚本中的 `when`（含生成的状态方法与创建回退）交给同一 worker 池：完整访问集一起授权，
冲突写入排队，共享读可并行，不相交域可同时计算。控制端在块体成功后发布新建的目录条目和已登记的 outbox 消息。
`publish_source`／`publish_file` 挂起等待已授权尝试排空，期间阻止新授权；不等待旧普通流程整体结束。
`Vm.migration()` 及其会话命令也走控制代理，支持单根、增量和批量迁移。
旧的同步反射、注册和迁移接口仍保持 Local；同步发布、迁移或调整域限额遇到活动授权时返回 InvalidState，
调用方可在域操作结束后重试，不能阻塞控制线程等待自己推进。显式快照／提案和旧原地操作保持既有语义，
经保守的排空屏障执行。此处不承诺同一 scope 的源码顺序入队（R9），也不开放直接捕获 Local 域 owner 到 worker。

同树 worker 可移动 VM、迁移会话、目录、准入池／permit、邮箱／消息和文件 owner 的代理，
控制端持有实际 Local 资源；命令复制文本和数据包，返回复制结果或新的代理。静态借用
join/race 的全部分支留在调用 worker，仍检查每个直接／间接目标的完整效果，不能借此
调用任意 Local 宿主绑定。文件操作沿用准备时配置的 FileService，不新增文件访问权限。
请求和资源表各有 4096 项上限，元数据和复制包计入任务预算；迟到结果不会复活已取消请求。
子任务终态等待其控制请求停止，根任务终态还等待控制端资源清理；池关闭最终汇合控制线程。

宿主使用 `TaskValue::Tuple`、`Record { ty, fields }` 和 `Enum { ty, variant, payload }`
构造和收取聚合值，`TaskValue::Array { ty, elements }` 表示标准库数组的已初始化元素序列。
`TaskValue::List { ty, elements }` 表示 List 的逻辑元素序列，输入构造有效链，输出不暴露
底层稠密数组或空闲节点。标准 Array/List/Map/Set 不能用 Record 值伪造私有字段。
`TaskValue::FixedArray { ty, elements }` 表示固定数组，元素数量必须精确等于类型中的 N；
支持合资格的 String／Array／普通记录元素，准备失败、结果丢弃及取消均归还对应拥有存储。
Array/List 宿主输入以元素数为初始容量；宿主输出只包含有效元素，Vec 容量不代表语言容器容量。
Map/Set 使用 `TaskValue::Map(TaskMap)` / `TaskValue::Set(TaskSet)`；快照仅由受检结果创建，
没有公开构造器或可变键访问。可查询 `value_type`、`len`、`is_empty`，通过 Map 的
`keys` / `values` / `entries` 或 Set 的 `elements` 查看数据，也可克隆并重新提交。
转换保留私有索引及映射关系，不调用键协议；宿主往返不承诺预留容量。快照的 Rust 相等比较
比较其表示，不代表语言键相等或集合数学相等，元素顺序仍不保证。
新数据通过 Array 传给语言工厂，再由 `Map.from_entries` / `Set.from_array` 构造，重复键、
去重和失败规则沿用语言实现；Rust 不复制哈希算法或隐式执行用户 Hash/Eq。
实际工厂与往返用例见 [task_maps.jk](../tests/fixtures/task_maps.jk)。
`VmEngine::parallel_signature` 或 AOT `ParallelEntry::signature` 提供受检
入口签名；`Type::array_element_type`、`list_element_type`、`map_entry_types`（键与值）、`set_element_type`、`fixed_array_element_type`（元素与长度）、`tuple_element_types`、`record_field_type` 和 `enum_variant` 可查询子类型
及变体。记录字段按声明顺序，枚举使用声明序号，无 payload 的变体传 None。nominal 类型
必须来自对应冻结签名，字段、标量类型和标签精确匹配；新编译模块的同名类型不能冒充旧类型。
这些入口独立于普通函数 ABI；CLI main 的 Unit/Int32 限制保持不变。

显式不安全注册的标量 CPS 宿主及内置 task.yield_now/sleep 可用；旧注册不会自动升级。
准入失败发生在根执行前，不自动回退 Local。

两种模式都先按源码顺序准备全部静态输入，再发布分支。join 结果位置按源码顺序；
Parallel race 由作用域接纳的首个终态决定，不保证源码顺序，其他分支可能已经产生副作用。
branch 在发布后可立即与主体重叠。父流程在子树全部停止且清理完成后才能继续或报告终态，
拥有结果在此后一次性转移；失败取消不回滚副作用。同步语言循环有取消检查点，任意宿主调用
仍须自行返回；没有抢占、公平时间片或强制关闭时限。

以下源码规则同时适用；顺序轮询与跨分支借用的描述针对 Local，Parallel 另受上述
准入限制。实现与验证见[任务执行器记录](task-parallel-executor.md#14-tp4-显式模式嵌入与等待能力)。

`parallel` 已改名为 `join`；旧写法会提示 `Use join instead of parallel`，行为不变。
`join` 仅在表达式位置后接 `{` 时作为并发构造，普通函数声明、调用和 `string.join(...)` 仍有效。
条件和 match 被匹配表达式中的并发 join 需用括号包围，如 `match (join { left(), right() }) { ... }`；
`if join { ... }` 仍将 `join` 视为普通变量。

`@suspends` 函数可以用 `join` 并发等待多个分支；下面是分支均返回 Unit 的写法：

```joky
fn main() @suspends {
    join {
        fetch_left()
        fetch_right()
    }
}
```

分支以逗号或真实换行分隔，允许尾随逗号；同一行不能只靠空白或分号分隔。
旧的前导 `|` 分支语法已移除，使用时会提示迁移；`|` 继续用于按位或及闭包参数。
每个分支可以是 `@suspends` 的函数调用或块；Local 依次轮询，Parallel 按资格调度，全部完成并清理后继续执行。
分支可返回不同的无引用类型，结果按源码顺序组成元组，与完成先后无关。
例如 `let (left, right) = join { read_left(), read_right() }`。
单个非 Unit 分支返回 `(T,)`；混合结果保留 Unit 位置，例如 `(Int32, Unit, String)`；
全部分支均为 Unit 时，整个表达式仍返回 Unit。结果范围与下文 race 相同，调用分支沿用函数签名，块分支推导结果类型。
已完成分支的拥有结果先进入独立结果包；汇合清理屏障通过后父任务才收取，失败或取消会回收未领取结果。
尾随分号可以丢弃结果，拥有结果仍按正常作用域规则释放。
可运行的 scope / join 结果与清理用例见 [structured_values.jk](../tests/fixtures/structured_values.jk)。
分支失败会停止后续轮询并释放其他分支；解释器还立即释放整个执行状态。
分支可分配对象及接收引用，借用范围与冲突规则见 [join 分支借用](#join-分支借用)。

`race` 使用相同分支形式，等待首个观察到的完成或失败：

```joky
fn first() @suspends {
    race {
        fetch_left()
        fetch_right()
    }
}
```

- 只能出现在 `@suspends` 函数中，至少一个分支；支持挂起函数的直接调用、方法调用、挂起函数值调用，
  以及独立分支块。所有分支必须返回相同的类型 T，`race` 的结果为获胜分支的 T 值。
  Unit 分支仍返回 Unit；不返回获胜编号，也不自动把不同分支类型合成为枚举。
- 支持现有 CPS 可返回的无引用标量、Copy 聚合、String 及完整存储树无引用的拥有聚合与容器。
  引用、含引用结果及函数／闭包值结果不开放；调用分支沿用已确定的函数签名，块分支可接收期望类型上下文。
  可以用 `let value = race { first(), second() }` 接收结果，用尾随分号丢弃结果。
  定时器返回 Unit，和返回数据的请求组合时，可用分支块把两者包装成同一枚举类型。
  `Result.Err` 是正常返回的数据，同样可以胜出；race 不会自动等待第一个 Ok。
  可运行的结果与清理用例见 [race_values.jk](../tests/fixtures/race_values.jk)。
- 两种模式都按源码顺序准备调用实参或块的捕获；Local 再按源码顺序轮询。每轮遇到 Pending 才轮询下一个分支；
  首个观察到的完成使 race 成功，首个观察到的失败使整个任务失败，不会继续等其他分支成功。
  同轮多个分支就绪时由轮询顺序决定；较早分支立即完成时，后续分支可能一次也未被轮询。
- 父函数继续前，取消并释放其余分支及所有嵌套子帧；重复 Pending 不重算实参。
  本地执行中，race 选出赢家或 join、scope 因失败退出时，尚待取消的兄弟分支按登记顺序清理，
  每个分支先清理后代，再清理自己的局部值。isolate 在这项清理完成后交付失败结果。
  获胜结果先保存于独立结果包，再清理其余分支；清理失败时传播错误并释放保存的结果，
  父流程不会获得成功结果。被丢弃的拥有结果也按正常作用域规则清理。
  取消不撤销已经发生的写入或其他副作用；拥有值沿用自动清理，不提供 defer。
- 借用按所有分支同时运行检查，即使某个分支会立即获胜也不放宽冲突规则。
  未被保留的参数借用在 race 结束后释放；所有分支共享根任务 arena，取消不会回收其中的对象。
  分支按参数级效果保留实际保存的引用，沿用普通调用的任务期存储契约。
- 默认 Local 是单线程协作并发；Parallel 也不承诺抢占或 CPU 公平性。旧 CPS 注册不授予宿主跨 Pending 保留 Joky 引用的权限；
  使用异步借用 v1 的分支在取消时同步执行 stop，确认外部访问停止后才恢复父任务。

## join/race 的分支块

`join` / `race` 的每个分支可写挂起函数调用或 `{ ... }` 块，两种形式可混用，分支间用逗号或换行。
分支块可包含局部声明、同步或挂起调用、循环及嵌套并发；外层函数仍须标注 `@suspends`。
`join`、`race`、`branch` 和 `isolate` 块内都可以定义并调用闭包。闭包使用块外绑定时，
该绑定也算作分支捕获，仍须通过分支之间的借用冲突检查。挂起上下文中，无预期类型的普通
无捕获闭包可按其签名推导为函数指针；需要保存捕获时沿用无引用 `move` 环境的要求。
可运行的超时组合见 [suspending_closures.jk](../examples/suspending_closures.jk)。

- 调用分支先求值目标和实参；块分支按首次使用顺序捕获外部绑定。全部分支准备完成后才开始执行，
  块内的副作用不在父任务准备阶段执行，Pending 后不重放已经执行的语句。
- 捕获沿用 `branch` 的规则：Copy 值取当前快照，非 Copy 值移动。捕获的绑定在块内不可重新赋值；
  共享外部拥有值时先绑定引用再捕获，需要修改来源时显式捕获 `&mut` 引用。
  所有分支共同检查借用冲突，来源保活到汇合或取消清理完成。
- 块尾表达式或分支内 `return` 决定结果类型；可用外层期望类型提供上下文。
  `return` 与 `?` 仅退出当前分支，`break` / `continue` 只能指向块内的循环。
  块内注册的动态子任务必须先汇合，分支才能完成。
- 块可同步完成，不要求实际挂起。结果沿用既有 join 元组和 race 同型规则，
  仍不能包含引用、函数值或闭包。失败及 race 取消沿用结构化清理，不回滚已经发生的副作用。

## 顺序任务作用域 `scope` 与动态子任务 `branch`

`scope { ... }` 在挂起函数内打开一个顺序主体：主体按普通块的求值顺序执行，
主体中的 `branch { ... }` 在执行到时才把一个子任务登记进当前作用域。
主体与全部已登记子任务（含子任务自己的后代）都完成后，scope 才返回主体末值：

```joky
fn work(a: Int32, b: Int32) @suspends {
    scope {
        let counter = alloc(Counter { value: a })
        branch { bump(counter, b) }
        update(a)
        branch { read(counter, a) }
    }
    finish()
}
```

- `scope` 按普通块规则取得主体末值，支持与 join / race 相同范围的无引用结果；
  末值在汇合前保存，全部子任务完成后才交给调用者。空主体或尾随分号返回 Unit，
  外层期望类型可用于主体末值的推导，例如 `let value: Int8 = scope { 42 }`。
  保存的拥有值在汇合失败或任务取消时释放；`return value` 仍表示汇合后返回外层函数，
  不会变成 scope 的普通末值。
  `branch` 主体及表达式仍返回 Unit，主体继续执行，无需等待该子任务。
  两者都只能在 `@suspends` 函数中使用；`branch` 绑定同一函数内最近的 `scope`，
  没有合法所属作用域时是编译错误。被调用函数不会继承调用者的作用域，需要自己声明。
- `branch` 主体按整绑定捕获自由变量：Copy 值在登记时快照，此后修改外层变量不影响子任务；
  非 Copy 拥有值在登记时移出父流程，之后父流程不能使用；引用捕获沿用现有来源与权限检查，
  共享只读引用允许重复捕获及父流程读取，独占引用拒绝冲突捕获或访问；两类捕获均保留到所属 scope 汇合。
  捕获不开放通用闭包，也不按字段隐式拆分。
- 登记时先取得捕获快照并转移清理责任，子任务才对调度器可见；`branch` 表达式内不内联执行子任务。
  Local 中主体实际挂起或进入 scope 汇合时，子任务按登记顺序获得轮次推进；一轮中已 Pending 的子任务
  不会被反复重试，全部 Pending 时任务把线程交还调用者。
- 主体正常结束后，scope 汇合：停止接受新的登记，等待全部子任务与后代完成。主体中的
  `return` / `break` / `continue` 越过 scope 时，先保存跳转目标，完成被越过 scope 的汇合
  再跳转；branch 主体内的 `return` 只结束该子任务，`break` / `continue` 不能跳回父流程。
- 主体或任一子任务失败会取消相关任务树并完成清理，再传播首个观察到的错误；
  父任务取消同样取消全部后代。正常汇合只关闭登记通道，不回收任务 arena 中的对象。
- 嵌套的显式 scope 创建新作用域；branch 主体是独立子任务入口，可以再创建自己的 scope/branch，
  父分支必须等这些后代完成才向外报告成功。Local 模式下，每个父帧的全部开放 scope 合计最多登记 65,536 个活动动态子任务。
  子任务完成后可复用名额。解释器另限根到子帧的深度（默认 1,024）和整次 Local 调用的活跃帧总数（默认 131,072）。
  同一父帧下的兄弟分支深度相同，每个分支都计入总帧数。
  借用冲突规则见 [join 分支借用](#join-分支借用)，动态捕获沿用同一冲突检查。

## 失败隔离 `isolate`

导入 `joky/task` 后，挂起函数内可使用 `isolate { body }`，将块体的正常结果 `T`
包装为 `Result<T, task.Failure>`。它建立独立失败边界，内部子任务失败时先取消／清理该子树，
再返回 `Err`；不会使外层 scope 的兄弟任务失败。正常结束也等待内部全部子任务汇合。
`scope` 的默认 fail-fast 行为保持不变。可运行用例见 [isolate fixture](../tests/fixtures/isolate.jk)，
连接级用法见 [chat](../examples/chat/main.jk)。

- `isolate` 是后接块时的上下文词，已有 `fn isolate(...)` 与普通调用不受影响。
- 捕获与 `branch` 相同：Copy 值快照，拥有值移入，借用不逃逸且必须通过权限检查。
  结果不得包含引用、函数值或不支持跨挂起的拥有值。外层 `Result<T, task.Failure>` 的期望类型可约束块体。
- 隔离区隐含自己的任务作用域，内部 `branch` 归它所有。首版禁止 `return` 跳出隔离区，
  `break`／`continue` 只能指向区内循环；内部独立 branch 或函数仍使用自己的控制流规则。
- `task.Failure` 是无载荷枚举：`Runtime`、`ResourceLimit`、`Host`、`Io`、`InvalidState`、
  `InvalidArgument`、`Other`。构造失败分类无需 arena 分配；首版不携带动态错误消息或调用栈。
- `isolate "connection {id}" { body }` 额外把捕获的首个错误写到标准错误。标签是普通字符串字面量或插值字符串，在进入隔离区前求值一次。
  子树清理完毕后输出一条带标签的诊断，含原始消息、可用的源码文件、行号和字节范围。独立 AOT 程序也能在源码文件移走后定位。
  返回类型仍为 `Result<T, task.Failure>`。成功、业务返回的 `Err` 和普通无标签隔离区均不自动输出。诊断写入失败仍交付原分类。
- 外部取消（包括父任务取消、race 落败）继续向内传播，不返回可被业务吞掉的 `Err`。
  观察到的 ABI 违规也不恢复。进程级故障不在语言失败隔离范围内。
- 业务返回 `Result.Err` 是正常值，因此得到 `Ok(Err(...))`；不隐式展开嵌套 Result。
  已提交状态、消息、外部副作用不会回滚；通过借用修改的数据也不会自动恢复。
- 建立边界或交付结果所需的捕获、帧和结果存储准备失败仍向外传播；恢复代码本身也可能失败。
  整个任务的指令总额等全局限额不因隔离而重置。
- 隔离区主体在当前 worker 内协作执行；符合受检只读借用条件的 join／race／branch 可跨 worker 派发，
  其余区内任务保留本地路径。交付成功或失败结果前，必须等待相关子树的远程读者与清理完成。

监督和重试可在隔离结果上显式组合。错误报告放在隔离区外时，报告自身失败仍传播；
重试必须重建已被释放的资源，不能复用已经消费的连接，也不能假设之前的外部副作用被撤销。
本轮没有新增 scope 策略参数或自动重启接口。

## 跨挂起业务的预留模式

[reservation.jk](../examples/reservation.jk) 加载 [reservation_logic.jk](../examples/reservation_logic.jk)，
示范一个进程内的库存预留。客户端在首次发送前生成 UUID，重试沿用同一 ID。第一个 `when`
按（用户、请求 ID）检查数量、登记请求并扣减库存。只有创建预留的调用者执行块外的只读资格查询。
第二个 `when` 按服务端预留编号结算库存并保存结果。回复丢失后重试会得到原订单号；
处理中重试返回 Processing，复用同一键但变更数量返回 Conflict。重复结算或迟到回复不会改动新预留。

示例同时最多保留四条记录、一个活动预留。预留在 10 个逻辑时间单位后到期；确认、拒绝或查询失败的结果从结算时起保留 60 个单位，
过期结果从预留到期时起保留 60 个单位。到达保留截止时间，同一键可作为新请求受理。
容量已满时，新请求返回 Busy，已有记录仍可重放。准入前的 Busy、数量无效和库存不足均不占用记录。

取消不会执行请求的收尾代码。独立清理方可调用 `expire`，下一次准入或结算也会检查到期记录。
示例注入逻辑时间以验证边界，部署时应在准入、结算和定时清理时分别读取当前单调时钟。
重放保证限于同一进程和保留窗口；进程重启会丢失记录。示例中的远程查询不产生副作用。

从仓库根目录运行：`cargo run -- run examples/reservation.jk`；可加 `--task-workers 3` 验证 Parallel。

[examples/vm.jk](../examples/vm.jk) 演示加载、调用、重载和关闭，依次输出 `42`、`100`：

```bash
cargo build --release
./target/release/joky run examples/vm.jk
./target/release/joky build examples/vm.jk -o /tmp/vm-demo
/tmp/vm-demo
```

原生构建使用配套 runtime archive；安装与查找规则见
[README](../README.md#安装与产物)。

C 嵌入接口见 [include/joky_vm.h](../include/joky_vm.h)，可运行示例为
[examples/vm_runtime.c](../examples/vm_runtime.c)。

## 时长字面量与 `joky/time`

`250ms`、`1.5s`、`2min` 和 `1h` 产生 `joky/time.Duration`，无需为字面量显式导入模块；
关闭 prelude 时同样可用。命名类型或调用构造方法时使用 `import joky/time.{type Duration}`。
Duration 是独立的 Copy 记录类型，内部表示非负的 UInt64 纳秒数，不与整数隐式互换。

| 后缀 | 单位 | 纳秒数 |
|------|------|--------|
| `ns` | 纳秒 | 1 |
| `us` | 微秒 | 1,000 |
| `ms` | 毫秒 | 1,000,000 |
| `s` | 秒 | 1,000,000,000 |
| `min` | 分钟 | 60,000,000,000 |
| `h` | 小时 | 3,600,000,000,000 |

后缀区分大小写，紧邻十进制数字；支持小数和数字之间的单个下划线，例如 `1_000.5ms`。
转换使用精确十进制计算，不经过浮点数。结果必须是整数纳秒且不超过 UInt64 最大值：
`0.1us` 合法，`0.1ns`、负值、溢出、指数记法和十六进制时长均拒绝。
时长不能直接作为模块/关联常量或模式；`#every` 接受正时长字面量。
`domain.after/every`、`domain.deadline_after` 和 session 的 `idle_timeout` 均使用 Duration，
不再接受无单位的整数毫秒；例如 `#every(1000)` 改为 `#every(1s)`，`idle_ms = 1000` 改为 `idle_timeout = 1s`。

`Duration.from_nanos(UInt64)` 直接构造；`from_micros`、`from_millis`、`from_secs`、
`from_mins`、`from_hours` 返回 `Option<Duration>`，换算溢出时返回 None。
`as_nanos`、`as_micros`、`as_millis`、`as_secs`、`as_mins`、`as_hours` 返回 UInt64，
换算到较粗单位时向下取整。`is_zero()` 判断零时长，`compare(other)` 返回 -1、0 或 1；
`checked_add(other)` / `checked_sub(other)` 返回 Option，溢出或不足时返回 None。
支持 Eq 等值比较，以及通过 `joky/ops.Add` 派发的 `+`：`1h + 30min`。
加法溢出时报 `Duration addition overflow` 运行时错误，不环绕；需要恢复时使用 `checked_add`。
其他时长算术运算符、大小比较运算符及 `+=` 尚不支持；`#every` 仍只接受单个字面量。

Duration 实现 Show，支持打印、插值和 `to_text()`。输出使用精确的十进制单位：
整小时/整分钟优先，否则选择秒、毫秒、微秒或纳秒，并去掉无意义的小数尾零；零输出 `0ns`。
可运行示例见 [durations.jk](../examples/durations.jk)。

### 单调时刻 `Instant`

`import joky/time.{type Instant}` 提供用于耗时和截止等待的 Copy 值；字段私有，不能自行构造坐标。
`Instant.now()` 使用当前执行器的时钟，HostExecutor 注入的虚拟时钟同样生效。
`checked_add(Duration)` / `checked_sub(Duration)` 返回 `Option<Instant>`，坐标越过 UInt64 纳秒范围或早于该时钟起点时返回 None。
`duration_since(earlier)` / `elapsed()` 返回 `Option<Duration>`，逆序或跨时钟返回 None；
`compare(other)` 返回 `Option<Int32>`（-1、0、1），跨时钟返回 None，不提供大小运算符。

`task.sleep_until(deadline) @suspends` 等待绝对截止时间；
已经到期时可以立即完成，恢复时不重新计算相对延迟。跨时钟或宿主不能表示的截止时间报运行时错误。
Instant 的受检加法验证数值坐标范围，宿主时钟的可表示范围在等待时进一步验证。
每个独立 HostExecutor 有自己的时钟身份，克隆共享身份；即使注入同一个 Clock 对象，两个独立执行器仍不能交换 Instant。
直接驱动 continuation、阻塞驱动和 Parallel worker 共用进程系统时钟身份。
Instant 不用于持久化或跨进程传递，也不能转换为 Unix 时间；读取它不会登记逐个时间句柄或向任务 arena 分配对象。

### UTC 时间戳 `Timestamp`

`import joky/time.{type Timestamp}` 提供字段私有的 Copy 值。支持公历 UTC 年份 0001..9999，
以向下取整的 Unix 秒和非负纳秒小数保存时间；不表示闰秒。
`Timestamp.now()` 读取一次系统墙钟，当前接口向下取整到微秒；墙钟可能被调整，不用于度量耗时。
值的构造、运算与文本转换保留纳秒精度，实际墙钟分辨率取决于操作系统。

| 接口 | 行为 |
|------|------|
| `from_unix_secs/millis/micros/nanos(Int64)` | 返回 `Option<Timestamp>`，超出日期范围返回 None |
| `from_unix_parts(seconds: Int64, nanos: UInt32)` | 返回 Option，要求秒在范围内且 nanos 小于十亿 |
| `as_unix_secs/millis/micros()` | 返回 Int64，向下取整；例如 Unix -1ns 转为毫秒是 -1 |
| `as_unix_nanos()` | 返回 `Option<Int64>`，无法用 Int64 纳秒表示时返回 None |
| `subsec_nanos()` | 返回 UInt32，范围 0..999999999 |
| `checked_add/sub(Duration)` | 返回 Option，超出日期范围返回 None |
| `duration_since(earlier)` | 返回 `Option<Duration>`，逆序或超过 UInt64 纳秒时返回 None |
| `compare(other)` | 返回 -1、0 或 1；还支持 Eq |
| `parse(&String)` | 返回 Option，解析下述 RFC 3339 子集 |
| `to_text()` / Show | 输出 UTC `YYYY-MM-DDTHH:MM:SS[.fraction]Z`，省略零小数和小数尾零 |

解析接受 `T`/`t`、`Z`/`z` 或显式 `±HH:MM` 偏移，以及可选的 1..9 位小数，
数字偏移归一到 UTC；必须提供秒和时区，无首尾空白。非法日期、闰秒、年份 0000、
转换后越界、超过纳秒精度和 `-00:00` 均返回 None。
其中 `-00:00` 在 [RFC 3339 §4.3](https://www.rfc-editor.org/rfc/rfc3339#section-4.3) 表示本地偏移未知；
本接口不保留该元数据，因此显式拒绝。首版没有本地时区数据库、夏令时或自定义格式模板。
可运行示例见 [time_points.jk](../examples/time_points.jk)。

## 随机数 `joky/random`

显式导入 `joky/random`；关闭 prelude 时同样可用。安全随机与可复现伪随机使用不同入口。

`random.secure_bytes(length: UInt64) -> Result<Array<UInt8>, random.RandomError>`
通过操作系统安全随机源填充普通拥有型字节数组。成功时长度恰为 length，
源不可用或部分读取失败时返回 `Err(RandomError.Unavailable)`，不返回部分数组、不回退到 Rng。
零长度返回空数组，不调用操作系统随机源；分配和容量失败沿用 Array 的终止性 ResourceLimit 错误。
数组可以移动、返回或跨挂起保留，离开作用域、失败和取消时按普通拥有型容器规则清理；
本接口没有提供专门的秘密内存或保证擦除。

这是同步接口。[getrandom 的系统读取](https://docs.rs/getrandom/0.4.3/getrandom/fn.fill.html)
在系统初始化等情况下可能阻塞，不承诺异步或硬实时行为；运行时按有界块读取并检查 worker 取消，
但不能中断正在进行的系统调用。首版不提供向用户已有缓冲区写入的公开接口，避免暴露部分失败状态。

`import joky/random.{type Rng}` 提供普通 Copy 记录，字段私有；**Rng 不用于 token、密钥或其他秘密**。
采用 [xoshiro256++ 1.0](https://prng.di.unimi.it/xoshiro256plusplus.c)，
用 [SplitMix64](https://prng.di.unimi.it/splitmix64.c) 的连续四个输出展开 UInt64 种子。
所有 UInt64 种子（包括零）都合法，不使用时间、全局状态或系统随机源隐式初始化。
同一种子与调用顺序在 JIT、解释器、AOT 和 worker 上产生相同序列；复制 Rng 会复制当前序列位置。
并行任务各自持有状态，复制不会自动创建独立随机流。

| 接口 | 行为 |
|------|------|
| `Rng.seeded(seed: UInt64) -> Rng` | 显式设种子，创建确定性状态 |
| `rng.next_u64() -> UInt64` | 需要可变借用，产生完整 UInt64 范围的下一项 |
| `rng.range(lower: UInt64, upper: UInt64) -> Option<UInt64>` | 半开区间 `[lower, upper)`；空或逆序区间返回 None 且不推进状态 |
| `random.shuffle<T>(&mut Rng, &mut Array<T>)` | 原地 Fisher–Yates 洗牌，支持拥有型元素；空数组和单元素数组不推进状态 |

范围采样丢弃小于 `2^64 mod (upper - lower)` 的候选后再取模，避免简单取模偏差；
一次调用可能消耗多个候选。合法单元素区间消耗一个候选。
`range` 的上界是 UInt64，无法表示 `2^64`；需要完整范围时使用 `next_u64()`。
当前不提供浮点分布、自动随机种子、流跳跃或密码学伪随机生成器。
可运行示例见 [random.jk](../examples/random.jk)。

## Hex 与 Base64 编解码

显式导入 `joky/hex` 或 `joky/base64`，关闭 prelude 时同样可用。
编码借用 `&Slice<UInt8>` 并返回拥有型 String；字符串可传 `text.bytes()`，数组可传
`bytes.slice(0, bytes.len())`。解码借用 `&String` 并返回 `Result<Array<UInt8>, DecodeError>`，
输出可以包含任意字节，不自动按 UTF-8 解释；需要文本时再调用 `string.from_utf8`。
输入不被消费，输出不借用输入。错误时不返回部分输出，临时拥有存储自动清理；
容量和分配失败沿用普通容器的 ResourceLimit 运行时错误。

### `joky/hex`

| 接口 | 行为 |
|------|------|
| `hex.encode(bytes)` | 每字节输出两个小写十六进制字符，无前缀 |
| `hex.encode_upper(bytes)` | 输出大写十六进制字符 |
| `hex.decode(text)` | 接受大小写或混合大小写；拒绝奇数长度、空白、分隔符和 `0x` 前缀 |

`hex.DecodeError` 有 `InvalidLength` 和 `InvalidByte(UInt64)`；偏移为原输入中从零开始的字节位置。
先检查奇偶长度，再按顺序检查字符。例如 `"0"` 为 InvalidLength，`"00xz"` 为 InvalidByte(2)。
空输入编码为空字符串，解码为空数组。

### `joky/base64`

`base64.encode(bytes)` 和 `base64.decode(text)` 使用标准字母表与规范填充。
下面的配置函数返回私有字段的 Copy 值 `base64.Encoding`，可调用 `.encode(bytes)` 和 `.decode(text)`：

| 配置 | 字母表末两字符 | 填充规则 |
|------|------|------|
| `base64.standard()` | `+/` | 输出并要求必要的 `=` |
| `base64.standard_no_pad()` | `+/` | 不输出且不接受 `=` |
| `base64.url_safe()` | `-_` | 输出并要求必要的 `=` |
| `base64.url_safe_no_pad()` | `-_` | 不输出且不接受 `=`，适合 URL token |

不自动猜测配置、不混用两种字母表、不折行，也不忽略空白。
按 [RFC 4648](https://www.rfc-editor.org/rfc/rfc4648) 的字母表和编码规则实现，
解码额外要求未使用的尾部位为零；例如 `"Zg=="` 合法，表示相同有效数据但尾部位非零的 `"Zh=="` 被拒绝。
带填充模式的长度必须是 4 的倍数，且填充只能出现在末尾；无填充模式的长度模 4 不能为 1。

`base64.DecodeError` 的种类如下。先检查整体长度，再从左到右检查数据字符，最后检查尾部位：

- `InvalidLength`：长度不符合所选配置。
- `InvalidByte(offset)`：字符不属于所选字母表，包括空白、NUL 和非 ASCII 字节。
- `InvalidPadding(offset)`：不允许的 `=`，或 `=` 出现在允许的尾部填充之外。
- `NonCanonical(offset)`：最后一个数据字符包含非零的未使用位。

offset 均为原输入的字节偏移。解码成功的 Base64 文本再用相同配置编码，会得到完全相同的文本。
首版只提供完整输入的编解码，没有流式状态或 MIME 宽松解码。
可运行示例见 [codecs.jk](../examples/codecs.jk)，包含随机字节转 URL-safe 无填充 token。

## 摘要与消息认证 `joky/crypto`

显式导入 `joky/crypto`，关闭 prelude 时也可用。一次性字节接口：

| 接口 | 行为 |
|------|------|
| `crypto.sha256(input: &Slice<UInt8>) -> Array<UInt8>` | 计算 SHA-256，返回拥有型 32 字节摘要 |
| `crypto.hmac_sha256(key: &Slice<UInt8>, input: &Slice<UInt8>) -> Array<UInt8>` | 计算 HMAC-SHA256，返回拥有型 32 字节 tag |
| `crypto.verify_hmac_sha256(key: &Slice<UInt8>, input: &Slice<UInt8>, tag: &Slice<UInt8>) -> Bool` | 使用 HMAC 库的恒定时间比较校验完整 tag；不匹配或长度不是 32 时返回 false |

输入和密钥均按原始字节处理，允许空输入、空密钥、NUL 和非 UTF-8 数据；密钥长度不限于 32 字节。
字符串使用 `.bytes()`，Array 使用 `.slice(0, bytes.len())`，也支持 FixedArray 的 Slice。
借用不会消费或保留输入；输出拥有独立存储，输入在借用结束后可修改或释放。
输出没有隐含 Hex/Base64 编码，需要文本时显式调用 `hex.encode(digest.slice(0, 32))` 等编码接口。
验证接收原始 tag，若协议传输文本，先按指定编码严格解码再调用 verify；不自动接受截断 tag。

摘要与 tag 生成没有普通错误分支：分配、资源限额或取消通过既有任务失败通道处理。
verify 的 false 只表示长度或内容不匹配；运行时失败不会伪装成 false。
恒定时间比较针对相同长度的 tag 内容，不承诺不同输入长度、密钥长度或非法 tag 长度下的整次调用耗时相同。
验证消息时使用 `verify_hmac_sha256`，不要以普通数组或字符串相等比较代替它。

底层使用 RustCrypto [sha2 0.11.1](https://docs.rs/sha2/0.11.1/sha2/) 与
[hmac 0.13.0](https://docs.rs/hmac/0.13.0/hmac/)，三后端调用同一个实现。
长输入及超过 SHA-256 块大小的密钥按块处理，在块边界检查任务取消；没有按输入长度增长的内部副本。
流式接口可用 `import joky/crypto.{ type Sha256, type HmacSha256 }` 导入：

| 接口 | 行为 |
|------|------|
| `Sha256.new() -> Sha256` | 创建空 SHA-256 状态 |
| `HmacSha256.new(key: &Slice<UInt8>) -> HmacSha256` | 创建已初始化密钥的 HMAC 状态，不保留 key 的借用 |
| `update(&mut self, input: &Slice<UInt8>)` | 将当前分块追加到摘要；空分块允许，不保留输入借用 |
| `finish(self) -> Array<UInt8>` | 消费任一种状态，返回独立拥有的 32 字节摘要或 tag |
| `HmacSha256.verify(self, tag: &Slice<UInt8>) -> Bool` | 消费状态，校验完整 tag；长度或内容不匹配返回 false |

按顺序多次 update 的结果等于对拼接字节调用一次性接口；未 update 直接 finish/verify 等于空消息。
两种状态都是私有字段的非 Copy 拥有值，可以跨挂起、移动到并行子任务并返回，但不能共享可变状态。
finish/verify 后继续使用会静态报错；verify 返回 false 同样消费状态。
状态只保存固定大小的摘要上下文，不缓存完整输入；每次 update 结束后可修改或释放输入分块，
HMAC 构造完成后也可修改或释放原密钥。update 是同步操作，按运行时分块检查取消，不主动挂起。
状态和资源控制块计入任务内存预算，正常离开作用域、提前返回、失败及取消均走拥有型资源清理，
不必等待根任务结束；finish 输出分配失败也会回收仍然存活的状态。

`joky/crypto` 没有截断 MAC 配置、密码派生或加密接口，也不改变调用者密钥存储的清理策略；
状态析构不承诺安全擦除密钥相关内存。
可运行示例见 [crypto.jk](../examples/crypto.jk)。

## 密码哈希 `joky/password`

显式导入 `joky/password`，关闭 prelude 时也可用。密码存储使用专门的 Argon2id，
不要直接用 SHA-256 或 HMAC 替代。接口返回 `Result<…, PasswordError>`：

| 接口 | 行为 |
|------|------|
| `password.hash(password: String) @suspends -> Result<String, PasswordError>` | 使用新随机盐生成可存入数据库的完整 PHC 文本 |
| `password.verify(password: String, encoded: String) @suspends -> Result<Bool, PasswordError>` | 读取 PHC 中的盐和参数，验证密码；内容不匹配为 `Ok(false)` |
| `password.needs_rehash(encoded: &String) -> Result<Bool, PasswordError>` | 同步检查格式和成本限制，再判断是否低于当前生成策略；不验证密码、不执行 Argon2 |

hash 和 verify 消费输入 String，可以跨挂起；需要保留时显式 clone。
密码按 UTF-8 原始字节处理，允许空串、Unicode 与嵌入 NUL，不做规范化、截断或预哈希；
上限是 1024 字节。是否允许空密码及其他账号策略由应用决定。

生成固定使用 Argon2id v19、`m=19456` KiB（19 MiB）、`t=2`、`p=1`、
16 字节操作系统安全随机盐和 32 字节输出。参数依据
[OWASP 密码存储建议](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html)，
实现使用 [RustCrypto argon2 0.6.0](https://docs.rs/argon2/0.6.0/argon2/)。
PHC 文本包含算法、版本、参数、盐和哈希，保存整串即可；每次 hash 都重新生成盐。

验证仅接受显式版本 19 的 Argon2id，参数必须恰为 `m`、`t`、`p`，顺序可变。
PHC 最长 512 字节，内存最多 65536 KiB、迭代最多 4 次、并行度最多 4；
同时满足 Argon2 的下限约束（`t >= 1`、`p >= 1`、`m >= 8*p`），
盐为 8–64 字节，输出为 16–64 字节。以上成本检查发生在申请工作区之前。
默认任务预算还需容纳输入、输出、工作区及后台线程栈，达到参数上限不代表一定能在默认预算内执行。
验证使用库提供的恒定时间哈希比较，不承诺不同参数或不同输入长度的整次调用耗时相同。

`PasswordError` 包括 `InvalidHash`（格式错误或缺字段）、`UnsupportedAlgorithm`（算法或版本不支持）、
`ParametersOutOfRange`（合法数字等参数超出支持范围）、`PasswordTooLong`、`Busy`、`RandomUnavailable`。
分配或任务预算失败、线程启动或后台计算失败走任务运行时错误通道，不返回 `false`。
解析存在多处错误时不保证错误优先级。

needs_rehash 在内存小于 19456 KiB、迭代少于 2、盐短于 16 字节或输出短于 32 字节时返回 true；
在上述验证范围内，更高成本不会仅因与默认值不同而被要求降级，`p` 不单独触发升级。
登录流程先 verify，成功后再 needs_rehash；需要升级时重新 hash，并由应用更新数据库。
该函数只检查元数据，不证明所存哈希正确，也不自动修改记录。

JIT、解释器与 AOT 共用实现，支持 Local 和 Parallel 任务。每个链接的运行时最多同时运行 4 个后台作业，
满额立即返回 Busy，不排队；服务可以在应用层限制登录并发并处理重试。
计算期间调用任务挂起，后台只持有私有输入副本，工作区、密码副本、请求元数据和请求的 256 KiB 线程栈额度计入任务预算。
取消会撤销结果投递，但当前 Argon2 调用不能中途打断：清理会等待该次计算及擦除结束，再回收预算。
因此取消/超时清理可能阻塞执行线程，不承诺即时返回或严格的墙钟时限。
私有密码副本和显式工作区退出时擦除；不承诺原始 String、调用者副本或全部第三方库临时存储的安全擦除。

可运行示例见 [password.jk](../examples/password.jk)。

## UUID `joky/uuid`

显式导入 `joky/uuid.{ type Uuid }`；关闭 prelude 时同样可用。
`Uuid` 是私有字段的 128 位 Copy 值，支持 Eq、Hash 和 Show，可作为 Map / Set 键，
也可以存入容器、跨挂起或传给 worker。相等比较可用 `id == other`／`id != other`，
也可调用 `id.eq(other)`（需导入 Eq）；`println(id)` 和 `id.to_text()` 输出相同规范文本。
Hash 输出只用于容器查找，不是持久化编码或密码学摘要。

| 接口 | 行为 |
|------|------|
| `uuid.v4() -> Result<Uuid, random.RandomError>` | 从系统安全随机源取 16 字节，设置版本 4 和 RFC 变体位；保留 122 个随机位 |
| `uuid.v7() -> Result<Uuid, uuid.V7Error>` | 使用当前 `Timestamp.now()` 生成 v7 |
| `uuid.v7_at(timestamp: Timestamp) -> Result<Uuid, uuid.V7Error>` | 使用指定时间生成 v7，毫秒以下向下取整，仍从系统安全随机源取随机位 |
| `id.compare(other: Uuid) -> Int32` | 按无符号网络字节序比较完整 128 位，返回 -1、0 或 1；与规范小写文本的字典序相同 |
| `id.v7_unix_millis() -> Option<Int64>` | 版本为 7 且变体为 RFC `10` 时读取 48 位 Unix 毫秒；其他值返回 None |
| `Uuid.parse(text: &String) -> Result<Uuid, uuid.ParseError>` | 只接受 36 字节的 `8-4-4-4-12` 十六进制连字符格式；接受大小写混合 |
| `id.to_text() -> String` | 返回拥有型字符串，固定小写标准格式 |
| `Uuid.from_bytes(bytes: &FixedArray<UInt8, 16>) -> Uuid` | 从固定 16 字节构造，输入仍可用 |
| `Uuid.from_slice(bytes: &Slice<UInt8>) -> Result<Uuid, uuid.ParseError>` | 运行时检查输入长度恰好为 16 |
| `id.to_bytes() -> FixedArray<UInt8, 16>` | 返回独立的固定 16 字节副本 |

字节转换按文本从左到右的网络字节序，与宿主整数端序无关；不采用 Windows GUID 的混合端序。
解析与字节转换保存任意 128 位值，不限制版本或变体，包含全零 Nil、全一 Max 和其他版本；
`v4()` 和 `v7()` / `v7_at()` 分别保证相应版本。当前不提供其他版本生成器。

`ParseError` 有 `InvalidLength` 和 `InvalidByte(offset)`。文本先检查总字节数，再从左到右检查
十六进制字符和四个连字符位置；offset 是原输入中从零开始的 UTF-8 字节偏移。
不接受首尾空白、花括号、`urn:uuid:` 前缀或无连字符的紧凑写法。
`from_slice` 长度错误只返回 InvalidLength。解析与转换不消费或借用保留输入。

v4 遵循 [RFC 9562 §5.4](https://www.rfc-editor.org/rfc/rfc9562.html#section-5.4)，
复用 `random.secure_bytes` 的失败契约：熵源不可用返回 `RandomError.Unavailable`，
不回退到普通 Rng、不返回部分 UUID；容量和分配失败仍为终止性 ResourceLimit 错误。

v7 使用 [RFC 9562 §5.7](https://www.rfc-editor.org/rfc/rfc9562.html#section-5.7) 的随机方案：
前 48 位是 Unix 毫秒，除版本和变体位外的其余 74 位为安全随机位。
时间戳不同的 v7 按毫秒排序；**同毫秒内不保证生成顺序，时钟回拨后生成值也可能小于先前值**。
每次调用独立取随机数，不维护全局计数器，也不做跨 worker 顺序协调，不承诺严格单调或绝对无碰撞。
`v7_at()` 可用于传入业务时间或可控时钟；相同时间不意味着确定性结果。

`V7Error.InvalidTimestamp` 表示时间不能放进非负 48 位 Unix 毫秒字段；验证先于随机数请求。
当前 Timestamp 范围为公元 0001..9999，因此实际接受 1970..9999，拒绝 epoch 之前的时间，
包括 `1969-12-31T23:59:59.999999999Z`。`V7Error.Random(error)` 包装原始 RandomError，
没有普通 Rng 回退或部分结果；分配、取消和 Timestamp.now 的终止性错误仍走现有任务失败通道。

从外部 UUID 读取的 v7 时间戳可以达到 `281474976710655` 毫秒；
这超过当前 Timestamp 的公历上限，转为 Timestamp 时仍须处理 `Timestamp.from_unix_millis` 返回 None。
可运行示例见 [uuid.jk](../examples/uuid.jk)。

## 内置标准库 `joky/task`

`joky/task` 需要显式导入，关闭 prelude 时也可使用。等待函数返回 Unit：

| 接口 | 行为 |
|------|------|
| `yield_now() @suspends` | 主动返回一次 Pending；恢复后完成，让 join/race 继续轮询其他分支 |
| `sleep(duration: Duration) @suspends` | 使用单调时钟等待指定时长；保留纳秒精度，零时长可以立即完成，无法表示的截止时间报告运行时错误 |
| `sleep_until(deadline: Instant) @suspends` | 等待当前时钟中的绝对时刻；到期可立即完成，跨时钟报运行时错误 |

```joky
import joky/io.{println}
import joky/task

fn report_int32(value: Int32) { println(value) }
fn main() @suspends {
    task.yield_now()
    task.sleep(10ms)
    report_int32(42)
}
```

`joky run`、`joky run --interpreter` 和 `joky build` 都支持无参数的挂起 main，返回 Unit 或 Int32；
退出码与同步 main 一致：Unit 为 0，Int32 取低 8 位，运行失败为 1。
挂起效果仍沿调用链检查，不引入 await，也不会把同步调用自动转换为挂起调用。
完整例子见 [async_main.jk](../examples/async_main.jk)。

`task.timeout<T, F: FnOnce() @suspends -> T>(duration: Duration, operation: F) @suspends`
返回 `Result<T, task.Timeout>`，在操作和等待之间执行 race。操作先完成时返回 Ok，
计时分支先完成时返回 Err；返回前取消并清理未获胜分支及其拥有资源。操作自身的 Result 保留在 Ok 内，
不会自动展平；运行时失败沿任务树传播，不转换成 Timeout。

```joky
let message = "completed"
let result = task.timeout(250ms, move || @suspends {
    task.sleep(1ms)
    message
})
println(result!)
```

该片段放在挂起函数内；此处返回 message 的所有权，因此需要 move。只读取外部值时可省略 move。
超时是协作式的，不能抢占同步死循环或长时间不让出的操作；零时长也不保证必然超时，
立即完成的操作仍可能先赢得 race。需要借用外部资源的挂起操作可直接使用 race 子任务块。

CLI 的阻塞驱动器在定时器就绪前休眠，选择所有存活分支的最早截止时间；恢复不会重放已完成的副作用。
Local 使用宿主时钟协作调度；Parallel 使用真实单调时钟唤醒实际等待的任务。
定时器均不承诺精确唤醒时间或 CPU 公平性，不提供抢占式调度。
race 取消或任务失败时，唤醒信息随帧清理，不留下定时线程或已取消的定时器注册。
阻塞驱动器遇到 Pending 且没有支持的唤醒来源时才报错；不会对任意宿主回调无限忙轮询。
外部事件使用 [HostExecutor](#rust-宿主驱动任务) 的线程安全唤醒令牌，可中断阻塞等待；
I/O 通过 `runtime::reactor::IoSource` 登记到内置 Mio Reactor，虚假就绪后须重新尝试并在 WouldBlock 后 rearm。

Rust 的 `runtime::driver::block_on(task)` 消耗标量 continuation，优先使用 `VmEngine::prepare_async`
确保首次 poll 已有时钟/唤醒/Reactor 上下文；已启动的普通任务仍可传入。成功返回原始结果位，
失败会取消并清理任务。C/AOT 使用 `joky_cps_block_on` 驱动新建根帧，传入编译器报告的完整槽数；
终态释放子任务及 arena 后保留根帧结果，调用方仍需 frame_free。
公共 C 接口见 [joky_cps.h](../include/joky_cps.h) 与 [joky_task.h](../include/joky_task.h)。

## 内置标准库 `joky/string`

String 拥有合法 UTF-8，允许内部 NUL。它不是 Copy：赋值、按值参数和返回会移动，
`clone()` 显式复制，`release()` 消费并提前释放；作用域结束、失败和取消自动清理。
字面量直接构造预算内的独立 String，构造后不依赖模块常量。`var` 可重新绑定，
`&mut String` 只允许整体替换，例如 `mem.replace(&mut text, next)`，不提供可写字节。

String 固有方法由默认 prelude 提供；关闭 prelude 时显式 `import joky/string`。
同名模块函数使用显式共享引用，方法接收者沿用自动借用：

```joky
import joky/string

fn inspect(text: &String) -> Option<UInt64> {
    let needle = "🙂"
    string.find(text, &needle)
}
fn sample() -> UInt64 {
    let text = "中🙂\0tail"
    let copy = text.clone()
    text.release()
    copy.byte_length()
}
```

| 方法 / 模块函数 | 返回值与行为 |
| --- | --- |
| `String.new()` | 拥有空串 |
| `text.clone()` / `string.clone(&text)` | 独立复制，不消费输入 |
| `text.release()` / `string.release(text)` | 消费并提前清理 |
| `text.byte_length()` / `string.byte_length(&text)` | UInt64，UTF-8 字节长度 |
| `text.is_empty()` | Bool |
| `text == other` / `text != other` | Bool，通过 Eq 按字节内容比较，自动借用两侧，不移动 String |
| `text.eq_ignore_ascii_case(&other)` | Bool，仅忽略 ASCII 字母大小写，非 ASCII 字节必须相同；不分配转换后的文本 |
| `text.to_ascii_lowercase()` | 独立 String，仅将 ASCII A–Z 转成 a–z，其他字节保持原样 |
| `text.to_ascii_uppercase()` | 独立 String，仅将 ASCII a–z 转成 A–Z，其他字节保持原样 |
| `text.replace(&from, &to)` | 独立 String，按从左到右的不重叠匹配替换全部命中；新插入文本不再参与匹配 |
| `text.find(&needle)` / `string.find(&text, &needle)` | Option<UInt64>，首次命中的字节偏移；未命中 None，空 needle 为 Some(0) |
| `text.starts_with(&prefix)` | Bool，空前缀为 true |
| `text.ends_with(&suffix)` | Bool，空后缀为 true |
| `text.contains(&needle)` / `string.contains(&text, &needle)` | Bool，按 UTF-8 内容查找；空 needle 为 true |
| `text.split_once(&separator)` | Option<(String, String)>，在首次命中处切分，不含分隔符；未找到为 None，空分隔符得到 `Some(("", 原文本副本))` |
| `text.strip_prefix(&prefix)` | Option<String>，去除一次匹配前缀；未匹配为 None，空前缀返回原文本副本 |
| `text.strip_suffix(&suffix)` | Option<String>，去除一次匹配后缀；未匹配为 None，空后缀返回原文本副本 |
| `text.trim()` | String，去除两端 Unicode White_Space 字符，保留中间空白；不去除零宽空格或 BOM |
| `text.trim_start()` | String，仅去除开头的 Unicode 空白 |
| `text.trim_end()` | String，仅去除结尾的 Unicode 空白 |
| `String.from_utf8(data)` / `string.from_utf8(data)` | Result<String, Utf8Error>，成功验证后转移 Array<UInt8>，失败也消费并清理输入 |
| `text.bytes()` / `string.bytes(&text)` | 只读 &Slice<UInt8>，依赖整个输入 String；不分配或复制载荷 |
| `text.into_bytes()` / `string.into_bytes(text)` | 消费式 Array<UInt8>，转移原存储及容量 |
| `text.substring(start, end)` / `string.substring(&text, start, end)` | Option<String>，复制半开字节范围；逆序、越界或非 UTF-8 边界为 None |
| `text.runes()` / `string.runes(&text)` | Runes，借用原文本的惰性 Rune 迭代器，实现 SharedIterator；不分配或复制文本 |
| `text.rune_count()` | UInt64，Unicode 标量数量 |
| `text.next_rune(offset)` | Option<(Rune, UInt64)>，标量和下一字节偏移；末尾 None，非法偏移为带源码位置的终止性 RuntimeError |
| `left.concat(&right)` / `string.concat(&left, &right)` | 独立 String，不消费两侧输入，组合长度沿 Array.reserve 受检 |
| `string.join(&parts, &separator)` | String，借用 Array<String> 与分隔符，返回独立拼接结果；总长度受检 |
| `text.split(&separator)` / `string.split(&text, &separator)` | Array<String>，复制各项；空分隔符按 Rune 边界切分，不添加首尾空项 |
| `text.lines()` / `string.lines(&text)` | Array<String>，按 LF / CRLF 分行并去掉换行符；保留中间空行，末尾换行不额外产生空项，空文本得到空数组 |
| `text.split_whitespace()` / `string.split_whitespace(&text)` | Array<String>，按 Unicode White_Space 切分；合并连续空白、忽略两端空白，空文本或全空白得到空数组 |

`replace` 的 from 为空时，在每个 Rune 边界（包含首尾）插入 to，例如
`"é中".replace("", "-")` 得到 `"-é-中-"`；输入为空时得到 to 的副本。
非空 from 未命中时返回输入副本，to 为空时删除命中的内容。所有输入均为借用；
返回的文本可在输入释放后继续使用，输出增长沿用 Array 的容量与任务预算检查。
ASCII 大小写接口不进行 Unicode 大小写折叠或规范化，例如 `"É"` 与 `"é"` 不相等。

String 的 `==` / `!=` 按 UTF-8 字节内容比较，支持拥有值、共享/独占引用、内联字段、
数组下标与临时字符串；按从左到右各求值一次，仅在比较期间借用，两侧仍可继续使用。
无需 prelude 或显式导入；不进行 Unicode 规范化、隐式转换或排序，String 默认没有 Add 实现。
`equals` 和 `Eq` 继续保留，与相等运算复用同一内容比较实现。

byte_length、equals、find 等只读查询不消费输入、不创建新的拥有文本，偏移不表示字符数或显示宽度。
非法 UTF-8 与空句柄不能成为合法语言 String。命名借用阻止移动、release 与冲突替换；
单独 String 可跨 Pending 并移动到 join/race 分支，`&String` 也可在拥有者存活时跨挂起。
String 和 StringBuilder 支持同步记录、枚举、Option/Result、元组、泛型、Array 元素及 Map value，
嵌套拥有者随移动、消费匹配、作用域退出和失败递归清理。它们仍是非 Copy；容器读取使用
`borrow_ref`，不能通过 Copy `get` 复制文本。完整存储树无引用的 Array、Map、StringBuilder 和其他拥有聚合可跨普通语言挂起；
无引用元素的数组视图同样可跨语言挂起；含引用元素的 Array 仍受限制。
String Map key 已支持借用式内容协议和查询，接口见上文 key 协议。

join 不消费输入，空数组得到空串，单元素也生成独立文本，空分隔符表示直接连接。
split 按非空分隔符从左到右不重叠匹配，保留头尾和相邻分隔符产生的空项；空输入得到一个空项。
空分隔符则按 Unicode 标量切分：`"中🙂".split("")` 得到 `["中", "🙂"]`，`"".split("")` 得到空数组；
组合字符分别成项，不按字形簇切分。
各项均复制内容，释放输入后仍可使用；部分构造失败会清理已完成项，分配失败仍为终止性 ResourceLimit。
示例见 [string_collections.jk](../examples/string_collections.jk)，三后端输出 5、11、6。

`lines()` 只识别 `\n` 和 `\r\n`，单独的 `\r` 保留为文本内容；不去掉行内或两端空格。
`split_whitespace()` 与 `trim` 使用相同的 Unicode 空白判定，不把零宽空格或 BOM 当作分隔符。
两者都借用输入并复制输出项，原文本释放后数组仍可独立使用。

`runes()` 可直接用于 `for rune in text.runes()`，元素为 Rune；也可用 `iter.step_shared` 逐步读取，
耗尽后始终返回 None。迭代器保留原 String 的共享借用，最后使用前不能移动、释放或替换原文本。
需要独立拥有的文本数组时用 `split("")`。

UTF-8 验证严格拒绝过长编码、孤立续字节、代理项、超出 U+10FFFF 的编码及截断序列，不做替换解码。
`joky/string` 导出 Copy 记录 `Utf8Error { code: Utf8ErrorCode, offset: UInt64 }`；
`Utf8ErrorCode.InvalidSequence` 表示已有字节非法，`UnexpectedEnd` 表示合法序列前缀被截断。
offset 始终指向第一个非法序列的起始字节。错误不拥有文本；分配失败仍为终止性 ResourceLimit。
公开 bytes 不能写入或逃逸来源；活动视图阻止 String 移动、release、into_bytes 和整体替换。
into_bytes 后数组可修改，再构造 String 必须重新经过 from_utf8 验证。
substring 的 start/end 为 UInt64 字节偏移，合法空范围返回拥有空串，结果在输入释放后仍可使用。
rune_count 不计算用户感知字符或显示宽度：`"e\u{301}"` 有两个 Rune。

导入 `joky/string`（默认 prelude 已导入）后，Int32、Int64、UInt32、UInt64 提供
`value.to_string() -> String`，输出无前缀、无前导零的十进制；负数带 `-`，最小负数也正确处理。
字符串不提供 `+` 或隐式数值转文本；已支持的插值通过 Show 显式格式化表达式，见[Show、print / println 与字符串插值](#showprint--println-与字符串插值)。完整示例见
[string_queries.jk](../examples/string_queries.jk)。

Rust 根入口 `call_string_0/1` 接收零参数或一个 `&str`，返回宿主拥有的 Rust String；
挂起版本 `call_async_string_0/1` 返回 StringContinuation，完成后 `take_result()` 仅提取一次。
输入复制进任务 arena，输出在 arena 释放前复制到宿主，重载或销毁 VM 不改变已取得文本。
失败与取消没有文本结果。数字槽 API 拒绝文本入口。

宿主文本通过显式 `register_text_fn` / `register_text_suspending_fn` 注册；
需要代码 owner 或完整帧槽数时使用对应 `register_owned_text_*`。
输入使用 `JokyText { data, byte_length }` 借用描述符，直接引用受保活的原载荷；
返回描述符在有效期内校验并复制。同步输入仅在调用期间有效，CPS 输入保活到完成或取消。
旧长度前缀 ABI、旧文本注册 API 和五个旧 C 查询已删除；VM 文本 C 入口改用 `_v2` 后缀，
接收 `const JokyText *`，需要重新编译宿主绑定与 AOT 对象。
新 AOT 文本出口由 `AotCompiler::text_exports_v2()` / `text_header_v2()` 给出符号和 C 原型，
结果使用 JokyOwnedTextV2 与配套释放函数。完整布局和生命周期见[架构说明](architecture.md#宿主与字符串-abi)。

同步调用普通 C 文本 API 可使用 `VmEngine::register_text_ffi_fn`，源码沿用 `extern fn`。
首版支持最多四个 `String` / `&String` 参数及 String、整数或 Unit 返回值。注册描述符指定
指针/长度或 NUL 输入、借用/外部拥有输出或受控写缓冲区；内部 NUL、非法 UTF-8、超长输出
和宿主错误均在边界失败。String 输出在输入失效和外部释放前复制成语言拥有值。
AOT 使用 `AotCompiler::register_text_ffi_fn` 注册同一签名，并通过 `text_ffi_header_v1()`
生成描述符声明。该注册不开放源码裸文本指针、公开 CString、任意 C 原型推导或异步保留。

可执行示例：[Rust 注册与 AOT 生成](../examples/text_ffi.rs)、[C 分配/释放适配](../examples/text_ffi.c)。
Rust 示例调用真实 `strlen(const char *)`，输入上限 127 字节、含 NUL 输出上限 128 字节，
返回对调用期临时输入的借用；C 示例调用 `char *foreign_duplicate(const char *)`，返回
malloc 分配的 UTF-8，由适配器移交凭据并交给 free 释放，分配失败返回非零状态。

```sh
cargo run --example text_ffi -- /tmp/joky-text-ffi
cargo build --lib
cc -Iinclude -I/tmp/joky-text-ffi examples/text_ffi.c /tmp/joky-text-ffi/text_ffi.o \
  target/debug/libjoky.a -o /tmp/joky-text-ffi/demo
/tmp/joky-text-ffi/demo
```

上例为 macOS 本地链接命令；Linux 按 runtime 链接要求追加 `-ldl -lpthread -lm` 等系统库。
详细布局、长度计数和释放不变量见[宿主与字符串 ABI](architecture.md#宿主与字符串-abi)。

### Show、print / println 与字符串插值

`import joky/show.{type Show}` 导入静态显示协议；实现写入调用者的 StringBuilder，
不消费或保留输入、输出的借用。签名如下，调用沿用普通 trait 的单态化与一致性规则：

```joky
pub trait Show {
    fn show(&self, output: &mut StringBuilder) @noescape
}
```

内置实现覆盖八种整数、Float32/Float64、Bool、Rune、Unit、String，以及元素满足 Show 的
Array、Option、Result 和 key/value 都满足 Show 的 Map。整数为十进制；浮点沿用 to_text，
包括 `-0`、`NaN`、`inf`；Bool 为 true/false，Unit 为 `{}`，Rune 和 String 原样输出。
Array 为 `[a, b]`，Option 为 `Some(a)` / `None`，Result 为 `Ok(a)` / `Err(e)`，
Map 为 `{k: v, ...}`，顺序沿用其无序容器契约。Show 是显示文本，不是带引号转义的序列化格式。
自定义记录/枚举须显式实现，当前不提供自动派生或元组实现。

整数解析错误、UTF-8 错误，以及 `fs.IoError`、`fs.ReadTextError`、`fs.WriteError` 和
`io.ReadError` 均可传给 `eprintln(error)` 或用于字符串插值。解析错误显示从零开始的字节偏移，
如 `UInt16.parse("65536")` 的错误显示为 `integer out of range at byte 4`。
文件 I/O 错误显示类别名及非空的宿主消息，如 `PermissionDenied: access denied`；
包装读取错误沿用底层原因，完整写入失败另显示已确认写入的字节数。程序分支可继续匹配原错误类型与字段。

标准库公开错误与无载荷枚举也实现 Show：任务失败／超时、准入／停机、状态域／outbox、
TCP／TLS／HTTP、JSON／typed、base64／hex／UUID、随机数／密码以及 VM 加载／迁移错误。
无载荷状态枚举显示简短名称；HTTP Method 使用 `GET`／`POST` 等大写方法名，日志级别使用
`DEBUG`／`INFO`／`WARN`／`ERROR`。`http.Status` 含 Other 载荷，不在此无载荷枚举范围内。

错误以可读原因显示，包装错误保留底层原因。例如 `task.Failure.Io` 为 `I/O failure`，
HTTP 连接错误添加 `HTTP connection failed: `；TCP I/O 错误在存在 OS 错误码时追加
` (OS error N)`。JSON 数值／解码错误保留从零开始的字节偏移，typed 映射错误追加
JSON Pointer（`~`／`/` 转义），空路径显示 `at root`。VM 加载错误保留非空路径，
诊断在有区间时追加 `at bytes start..end`。格式化仅借用错误及其拥有型字段，可重复显示或继续匹配。
显示文本不是结构化序列化格式，程序分支仍应匹配类型与变体。

`joky/show` 的 `to_text(&value) -> String` 生成拥有型文本，
`append(&value, &mut output)` 向既有 builder 追加。
默认 prelude 导入 `joky/io` 的 `print` / `println` 和 `eprint` / `eprintln`；关闭 prelude 时可显式
`import joky/io.{print, println}`。它们接受 `&T`，要求 `T: Show`，
print 无换行，println 添加一个 LF。先完成整次格式化，再通过共享的 TextViewV2 宿主入口
写入 stdout，支持 UTF-8 与内嵌 NUL；写入失败记录运行时错误，已输出的前缀不回滚。
CLI 不再预注册类型专用打印宿主。
内置输出可在 Parallel worker 中调用；一次调用完成格式化后，持 stdout 锁写入全部字节并刷新。
无换行的 `print` 也在返回前刷新，JIT、解释器和原生程序一致；刷新失败同样记录运行时错误。
不同任务的调用顺序未指定，多次 print／println 不构成一个原子批次；其他绕过该 stdout 锁的
宿主写入不在保证范围内。输出仍是同步操作，可能阻塞当前 worker；取消不撤销已写入字节。
自定义 Show 若调用 Local 宿主，不能因最后调用了内置输出而获得并行资格。

```joky
fn main() {
    let count = 42
    let message = "count={count}, next={count + 1}"
    println(message)
    println(count)
    println(count + 1)
    println("again={message}")
}
```

普通函数调用支持受限自动共享借用：已知函数的形参为 `&T`，且该参数具有
自动推导或显式契约提供的不逃逸保证时，可以省略 `&`。泛型推断从输入值推断 T，
仍检查 trait 约束；已经是引用的输入沿用原有引用转换规则，不再包一层引用。
`&mut T` 实参继续显式写 `&mut`；按值形参继续按 Copy 或移动规则处理。
同步与挂起调用均支持；具有 `@noescape` 契约的函数值也支持此自动转换，
没有该契约的函数值仍需显式引用。`join`／`race` 的直接调用分支遵循同一规则。

拥有型局部/拥有字段直接临时借用，打印不移动输入。Copy 输入在各自实参位置求值并复制到
临时存储；拥有型表达式结果只求值一次，移动到临时绑定后借用。实参从左到右求值，
临时绑定跨挂起保活到整次调用结束，再按逆序清理；后续实参求值、被调用函数失败时仍清理。
取消先停止借用它的子任务，再释放临时值。`join`／`race` 直接分支的实参在父任务求值，
其临时值保活到整组完成或取消清理结束；块分支内的调用按自身调用边界清理。
别名冲突、借用逃逸和引用存储契约仍由普通借用检查验证。

挂起调用者可直接打印标量，并在每次同步调用结束后继续挂起；显式 `println(&count)` 同样支持。
Copy 局部值及其内联字段可在恢复后再次借用。无引用拥有状态和 StringBuilder
可在挂起函数内借用；自动借用仍要求被调用函数的对应参数具有不逃逸保证。
后续实参可以挂起，例如 `read(count, suspending_call())` 保留先前建立的局部借用，
并继续检查后续实参是否冲突访问该位置；求值顺序仍从左到右。

普通 `"..."` 和三引号字符串默认支持插值；`r` 原始字符串不插值。`f"..."` 前缀已移除。
`{expr}` 接受完整表达式（块、函数调用、嵌套插值均可），要求结果实现 Show；
若结果为共享引用，则显示它指向的值。表达式从左到右求值且只求值一次。
拥有型局部/字段仅临时借用，Copy 值可以复制到临时绑定，临时拥有结果在该段显示后清理。
花括号不再是普通文本：`{{` / `}}` 输出字面量花括号，`\n`、`\u{...}` 等转义照常解码；单行字符串的文本段不能直接跨行，三引号文本可以跨行，
插值表达式内可使用正常换行与注释。空表达式、未闭合或孤立右花括号报错，
格式规格如 `{value:.2}` 尚未支持。嵌套插值最多 64 层。

插值隐式引用内置 show/string 定义，`--no-prelude` 下也可使用；自定义 Show impl 的 trait
仍须显式导入。展开使用不可由源码拼写的局部名和模块别名，不捕获用户同名变量或 helper。
所有显示都复用 StringBuilder、任务预算、借用和所有权检查；分配或 Show 失败不会
返回半成品 String。插值可直接放在挂起函数中；各显示调用仍同步执行，
表达式中的显式挂起按其活跃引用的类型与来源检查。

### StringBuilder

`import joky/string.{type StringBuilder}` 导入构造器。它是非 Copy 的拥有值，私有存储为
Array<UInt8>；公开操作成功后内容始终是合法 UTF-8。构造器可以按值移动、传参和返回，
追加、reserve 和 clear 需要 `var` 绑定或 `&mut StringBuilder`，只读查询使用共享借用。

| 接口 | 返回值与行为 |
| --- | --- |
| `StringBuilder.new()` | 空构造器，零字节容量 |
| `StringBuilder.with_capacity(n)` | 预留 n 字节容量；n 为 UInt64 |
| `StringBuilder.from(&text)` | 复制文本，不消费输入；容量按输入字节数预留 |
| `builder.push(rune)` | 追加一个 Rune 的完整 UTF-8 编码；包括 NUL |
| `builder.push_str(&text)` | 追加已有 String，不消费或修改输入；允许空串 |
| `builder.byte_length()` / `capacity()` | UInt64；分别为当前字节长度和总字节容量 |
| `builder.reserve(additional)` | 确保容量至少为当前长度加 additional；不是在当前容量上累加 |
| `builder.clear()` | 清空内容并保留容量 |
| `builder.finish()` | 消费构造器，将原缓冲区转移为不可变 String，不复制载荷或重新编码，保留多余容量 |
| `builder.release()` | 消费并提前释放；作用域结束或失败也自动清理 |

所有方法均在构造器类型上提供；String 用 `String.new()` 构造。
StringBuilder 不公开字节字段、可写切片或原始指针，不能写入任意字节制造非法 UTF-8。
长度、容量和增长受检，扩容时同时计费旧、新存储的峰值；分配失败终止并清理部分构造。
finish 仅转移文本存储，不承诺所有辅助工作永远零分配。

```joky
import joky/string.{type StringBuilder}

fn greeting(name: &String) -> String {
    var builder = StringBuilder.new()
    let prefix = "Hello, "
    builder.push_str(&prefix)
    builder.push_str(name)
    builder.push('!')
    builder.finish()
}
```

可运行示例见 [string_builder.jk](../examples/string_builder.jk)。finish/release/移动后不能继续
使用原构造器；共享借用与修改冲突会被拒绝。StringBuilder 拥有值可跨挂起移动，
也可通过整个对象的 `&mut StringBuilder` 在内部挂起方法中追加；独占权限持续至调用完成或取消。
挂起函数可以调用同步 helper，在 helper 内构造并 finish，接收独立 String 后继续挂起；
解释器时间片可能中途暂停同步 helper，取消仍清理当前已初始化的字节。
无引用拥有聚合的 CPS 存储、转移和清理见[网络基础阶段](network-runtime.md#6-net1a-分步实施)。

## 跨挂起借用

跨挂起借用统一按存储、生命周期和访问权限检查。支持无引用 Copy 局部值及其字段、
完整存储树无引用的拥有值及其无引用 Copy 字段，以及这些容器的元素、Element 和 Slice 视图。
字段的显式借用与 Eq 比较产生的隐式借用沿用同一规则，右侧表达式挂起时左侧仍保持借用。
`&T` / `&mut T` 可跨挂起保存、传入挂起函数，或进入 join/race、scope/branch。
接收者方法沿用自动重借用，普通挂起函数实参使用显式 `&` / `&mut`。
挂起返回值仍不开放拥有对象、Element 或 Slice 的引用；普通 Copy 引用返回继续跟踪输入来源。

被借用存储必须保持原位置并活到调用完成或取消。共享引用可并发读取；独占引用期间禁止冲突访问。
Copy 局部的明确不重叠字段可分别借用；普通容器 API 的元素和切片仍借用整个原容器，
不因索引或区间不同而允许多个独占借用。活跃视图阻止冲突修改、扩容、清空、移动、覆盖和释放；
最后使用后恢复权限。序列模式已证明不重叠的元素与余段沿用其原有规则。

静态分支的借用保持到组合结束，动态分支的捕获保持到所属 scope join。
scope 主体直接声明的局部值保留到 join 完成；return、break、continue 也先 join 再清理。
普通嵌套块或循环体的局部值不能被更外层 scope 的子任务借用到其词法范围之外。
取消先停止并清理子调用，再释放父存储；已经完成的修改保留，取消不回滚。

跨挂起不授予存储引用的权限。局部值和容器内部引用不能存入任务 arena，不能逃逸原拥有者；
传给可能保存引用的 helper 时，仍须通过函数体推导或 `@noescape` 证明对应参数不保留借用。
这个参数级契约同样适用于静态和动态子任务，仅有分配能力不会延长所有输入的借用。
来源和借用链穿过 helper 返回、泛型、别名、字段投影和分支合流。
受检异步宿主借用 v1 可接收符合其 C 布局要求的局部或元素引用，stop 返回前必须同步停止访问。

显式 Arena、dyn、闭包、FixedArray 值/引用及含引用存储的拥有者仍遵守各自限制；
容器/Element/Slice 的聚合存储和宿主 ABI 没有开放。解释器内部时间片仍保留调用帧与借用目标。
通过独占包装引用可以直接给拥有字段赋值，需要取回旧值时使用 `mem.replace`。

用例 [suspending_borrows.jk](../tests/fixtures/suspending_borrows.jk) 覆盖局部、字段、容器视图和并发；
[suspending_borrow_cleanup.jk](../tests/fixtures/suspending_borrow_cleanup.jk) 覆盖退出与取消清理；
[async_borrowing.jk](../tests/fixtures/async_borrowing.jk) 覆盖异步宿主的局部及元素引用。
[async_owner_views.jk](../tests/fixtures/async_owner_views.jk) 覆盖异步方法、递归和字段替换；
[async_owner_tcp.jk](../tests/fixtures/async_owner_tcp.jk) 展示保存 stream、数组缓冲与偏移的异步接收对象。

## 停机通知 joky/shutdown

显式导入 `joky/shutdown`。这是独立的、一次触发后保持状态的通知对象，不会自行取消任务或退出进程。
支持 Local 与 Parallel 执行器。独立拥有的 Controller 可跨 worker 转移；用 `share()` 为各任务创建句柄。
同一任务树的 `join`、`race` 和动态 `branch` 也可借用 `&shutdown.Controller`。
接收方共享同一个通知状态，可查询、等待、请求停机，也可在嵌套子任务中再次借用。
作用域汇合后归还借用。取消等待只注销该等待者。Signals 的订阅归创建它的任务所有。

| 接口 | 结果与行为 |
| --- | --- |
| `shutdown.create() @suspends` | 创建独立的 Controller，不注册进程信号 |
| `shutdown.with_signals() @suspends` | Result<SignalScope, SignalError>；创建控制器并持有 SIGINT/SIGTERM 订阅 |
| `signals.controller()` | 借用 SignalScope 内的 Controller，返回 &Controller；借用期间整个信号作用域保持存活 |
| `controller.share() @suspends` | 返回共享同一状态的独立拥有句柄；释放一个句柄不关闭其他句柄 |
| `controller.request() @suspends` | Bool，首次请求返回 true，后续返回 false |
| `controller.requested() @suspends` | Bool，查询是否已经收到请求 |
| `controller.reason() @suspends` | Option<Reason>，不消费通知 |
| `controller.wait() @suspends` | Reason；未请求时挂起，已经请求时立即完成 |
| `controller.subscribe_unix() @suspends` | Result<Signals, SignalError>；显式将 SIGINT/SIGTERM 接入该通知 |

Reason 为 `Requested`、`Interrupt`、`Terminate`。首次发布的原因保留不变；多个等待者全部唤醒，晚订阅者不会漏掉通知。
取消 wait 只注销该等待者，不触发停机，也不影响其他等待者。每个通知最多 1024 个 Pending 等待者，
达到上限返回终止性 ResourceLimit；完成或取消后立即归还等待存储。普通 Controller 清理由拥有型资源机制负责，
不会等到根任务结束才释放共享状态。

应用启动优先使用 `let signals = shutdown.with_signals()!`，再以 `let stop = signals.controller()`
取得借用传给 serve_with 等服务入口；完整用法见 [HTTP 示例](../examples/http_server.jk)。
SignalScope 同时拥有控制器和 Signals，保持 worker-local；作用域退出、取消或运行时失败都会释放订阅。
`signals.controller().share()` 返回普通 Controller，可跨 worker 转移，但不会延长 SignalScope 或订阅的寿命；
应用应保持根 SignalScope 到服务排空结束。订阅失败返回原 SignalError，非 Unix 平台为 Unsupported。
底层 subscribe_unix 仍适用于需要独立控制订阅生命周期的调用方。

Unix 信号订阅必须持有返回的 Signals owner 到服务退出；mem.drop、取消和失败都会停止并 join 对应桥接线程。
后台线程只访问 Rust 拥有的通知状态和唤醒令牌，不访问 Joky 帧或借用地址。
同一进程最多 8 个活跃信号订阅；SignalError 分为 `Unsupported`（非 Unix）、`Busy`（订阅上限）、
`Unavailable`（系统注册或线程创建失败）。重复信号不重置状态，也不隐式升级为强制退出；
合并到同一批的不同信号不保证按 OS 到达顺序分发。

信号是进程级资源，显式订阅也会影响进程内其他 VM。桥接使用 signal-hook 的处理器链；既有处理器仍可能运行、
甚至终止进程。最后一个 Signals 释放后，后续 SIGINT/SIGTERM 恢复默认终止行为；
实现保留两个有界的默认动作注册，不卸载 signal-hook 的分发器，也不承诺恢复第三方处理器配置。
嵌入宿主若自行管理信号，应自行转成停机请求，不调用 subscribe_unix；创建 VM、导入模块和 create 都不会自动订阅。
SIGKILL 不可接入，不能期待强制杀进程时执行清理。

[TCP 排空示例](../examples/tcp_shutdown.jk) 可用 `joky run examples/tcp_shutdown.jk` 执行，
支持 JIT、`--interpreter` 和 AOT。程序打印随机回环监听端口：每个连接发送一行请求，普通请求等待 250ms 后回复 `done`，
`slow` 等待 60s；发送 `shutdown` 或向进程发送 SIGINT/SIGTERM 开始停机。管理命令仅用于回环演示。

示例将完整请求后的最终状态检查作为准入点；停机后停止接受新请求、关闭监听器并取消空闲连接读取。
已准入请求在 scope 内继续执行，主体结束后由 scope 等待。截止分支观察到通知后开始 1s 宽限期，
宽限期结束通过外层 race 取消剩余任务；正常排空返回 0，超时取消返回 1，订阅失败返回 2。
这是应用显式组合出的流程，不是 Controller 隐含的任务策略；后台维护任务也必须自行响应通知。

超时表示开始结构化取消，父流程仍须等待资源访问停止和清理完成；不能抢占的同步代码或宿主调用可能延迟退出。
挂起业务收尾应在排空阶段执行，取消清理不运行任意挂起回调。该示例每连接只处理一条请求；
长连接可使用下文的 `session.run_draining`，[chat](../examples/chat/README.md) 展示消息队列排空与 5s 截止组合。

## 连接运行组件 joky/session

显式导入 `joky/session`。组件管理 TCP 会话的收发、背压、超时与停止；消息边界由显式传入的读取器决定。
`Options` 的公开字段为 `queue_messages: UInt64`、`queue_bytes: UInt64` 和 `idle_timeout: Duration`；
`session.Options.default()` 分别返回 64、65536 和 `0ns`，队列容量沿用 outbox 的有效范围。
`idle_timeout = 0ns` 关闭超时；例如 `30s` 限制一次读取器调用等待下一条完整消息的时间，
零散字节不会重置期限，业务回调耗时不计入这段期限。

读取器实现 `session.Reader`，声明关联类型 `Message`、`Error`，以及
`read(&mut self, input: &mut tcp.BufferedTcpReader) @suspends @noescape -> Result<Option<Self.Message>, Self.Error>`。
每次调用返回一条完整消息：`Ok(Some(message))` 交给处理器，`Ok(None)` 表示正常结束，`Err(error)` 表示读取或解码错误。
读取错误结束接收，经关闭／排空后以 `session.Error.Read(error)` 返回原始错误值；若排空又写入失败，
返回下文的 `ReadAndWrite`。运行时失败仍直接传播。

内置两种可选读取器，均使用 `tcp.ReadError`：

| 读取器 | 消息类型与边界 | 默认值 |
| --- | --- | --- |
| `Lines { max_bytes }` | `String`；沿用 `read_line` 的 UTF-8、LF／CRLF 与 EOF 规则；上限包含结束符 | `Lines.default()`：4096 字节 |
| `LengthPrefixed { max_bytes }` | `Array<UInt8>`；4 字节大端长度前缀，上限只计算负载，与 TCP `read_message`／`write_message` 配套；零长度负载仍是一条消息 | `LengthPrefixed.default()`：65536 字节 |

`Lines.max_bytes` 的有效范围为 1..1048576，`LengthPrefixed.max_bytes` 为 0..1048576；
超过上限、非法 UTF-8 或截断消息按对应 TCP 读取错误结束接收。
自定义读取器可以返回拥有型业务 struct、维护跨消息的协议状态，并定义自己的错误类型。
会话拥有读取器并顺序调用它；读取被停止、超时或父任务取消中断后，会话结束，不会重试已经部分消费的读取。

`create(options) @suspends -> Connection` 创建 Disconnect 出站队列和独立的 Reject 控制队列。
`Connection.output() @suspends -> Output` 返回可复制、不保活连接的输出端；`Output` 是
outbox.Handle 的源库别名，可以通过 Script 契约或状态保存。业务在 `when` 内调用
`output.send(&bytes)`，无需创建批次或比较目标身份；`output.close() @suspends` 关闭输出并停止会话。
输出始终是应用已编码的字节，不会自动添加换行或长度前缀；选择输入读取器不会改变输出内容。
`stop_handle()` 仍提供控制信箱的弱 Handle，兼容显式停止需求。输出溢出在提交区间关闭控制信箱，
使 `race` 即使在 TCP 写阻塞时也能取消写分支；发送方无需清理慢客户端并重放业务。

单连接处理器实现 `session.Handler`，声明关联类型 `Message`，并把共享服务句柄和连接上下文放在一个对象中：

| 方法 | 契约 |
| --- | --- |
| `on_message(&self, message: Self.Message) @suspends @noescape -> Bool` | 按顺序处理完整消息；true 继续读取，false 结束接收 |
| `on_close(&self) @suspends @noescape` | 普通结束或类型化读写错误后执行一次业务清理，完成后才向调用者返回结果；回调返回 Unit |

`run<R: Reader, H: Handler<Message = R.Message>>(connection, stream, protocol: R, handler: &H) @suspends @noescape -> Result<End, Error<R.Error>>`
消费 Connection、TcpStream 和读取器，沿用创建时的 Options，仅借用处理器；消息类型不匹配会在编译期拒绝。
例如行协议传入 `session.Lines.default()`，处理器声明 `type Message = String`。
处理器可持有 String、VM 等拥有值，调用结束后仍由调用者持有。两个方法使用共享借用，
不把处理器引用保留到调用之外；业务状态变更可经 domain 句柄完成。
完整用法见 [chat 的 ClientHandler](../examples/chat/main.jk)、[行协议回归](../tests/fixtures/session.jk)
和 [二进制及自定义 struct 消息回归](../tests/fixtures/session_messages.jk)。chat 的协议配置放在 `Config.input`，
会话队列与超时配置放在 `Config.connection`；原 `Options.max_line_bytes` 由 `Lines.max_bytes` 替代。

`run` 与 `run_draining` 都在 `on_close` 完成后返回 `Result<session.End, session.Error<R.Error>>`。
Handler 不依赖 Reader 的错误类型；组件不要求错误实现 Show，也不自动记录日志。调用者可匹配：

| 返回值 | 含义 |
| --- | --- |
| `Ok(End.Eof)` | 读取器正常 EOF |
| `Ok(End.HandlerStopped)` | on_message 返回 false |
| `Ok(End.IdleTimeout)` | 等待下一条完整消息超时 |
| `Ok(End.Shutdown)` | run_draining 响应停机通知 |
| `Ok(End.Stopped)` | 控制信箱收到消息或关闭，包含显式 stop 与队列溢出；当前不区分这两者 |
| `Ok(End.OutputClosed)` | 输出信箱先结束，发送分支没有写入错误 |
| `Err(Error.Read(error))` | 原始 Reader.Error |
| `Err(Error.Write(error))` | TCP 写入错误 tcp.IoError |
| `Err(Error.ReadAndWrite((read, write)))` | 已结束的读取返回错误，随后排空输出又失败；保留两个错误 |

组件竞速接收、发送和控制等待。上述普通结束或类型化读写错误都会调用一次 on_close；
两个邮箱 Owner 保留到回调完成。并发结束沿用 race 的获胜规则，不保证收集所有同时发生的事件；
`run` 不会返回 ReadAndWrite，只有排空流程保留先前完成的读取错误。
业务可用 `Vm.try_call` 在 on_message 中处理脚本失败。组件不会隐式捕获任意回调异常，也不保证
断开前排空输出队列。父任务取消会结构化停止子任务、释放 socket、读取器和邮箱，不运行挂起清理回调；
应用应让账户等资源由外层作用域持有。chat 的成员清理与空房回收策略在业务层显式实现。

`run_draining<R: Reader, H: Handler<Message = R.Message>>(connection, stream, protocol: R, handler: &H, shutdown: &shutdown.Controller) @suspends @noescape -> Result<End, Error<R.Error>>`
使用相同的读取器与处理器约束，增加显式停机通知。通知只与下一次读取竞速：完整消息读出后再检查停机状态，
通过检查才准入 on_message。已准入回调执行完毕后封口出站队列，发送分支继续写完已取出的消息和剩余 FIFO。
EOF、读取器返回错误、空闲超时或 on_message 返回 false 也走这条排空路径。
发送失败或输出信箱先结束会中断仍在进行的读取／业务回调；写失败以 Write 或 ReadAndWrite 返回，
不会伪装成 Stopped。输出溢出或 control 停止仍立即取消收发；回调异常沿用原有传播规则。

发送结束后调用一次 on_close；回调可以清理业务状态，但不能依赖向本连接继续发送消息：
封口的 Disconnect 输出会丢弃这些新消息。保证范围是每个连接封口前已提交的出站消息，
其他连接回调在该封口之后产生的广播不保证投递。write_all 完成仅表示写入 TCP，不等于对端业务确认。
组件没有隐含宽限期；应用在外层 race 组合截止时间，超时后取消剩余任务。
父任务取消不返回上述 Result，也不启动 on_close；若取消发生在 on_close 执行期间，也会中断该回调，仍释放队列、socket 和结构化子任务。
读取器或 on_message 的运行时失败直接传播且不调用 on_close；on_close 自身失败同样传播，不重试。
调用者可在外层用 isolate 建立失败边界。处理器本身的拥有值由其外层作用域释放，异步业务清理不替代结构化资源释放。

## 结构化日志 joky/log

`log.emit(level, event, fields) -> Result<Unit, LogError>` 将一个事件编码成单行 JSON，同步写入 stderr。
每条记录包含 UTC 时间戳 `timestamp`、小写 `level` 和事件名 `event`。
等级包括 `Debug`、`Info`、`Warn`、`Error`。模块函数保留所有等级。
`log.Logger.new(minimum)` 创建独立配置，`logger.enabled(level)` 可在构造昂贵字段前判断。
`logger.emit` 返回 Result<Emission, LogError>，Written 表示写入成功，Filtered 表示低于阈值，直接跳过校验、编码和输出。

字段推荐通过 `log.field<T: log.ToField>(name: String, value: T) -> log.Field` 构造。
标准实现覆盖八种整数、Bool、String 和 Uuid；整数和布尔值保留 JSON 类型，String 由 JSON 编码器转义，
Uuid 使用标准连字符文本。String 按值消费；需要保留原字符串时显式 clone。
自定义类型可实现 `log.ToField` 的 `to_field(self, name: String) -> log.Field`，组合已有字段构造函数。
`log.text`、`log.uint`、`log.integer`、`log.boolean` 仍分别接受 String、UInt64、Int64、Bool。
Duration 显式选择单位，例如 `log.field("duration_ms", duration.as_millis())`。

模块、Logger 和 HTTP RequestLog 均提供 `debug/info/warn/error(event: String, fields: Array<log.Field>) -> Unit`。
例如 `log.info("job.finished", [log.field("rows", 12)])`。
快捷方法忽略日志校验或写入错误，需要检查结果时使用 `emit`；Logger 快捷方法遵循最低等级。
实参始终先求值，过滤不会跳过字段构造；昂贵字段仍应先用 `enabled` 判断。

每条记录最多 32 个业务字段。事件名限 1–128 字节，字段名限 1–64 字节，文本值最多 4096 字节。
同一条记录内的字段名须唯一，且不能使用上述三个保留名。`emit(level, event, fields) -> Result<Unit, LogError>` 区分字段校验、Encoding 和 WriteFailed。断管返回 WriteFailed，调用方可以继续执行；底层写入中途失败时可能已经写出部分字节。需要 Bool 时可调用 `.is_ok()`。
应用自行选择业务字段，应避免写入凭据、原始请求或幂等键。

## URL 组件与查询串 joky/url

`import joky/url` 提供 UTF-8 组件编解码及表单风格的查询串解析，不解析完整 URL 或规范化路径。

| API | 语义 |
| --- | --- |
| `url.encode_component(text: &String) -> String` | 仅保留 ASCII 字母、数字和 `-._~`，其他 UTF-8 字节编码为大写 `%HH`；空格为 `%20`，加号为 `%2B` |
| `url.decode_component(text: &String) -> Result<String, url.DecodeError>` | 解码一层 `%HH`，接受大小写十六进制；`+` 保持加号，严格验证解码后的 UTF-8 |
| `url.parse_query(query: &String) -> Result<Array<(String, String)>, url.DecodeError>` | 输入不含开头的 `?`；返回拥有型键值对，保留顺序、重复键及空键/空值 |

查询解析先按原始 `&` 分段，再以每段第一个 `=` 分隔键和值，然后分别解码；
因此 `%26` 和 `%3D` 不会变成分隔符。查询中的原始 `+` 转为空格，`%2B` 转为加号。
忽略空段，裸键等同空值；空串和 `&&` 均返回空数组。
例如 `q=a%26b&tag=x&tag=y` 得到 `[("q", "a&b"), ("tag", "x"), ("tag", "y")]`。

`DecodeError.InvalidEscape(offset)` 指向非法或不完整转义的 `%`，偏移是输入组件或完整查询串的字节位置。
`DecodeError.Utf8(error)` 保留 `string.Utf8Error`，其中偏移相对于解码后的单个组件。
错误支持 Show；任一键或值解码失败时整个查询返回 Err，不返回部分结果。
调用不消费输入，成功返回的字符串和数组拥有独立存储。NUL 可表示为 `%00`，由具体使用场景决定是否接受。

## HTTP 服务端 joky/http

`http.serve(listener, &stop, options, handler) @suspends -> Result<Unit, ServeError>` 消费已绑定的 TCP 监听器。
处理函数的类型是 `fn(http.Request<Unit>) @suspends -> http.Response`。Request 包含方法、原始请求目标（含查询串）、
按接收顺序保存的标头数组（名字转小写，值去除两端的空格和制表符）及拥有的正文字节。
`request.method: http.Method` 与客户端共用枚举，变体为 Get、Head、Post、Put、Patch、Delete、Options。
Method 是 Copy 值，派生 Eq 并支持 `==`／`!=`，Show 输出对应的大写方法名。
挂起 handler 可直接比较 `request.method == http.Method.Post`，比较不消费 Request。
服务端在开始读取请求时创建 UUID v4，handler 通过 `request.request_id` 访问，
同一次响应的 `X-Request-Id` 标头返回这个 ID。客户端传来的同名标头不参与生成，重试会获得新 ID。
`request.log` 的类型为 `http.RequestLog`，可显式传递并跨挂起使用。它的 `emit(level, event, fields)`
会补上 `request_id` 后使用 Options.logger 的最低等级，默认 Debug。`request.log.emit` 返回 `Result<Emission, LogError>`，区分 Written、Filtered 和错误。`request.log.debug/info/warn/error` 同样补上 request_id 并遵循等级过滤，返回 Unit。这个字段占用 32 个字段中的一个名额，重复传入时拒绝整条事件。

`request.path() -> String` 返回第一个 `?` 之前的路径副本；无查询串时返回整个 target 的副本。
保留百分号编码、重复斜线和点段，不做解码或规范化，`%2F` 不会成为路径分隔符。
`request.query_pairs() -> Result<Array<(String, String)>, url.DecodeError>` 解析第一个 `?` 后的完整查询串，
规则同 `url.parse_query`；没有查询串或查询串为空时返回空数组。两者共享借用 Request，保留原始 target。

标头查询按 ASCII 忽略名称大小写：`request.header(name: &String) -> Option<&String>` 借用第一个匹配值，
缺失为 None，空值仍为 Some；结果依赖 Request 的存活，不依赖 name。
`request.header_all(name: &String) -> Array<String>` 返回全部匹配值的独立副本，保留顺序及重复项，缺失为空数组。
它不会按逗号拆分单个值。
`request.header_unique(name: &String) -> Result<Option<&String>, http.DuplicateHeader>` 用于 Idempotency-Key 等要求唯一的标头：
缺失返回 Ok(None)，恰好一个返回 Ok(Some(value))，两个及以上返回 Err(DuplicateHeader {})，即使值相同也拒绝。
名称按 ASCII 忽略大小写；空值仍是 Some，单个值中的逗号不拆分。返回值借用 request、不复制文本，
查询名称不逃逸，可传入临时字符串。DuplicateHeader 支持 Show，输出 `duplicate HTTP header`。
当前包含文本借用的返回聚合需要在同步函数内处理；挂起 handler 可调用同步校验助手，
在其中校验唯一值并 clone 为拥有型 String。订单示例的 order_key 使用这一写法，只复制校验通过的一项。

`request.json<T: FromJson>(&self) -> Result<T, typed.CodecError>` 共享借用 body，
按 `typed.decode_bytes` 的默认选项直接解析字节，不复制整份正文。成功或失败均保留 Request 的正文及元数据，
可以重复解码，也可在调用后继续读取原始正文。返回的 T 独立拥有，不借用 Request，Request 可先于结果释放。
该方法只解码正文，不检查 Content-Type；UTF-8、JSON 语法和类型映射错误按 CodecError 原样返回，
由 handler 决定 HTTP 状态码及错误响应体。

Response 提供 status、content_type、headers 和 body 字段，也提供下列便捷入口：

| API | 语义 |
| --- | --- |
| `http.text(status: Status, body: String) -> Response` | 消费文本，设置 ContentType.Text，初始 headers 为空 |
| `http.empty(status: Status) -> Response` | 空正文、ContentType.Text、空 headers |
| `http.json<T: ToJson>(status: Status, value: &T) -> Result<Response, typed.CodecError>` | 借用值，按 typed.encode 默认选项编码；设置 ContentType.Json，编码错误原样返回 |
| `response.with_header(name: String, value: String) -> Response` | 消费并返回响应，追加一个标头，支持链式调用；不替换同名项 |

with_header 不提前校验或自动合并重复项，最终发送时仍执行标头与正文限制；非法响应沿用发送前转为 500 的规则。
JSON 构造成功只表示编码成功，HTTP 正文大小等限制仍在发送时检查。自定义结构体可使用 `#derive(ToJson)`。
JSON String 值会编码成 JSON 字符串，并非未经处理的 JSON 文本。

状态码命名统一为 `Status.Ok`（原 Success）和 `Status.InternalServerError`（原 InternalError）。
`Status.from_code(code)` 接受 200–599，已知码返回对应变体，其他码返回受检 Other，原因短语为空。
常用预设及原因短语如下：

| 代码 | Status 变体 / 原因短语 |
| --- | --- |
| 200 / 201 / 202 / 204 | Ok / OK；Created / Created；Accepted / Accepted；NoContent / No Content |
| 301 / 302 / 303 / 304 | MovedPermanently / Moved Permanently；Found / Found；SeeOther / See Other；NotModified / Not Modified |
| 307 / 308 | TemporaryRedirect / Temporary Redirect；PermanentRedirect / Permanent Redirect |
| 400 / 401 / 403 / 404 | BadRequest / Bad Request；Unauthorized / Unauthorized；Forbidden / Forbidden；NotFound / Not Found |
| 405 / 408 / 409 | MethodNotAllowed / Method Not Allowed；RequestTimeout / Request Timeout；Conflict / Conflict |
| 413 / 415 / 422 / 429 | ContentTooLarge / Content Too Large；UnsupportedMediaType / Unsupported Media Type；UnprocessableContent / Unprocessable Content；TooManyRequests / Too Many Requests |
| 500 / 501 / 502 / 503 / 504 | InternalServerError / Internal Server Error；NotImplemented / Not Implemented；BadGateway / Bad Gateway；ServiceUnavailable / Service Unavailable；GatewayTimeout / Gateway Timeout |

handler 可以提供 Location 等响应头。定界字段、Content-Type 和 X-Request-Id 由服务端生成。
HEAD 只发响应头。204、205、304 的正文必须为空，204 和 304 省略 Content-Length。
非法头字段、超限响应或禁止的正文在发送前转为 500。

持有业务资源的服务可实现 `http.Service`，并调用 `http.serve_with(listener, &stop, options, service)`。
`share(&self) @suspends -> Self` 在取得连接名额后调用一次，为连接分支提供独立拥有的上下文。该方法在接收循环中执行，适合复制轻量句柄。
`handle(&self, request: http.Request<Unit>) @suspends -> http.Response` 只在完整请求准入后调用。
例如 share 可通过 `pool.share()` 返回同一数据库池的新句柄。握手、排空及期限沿用同一套规则。
HTTPS 对应入口为 `http.serve_tls_with(listener, config, &stop, options, service)`。

`http.Router` 实现 Service，提供精确路径路由，可直接传给 serve_with / serve_tls_with。
用 `Router.new()` 创建可变路由器，再用 `router.add(method, path, handler)` 注册；
`get/head/post/put/patch/delete/options(path, handler)` 是对应方法的便捷入口。
`http.Handler<C>` 是 `fn(Request<C>) @suspends -> Response` 的别名，本版注册普通函数 handler。
这些注册方法修改 Router，返回 `Result<Unit, RouteError>`；失败不修改已有路由。
同一方法和路径重复注册返回 DuplicateRoute，不覆盖旧 handler。

注册路径必须以 `/` 开始、长度不超过 128 字节，采用无空白的可打印 ASCII，且不能含 `?` 或 `#`，
否则返回 InvalidPath。非 ASCII 路径需写成百分号编码。
匹配使用 request.path()，不包含查询串；区分大小写、尾斜线和原始百分号编码，不解码或规范化路径。
路径中的 `:id`、`*` 等均按字面字符匹配，尚无参数或通配符语法。

服务在接纳连接前调用一次 `Service.prepare(self) @suspends -> Self`，默认实现直接返回自身。
内置路由器注册时维护按路径查找的 Map，每个路径保存七种方法的 handler 槽位；prepare 冻结该索引，
随后连接共享同一份路径和 handler 表。每次分发只查询一次路径，HEAD 回退及 Allow 只检查该路径的方法槽位。
Map 查询受路径长度和哈希冲突影响，不承诺最坏情况常数时间。手动调用尚未准备的路由器的
share 会创建独立快照；之后修改任一份路由器不影响已有快照，必要时先复制为可变表。

Router 的分发规则如下：

- 优先选择方法及路径完全匹配的 handler。HEAD 未显式注册时复用该路径的 GET handler，
  传入的 Request.method 仍为 Head；最终 HTTP 发送层省略正文并保留表示长度。
- 路径不存在返回文本 404；路径存在而方法不匹配返回文本 405，并设置 Allow。
  Allow 按 GET、HEAD、POST、PUT、PATCH、DELETE、OPTIONS 顺序列出允许方法，GET 隐含 HEAD，去除重复。
- OPTIONS 使用显式注册的 handler，未注册时沿用 404/405 规则；不自动生成 CORS 策略。

需要资源句柄时，调用 `http.with_context(source)`，返回 `ContextRouter<S, S.Context>`。
资源来源 S 实现 `http.ContextSource`，通过关联类型 Context 指定 handler 的 `Request<C>` 中 `ctx` 的类型。
路由器在以下两个位置使用来源：

- 取得连接名额后，接收循环调用 `share(&self) @suspends @noescape -> Self`，为连接复制长期资源句柄和已冻结路由表的轻量拥有句柄。在此执行数据库查询或鉴权会阻塞下一次接纳。
- 完整请求命中路由后，连接任务调用一次 `for_request(&self) @suspends @noescape -> Self.Context`。它可以分享池句柄，并将当前用户等局部字段初始化为空。解析失败及自动 404/405 跳过这一步。

`http.with_state(owner.handle(), source)` 创建带状态域的路由器。状态类型 A 实现 `http.Application`，
通过关联类型 `RequestContext` 指定每次请求使用的 C。来源 S 实现 `ContextSource` 且 `S.Context` 等于 C。
工厂从两个参数推断类型，返回 `StateRouter<A, S, C>`。每个 A 对应一种请求上下文类型；
不同来源可以产生同一种 C。只需要状态域时，令 `RequestContext = Unit` 并传入 `()`。

注册的 handler 类型为 `fn(domain.WriteHandle<A>, http.Request<C>) @suspends -> http.Response`。
每个连接分享同一个域的弱句柄，handler 用 `when` 读取或修改 A，并通过 `request.ctx` 使用该请求的资源。
Owner 由启动服务的作用域持有。正常停机时先等 `serve_with` 排空已准入的请求，再调用 `owner.close()`；
提前关闭时，后续 `when` 返回 Closed。

`Router.new()` 使用 Unit 作为来源及请求上下文。三个入口共用路径匹配、HEAD 回退与 404/405 规则。
用法见[无状态 HTTP 服务](../examples/http_server.jk)、[使用 PostgreSQL 池的订单服务](../examples/postgres_orders_http.jk)
和[使用共享库存域的服务](../tests/fixtures/http_state.jk)。

服务端在响应写入结束时记录 `http.request_finished`。其中 `status` 是服务端选定的 HTTP 状态码，
`write_outcome` 为 `complete`、`failed` 或 `timeout`。例如状态码可以是 200，同时写入失败。
`complete` 表示本地写入完成；对端是否收到完整响应仍由客户端判断。
耗时按单调时钟分为两个阶段（可计算时提供）：

- `read_duration_ms`：从开始读请求到完整请求读取成功，包含等待发送、请求头及正文读取；读取失败或超时时计至失败返回。
- `duration_ms`：从完整请求读取成功到响应写入结束，包含 handler 和响应写出；读取失败或超时时省略。

两个阶段均不包含 TCP 建连或 TLS 握手；正常请求的两项之和对应读请求到响应写完的总耗时（各自取整到毫秒）。
完整解析的请求自动记录 `method`（如 `GET`、`POST`）和 `path`（request.path()，不含查询串）。
这适用于普通 handler、Router 和自定义 Service，包括未匹配路径的 404 与方法不匹配的 405；
HEAD 复用 GET handler 时仍记录 HEAD。path 保留原始百分号编码，不使用路由模板或 128 字节的注册路径上限截断。
请求读取或解析失败时省略 method/path；不再提供 route 字段或 Service.route 回调。
HTTP 层不自动记录查询串、标头或正文。
握手失败、未进入写响应流程的请求，以及在产生写入结果前被强制取消的分支，都不会产生该完成事件。

服务端提供 HTTP/1.1 的有限子集。支持 GET、HEAD、POST、PUT、PATCH、DELETE 和 OPTIONS，每个连接处理一次请求并发送 `Connection: close`。
方法名区分大小写，合法 token 中未支持的方法（含小写拼写）返回 501，非法方法字符返回 400。
OPTIONS 交给 Service 处理；Router 按上述规则分发，底层 HTTP 层不自动生成 Allow 或 CORS 响应头。
目标须以 `/` 开始，标头采用 ASCII 和 CRLF，必须有且只有一个 Host（主机名或 IPv4，可带十进制端口）。
正文缺省为空，可用单个十进制 Content-Length 指定。重复长度（即使相同）、Transfer-Encoding、折叠行、
无效字符或截断正文均拒绝。Expect 返回 417。该版本未实现 chunked、keep-alive 或 IPv6 字面量 Host。

请求行、所有标头和最后的空行合计最多 16 KiB，最多 64 个标头，超限返回 431。
请求体最多 1 MiB，超限返回 413。响应体也限 1 MiB，超限在写响应头前返回 500。
响应可使用预设的 ContentType.Text、Json、Bytes，也可用 `http.ContentType.custom("image/png")`。
该构造函数返回 Option，接受 ASCII 类型/子类型及可选的媒体参数，无效输入返回 None。
`http.Options.default()` 允许同时 128 个连接，满额时关闭新连接。完整请求读取和完整响应写入的默认期限分别为 10s。
零散字节不重置读取期限，超时返回 408。发送失败或写入超时会结束连接，已经写出的前缀仍可能到达对端。

完整请求读完后再次检查停机状态，通过检查的请求进入 handler。通知会停止监听并结束待准入的读取，
已准入的 handler 和响应写入可继续到共享宽限期结束（默认 5s）。正常排空返回 Ok，
达到宽限期会结构化取消剩余任务并返回 Deadline。单连接任务在 isolate 中运行，未处理的业务异常结束该连接。
`Options` 还可通过 `max_connections`、`read_timeout`、`write_timeout` 和 `grace` 调整，
其中前三项必须大于零。监听失败返回 AcceptFailed 并通知其余连接排空。

运行 `joky run examples/http_server.jk`，将打印的回环端口赋给 shell 变量 PORT，
即可调用[JSON 服务示例](../examples/http_server.jk)。按 Ctrl-C 触发排空。

```sh
curl "http://127.0.0.1:$PORT/health"
curl -H 'Content-Type: application/json' -d '{"message":"hello"}' "http://127.0.0.1:$PORT/echo"
```

HTTPS 使用 `http.serve_tls(listener, config, &stop, options, handler)`。它消费 ServerConfig，
沿用相同的请求、响应与 handler。每个已接收的连接先占用名额再握手，握手和随后完整的请求读取各有一个
`read_timeout`。握手失败、握手超时或握手期间停机均关闭连接。TLS 读取被取消时连接直接关闭。
成功写完响应后，在同一个写入期限内发送 TLS 关闭通知。

## PostgreSQL 数据库 joky/postgres

`postgres.open(url: &String, options: postgres.Options)` 借用调用方提供的连接字符串，返回独立拥有的连接池。
URL 可以来自 `process.env`、配置文件或应用自行构造；库不隐式读取 `JOKY_POSTGRES_URL`，不需要宿主注册名字，
同一程序可以传入不同 URL 连接多个数据库。URL 最多 8192 字节，接受 `postgres://` 和 `postgresql://`。
缺省要求 verify-full（验证 CA 和主机名），可在连接串中指定 `sslrootcert`；本地测试库可显式使用 `?sslmode=disable`。
错误只返回类别和可用的 SQLSTATE，不附带 URL、账号或密码。

数据库角色和密码可写在连接串中，如 `postgresql://orders_app:PASSWORD@db.example.com:5432/orders?sslmode=verify-full`。
密码中的 URI 保留字符需要百分号编码。PostgreSQL 按匹配的 pg_hba.conf 规则决定认证方式；
要求密码时可配置 scram-sha-256。SQLx 使用提供的凭据完成认证，建池时认证失败返回 Connect，携带服务端提供的 SQLSTATE。
verify-full 用来验证数据库服务器证书和主机名。订单示例中的固定客户编号属于 HTTP 业务层，与数据库角色分开。

| 操作（均可挂起） | 行为 |
| --- | --- |
| `postgres.open(url, options)` | 建立 SQLx PgPool，返回 Result<Pool, DbError>；配置见下表 |
| `pool.share()` | 同一池的独立拥有句柄，可交给其他任务。最后一个持有者释放服务 |
| `pool.execute(query)` | 执行一条参数化语句，返回受影响行数 UInt64 |
| `pool.query(query)` | 返回 Array<Row>，每行按 SELECT 列表顺序持有列名和对应的值 |
| `pool.query_optional(query)` / `pool.query_one(query)` | 前者无行时返回 None，后者返回 ResultRead(NoRows)；两者遇到多行均拒绝。Transaction 也提供这两个接口 |
| `pool.query_scalar<T: FromSql>(query)` / `tx.query_scalar<T: FromSql>(query)` | 要求恰好一行一列，返回 Result<T, DbError>。Option<T> 允许该列为 SQL NULL |
| `pool.begin()` | 借出一条物理连接，返回拥有型 Transaction。该连接在整个事务内独占 |
| `pool.transaction(operation)` | 建立事务，调用一次挂起闭包，按 TxOutcome 提交或回滚后返回 Result<T, DbError> |
| `tx.execute` / `tx.query` | 与池上方法相同的参数和结果，独占借用事务 |
| `tx.commit()` / `tx.rollback()` | 消费事务并等待数据库回执，成功返回 Unit |

`postgres.Options.default()` 返回以下配置，支持结构更新：

| 字段 | 类型 | 默认值与约束 |
| --- | --- | --- |
| `max_connections` | UInt64 | 默认 4，允许 1–32 |
| `acquire_timeout` | time.Duration | 默认 5s，必须非零且可表示为运行时期限；用于初始建连及后续池连接获取 |

无效 URL 或 Options 返回 InvalidRequest。认证或初始建连失败返回 Connect；建池后的连接获取超时返回 AcquireTimeout。
以下是选择从环境变量读取的应用代码；环境变量名只是应用约定：

```joky
import joky/postgres
import joky/process

fn main() @suspends {
    let url = process.env("JOKY_POSTGRES_URL")!!
    let pool = postgres.open(url, postgres.Options { max_connections: 2, ..postgres.Options.default() })!
    let answer = pool.query_scalar::<Int64>(sql"SELECT 1")!
    println("{answer}")
}
```

URL 使用 &String，支持自动共享借用；查询／执行方法消费拥有型 `postgres.Query`。
Query 独立持有 SQL 文本与参数，宿主在提交后台任务前建立输入副本，不把语言借用传给 Tokio。

原有 `postgres.open(n)` 调用需改为 `postgres.open(url, postgres.Options { max_connections: n, ..postgres.Options.default() })`。

### SQL 模板与标识符

`sql"..."` 或 `sql"""..."""` 产生 `postgres.Query`，可直接传给 Pool 和 Transaction 的查询／执行方法。
模板按需绑定标准 postgres 模块，即使使用导入别名或 `--no-prelude` 也不改变含义。

| 模板写法 | 含义 |
| --- | --- |
| `${expression}` | 按出现顺序生成 `$1`、`$2` 等占位符，保存参数快照 |
| `{expression}` | 插入 `postgres.Identifier` 的带引号文本；拒绝 String 和普通 Show 值 |
| `{{` / `}}` | 输出字面花括号，适用于 SQL 内的 JSON 文本等 |

普通 `"..."` 的 `{expression}` 仍调用 Show。SQL 模板沿用普通字符串的转义与三引号去缩进，
不提供 `sqlr` 原始形式。SQL 中的单／双引号、美元引用与注释内禁止插值孔；
`${expression}` 须独立构成 SQL token，可紧接 `::type` 转换，不能与相邻数字拼成另一占位符。
模板禁止手写 `$N` 参数（引号或注释中的普通文本不受影响），避免与生成的编号混用。
编译器检查这些词法边界、孔的类型和借用规则，不连接数据库，也不校验表、列或完整 SQL 语法。

每个孔从左到右求值一次。`${expression}` 通过 `postgres.BindParam` 接受所有 ToSql 类型及已经编码的
`postgres.Value`，不移动已有位置；String、字节与数组生成独立快照，之后修改原值不影响 Query。
重复出现的表达式分别绑定，并分别求值；孔中的函数可挂起，部分构造的 Query 在失败或取消时正常释放。
JSON 编码仍显式传播错误，可以预先调用 `param_json_as(value)?`，再把结果放入 `${encoded}`。

`postgres.ident(name: &String) @noescape -> Result<Identifier, DbError>` 引用一个标识符：
在两侧加双引号并将内部双引号加倍，空名称或 NUL 返回 InvalidRequest。
它不拆分点号，限定名称应写 `{postgres.ident(schema)?}.{postgres.ident(table)?}`。
Identifier 的字段私有，不能构造任意 SQL 片段；选择哪些表、列可访问仍由应用决定。

例如，以下函数同时使用动态表名、列名和 JSONB：

```joky
import joky/postgres

#derive(ToJson)
struct Extra { note: String }

fn insert(pool: &postgres.Pool, table_name: &String, column_name: &String,
          customer: &String, extra: &Extra) @suspends -> Result<UInt64, postgres.DbError> {
    let table = postgres.ident(table_name)?
    let column = postgres.ident(column_name)?
    let encoded = postgres.param_json_as(extra)?
    pool.execute(sql"INSERT INTO {table} ({column}, extra) VALUES (${customer}, ${encoded})")
}
```

`postgres.Query.new(text: String, parameters: Array<Value>)` 保留手写 SQL 的入口，拥有传入的文本与参数，
允许显式 `$1` 重用。`query.sql()` 和 `query.params()` 分别借用其文本与参数数组，字段不可直接修改。
旧的 `pool.execute(sql, params)` 等调用迁移为 `pool.execute(postgres.Query.new(sql, params))`，
或直接改用模板；若需保留传给 Query.new 的已有 String，显式 clone。

### 参数绑定与结果类型

使用 PostgreSQL 的 `$1`、`$2` 参数，不拼接数据。绑定值支持 BoolValue、IntValue(Int64，对应 bigint)、
TextValue、BytesValue、TimestampValue、UuidValue、JsonValue（JSON 文本）、FloatValue、
TextArrayValue（Array<Option<String>>）、IntArrayValue（Array<Option<Int64>>）和 Null(Kind)。
查询结果支持 bool、int2/4/8（统一为 Int64）、text/varchar/bpchar/name、bytea、timestamptz、uuid、jsonb、float8、text[]、int8[]
及这些类型的 SQL NULL；其他类型可在 SQL 中显式转换。查询最多返回 1024 行，每行至多 128 列，
编码后的结果至多 1 MiB。单条 SQL 至多 64 KiB，绑定参数至多 256 个、编码后至多 1 MiB。
结果按行接收并逐行检查；此上限约束交付给 Joky 的结果，SQLx 读取单个 PostgreSQL 协议消息的暂存可能更大。

`postgres.param<T: ToSql>(value: &T) @noescape -> Value` 将借用值转换为拥有型参数。
内置 ToSql 实现包括 Bool、Int16/32/64、Float64、String、Array<UInt8>、time.Timestamp、uuid.Uuid、
Array<String>、Array<Int64>、Array<Option<String>>、Array<Option<Int64>> 和 Option<T: ToSql>。
Int16/32 符号扩展为 Int64，三种整数均绑定为 PostgreSQL bigint；文本与字节数组复制为独立拥有值。
调用结束后可修改或释放原值，参数可跨挂起保存。SQL 参数列表仍是 `Array<postgres.Value>`，
不会把异构数组隐式转换为参数；也可继续显式构造 Value，直接移入已有 String 或字节数组以避免复制。

```joky
let customer: Int64 = 42
let key = "request-1"
let qty: Option<Int64> = None
let params = [postgres.param(&customer), postgres.param(&key), postgres.param(&qty)]
let row = pool.query_one(postgres.Query.new("SELECT $1 AS customer, $2 AS key, $3 AS qty", params))?
```

ToSql 要求实现 `fn kind() -> postgres.Kind` 和 `fn to_sql(&self) @noescape -> postgres.Value`。
业务类型的 kind 必须与 to_sql 返回值的 SQL 类型一致；内置 Kind 为 Boolean、Integer、Text、Bytes、Timestamp、Uuid、Jsonb、Float、TextArray、IntArray。
Option<T> 的 Some 调用 T.to_sql，None 使用 T.kind 生成 `Value.Null(kind)`，无需 SQL 类型转换提示
即可绑定带类型的 NULL。None 的 T 必须由类型注解或上下文确定。

`timestamptz` 对应 `time.Timestamp`，结果规范化为 UTC，不保留输入的时区偏移。
参数必须精确到微秒：带亚微秒部分的值在执行 SQL 前返回 `DbError.TimestampPrecision`，不会截断或舍入。
结果只接受 Timestamp 的公元 0001–9999 年范围；更早、更晚或正负 infinity 返回 `ResultRead(ValueRange)`。
`uuid` 对应 `uuid.Uuid`，按网络字节顺序传输完整 128 位，不限定 UUID 版本。
两者均支持 FromSql、ToSql、Option 和 FromRow 派生。

`float8` 对应 Float64，保留有限值、次正规数、有符号零及正负 Infinity；NaN 保留其分类，
不承诺保留 NaN 载荷位。float4 不自动映射，需在 SQL 中显式转换为 float8。

`text[]` 和 `int8[]` 分别支持 Array<String>、Array<Int64>，以及元素可空的 Array<Option<String>>、
Array<Option<Int64>>；这些类型同时实现 ToSql 和 FromSql，可用于 FromRow 派生。参数和解码数组均为独立副本。
仅支持一维、SQL 下标从 1 开始的数组及空数组；多维或其他下界返回 ResultRead(ArrayShape)，不会静默展平或重编号。
Joky 数组与错误中的元素索引从 0 开始。每个数组至多 65,536 项，仍受整条请求／结果的 1 MiB 字节上限约束；
参数超限返回 LimitExceeded，结果超限返回 ResultRead(ResultLimit)。其他 SQL 数组类型不自动转换，
包括 int4[]、varchar[]、复合类型数组；业务 struct 列表可使用下文的 JSON 参数接口和 Json<Array<Item>>。

| Joky 类型（T 为 String 或 Int64） | SQL 含义 |
| --- | --- |
| `Array<T>` | 非 NULL 数组；读取时有 NULL 元素返回 Column(NullElement((column, element))) |
| `Array<Option<T>>` | 非 NULL 数组，允许 NULL 元素 |
| `Option<Array<T>>` | 允许整列为 NULL，仍拒绝 NULL 元素 |
| `Option<Array<Option<T>>>` | 整列和元素均可为 NULL |

空数组、全部元素为 NULL 的数组与整列 SQL NULL 是三个不同的值。NullElement 不会被外层 Option 吞掉，
该错误在接收结果后发生，事务仍可继续使用。

`jsonb` 读取有两层：`json.Value` 用于动态结构，`postgres.Json<T: typed.FromJson>` 用于业务类型，
后者的公开 `value: T` 字段持有解码值。它们都实现 FromSql，可作为 `#derive(FromRow)` 字段，
也可用于 query_scalar；不会给所有 FromJson 类型自动添加 FromSql 实现。
读取返回独立拥有值，复用 JSON 默认限额与类型映射规则；失败返回 `DbError.JsonCodec(typed.CodecError)`，
保留 Syntax 的 offset 或 Mapping 的字段路径。SQL 列类型不符仍为 Column(TypeMismatch(i))。

JSON 编码可能失败，因此参数使用显式的同步构造函数，均返回 `Result<postgres.Value, DbError>`：

| API | 行为 |
| --- | --- |
| `postgres.param_json(&json.Value)` | 按默认 JSON 限额编码动态值 |
| `postgres.param_json_as<T: typed.ToJson>(&T)` | 按默认类型化 JSON 规则编码业务值，Option 的 None 编码为 JSON null |
| `postgres.param_json_optional<T: typed.ToJson>(&Option<T>)` | Some 编码其内容，None 绑定 SQL NULL |

这些函数返回拥有的 JSON 文本副本，可在原值释放后跨挂起使用；不实现无失败返回的 ToSql。
原始 JSON 的 SQL NULL 可用 `Value.Null(Kind.Jsonb)`；`Option<json.Value>` 或 `Option<Json<T>>`
在读取时表示 SQL NULL，而 `json.Value.Null` 或 `Json<Option<T>>` 中的 None 表示 JSON null。
直接构造 `Value.JsonValue(text)` 时，JSON 文本由数据库验证；服务端拒绝（包括 jsonb 不接受的数字范围或 Unicode）
返回 Database(SQLSTATE)。JSON 数字不经过宿主浮点转换，但 jsonb 不保证保留输入空白、对象键顺序、重复键或数字拼写。
SQL `json` 类型尚不直接支持，可显式转换为 jsonb。

```joky
#derive(ToJson, FromJson)
struct Payload { source: String, version: Int64 }
#derive(FromRow)
struct Event {
    created: time.Timestamp,
    id: uuid.Uuid,
    payload: postgres.Json<Payload>,
    raw: json.Value,
    optional: Option<postgres.Json<Payload>>
}
```

按名读取使用 PostgreSQL 返回的列名（包括 SQL 中的 `AS` 别名），区分大小写。
例如查询 `SELECT qty, id FROM orders` 后，`row.get::<Int64>("id")?` 取得订单号，与列的位置无关。
每行的 UTF-8 列名及其长度前缀计入 1 MiB 结果上限。

| API | 行为 |
| --- | --- |
| `row.get<T: FromSql>(name)` | 返回 `Result<T, DbError>`，按名称解码值；内置支持 Int64、Float64、Bool、String、Array<UInt8>、time.Timestamp、uuid.Uuid、json.Value、Json<T: typed.FromJson>、上述四种 SQL 数组映射及 Option<T>，结果独立拥有 |
| `row.get_opt<T: FromSql>(name)` | 等同于 `row.get::<Option<T>>(name)`；将 T 解码时的 UnexpectedNull 转为 None，其他错误原样返回 |
| `row.require_int64(name)` | 返回 `Result<Int64, DbError>`，列错误包装为 `DbError.Column`。整数列为 NULL 时返回 `Column(UnexpectedNull(i))` |
| `row.get_bool/get_int64/get_text/get_bytes(name)` | 返回 `Result<Option<T>, ColumnError>`。类型正确的 NULL 返回 None，类型不匹配（包括其他类型的 NULL）返回 TypeMismatch(i)。文本与字节借用行中的存储 |
| `row.column_index(name)` | 从零开始的列号。所有按名读取接口遇到缺列时报 MissingColumn，遇到重名时报 AmbiguousColumn。重名列仍可按位置读取，也可在 SQL 中指定不同别名 |
| `row.column_names()` / `row.values()` | 借用按位置对应的名称数组和值数组，包含重名列。使用 `for value in row.values()` 顺序读取 |

按列号的 `postgres.get_bool/get_i64/get_text/get_bytes(row, i)` 保留原有签名，越界返回 OutOfBounds(i)。
原先直接使用 Array 读取接口的代码可改用 `row.values()`；`row.len()`、`row.borrow_ref(i)` 和 `row.get_ref(i)` 可直接使用。
单行查询共享查询上限；在上限内的多行结果返回 ResultRead(MultipleRows)，事务仍然可用。

`FromSql.from_sql(row: &Row, i: UInt64) @noescape -> Result<Self, DbError>` 定义列解码协议，
可为业务类型手写实现。`get` 会先检查名称是否唯一，再调用协议。内置非 Option 实现遇到正确类型的
NULL 时返回 `Column(UnexpectedNull(i))`；`Option<T>` 将该错误转换为 None，其他错误原样传播。
`@noescape` 要求结果独立于 row 的借用；需要零拷贝文本和 bytea 时使用 `get_text` / `get_bytes`。
`row.get::<Array<UInt8>>(name)` 返回 bytea 的独立副本；可空字节列使用 `get_opt::<Array<UInt8>>`
或 Option<Array<UInt8>> 字段。空 bytea 返回空数组，SQL NULL 按 Option 规则处理。

`#derive(FromRow)` 支持 struct，按字段声明顺序以字段名调用 `row.get::<字段类型>`。
SQL 可以通过 `AS` 指定匹配名称；额外列被忽略，缺列或重名仍报错，包括 Option 字段。
字段类型须实现 FromSql，泛型约束按字段推导；不支持 enum、const 泛型及借用结果。
重复派生或与手写 FromRow 实现重叠会被拒绝，可与 Clone、Eq、Hash 和 JSON 派生组合。
派生自动绑定标准 postgres.FromRow，无需导入同名 trait。

```joky
import joky/postgres

#derive(FromRow)
struct StoredOrder { id: Int64, qty: Int64 }

fn load(tx: &mut postgres.Transaction, id: Int64) @suspends -> Result<StoredOrder, postgres.DbError> {
    tx.query_one_as::<StoredOrder>(sql"SELECT qty, id FROM orders WHERE id=${id}")
}
```

Pool 和 Transaction 均提供 `query_one_as<T: FromRow>(query) -> Result<T, DbError>`，
先执行 query_one 的行数及资源检查，再调用 `FromRow.from_row(row: &Row) @noescape`。
映射结果独立拥有其数据；失败时释放临时行和已解码字段。映射错误发生在结果接收之后，事务仍可继续使用。
手写 FromRow 可用于需要自定义字段转换的结构。

`query_scalar::<T>` 复用 query_one 的行数与资源检查，再要求该行恰好一列，最后按列号 0 调用 FromSql。
无行返回 `ResultRead(NoRows)`，多行返回 `ResultRead(MultipleRows)`；一行的列数不是 1 时返回
`ResultRead(ColumnCount(n))`，n 为实际列数。列数错误发生在结果接收之后，事务仍可继续使用。
`T = Option<Int64>` 允许整数列为 NULL，但无行仍报 NoRows，其他类型的 NULL 仍报 TypeMismatch(0)。
文本与 bytea 返回独立拥有值，支持用户定义的 FromSql 实现。例如：

```joky
let count = pool.query_scalar::<Int64>(sql"SELECT count(*) FROM orders")?
let latest = tx.query_scalar::<Option<Int64>>(sql"SELECT max(id) FROM orders")?
```

`pool.transaction` 接受 `F: FnOnce(&mut Transaction) @suspends @noescape -> Result<TxOutcome<T>, DbError>`。
闭包可直接写 `|tx| { ... }`，由形参约束推导挂起效果；需要转移捕获所有权时加 move。
回调仅借用助手持有的事务，不能移出或返回该借用。
`TxOutcome<T>` 的两个变体分开表达事务决定与业务结果：

| 闭包返回 | 助手行为 |
| --- | --- |
| `Ok(TxOutcome.Commit(value))` | 等待提交成功后返回 Ok(value)；提交失败返回提交错误，包括 OutcomeUnknown，不重试 |
| `Ok(TxOutcome.Rollback(value))` | 等待回滚成功后返回 Ok(value)；回滚失败返回回滚错误 |
| `Err(error)` | 尝试回滚后返回原始 error；即使连接已因 SQL 错误被弃用，也不让回滚的 TransactionClosed 等错误覆盖原错误 |

begin 成功后回调只调用一次；begin 失败时不调用。闭包内的 `return` 只退出闭包，不会绕过事务收尾。
取消或运行时失败沿用拥有事务的释放规则，弃用连接并由服务器终止未提交事务；提交已发出时仍可能结果未知。
助手不会在取消后额外运行异步回滚；回调中不要通过 SQL 手动改变事务边界。

完整用法见[订单示例](../examples/postgres_orders.jk)：订单确认返回 Commit(Confirmed(id))，
冲突或库存不足返回 Rollback(Conflict/Insufficient)，由助手统一完成事务收尾。

返回类型可由外围函数的 Result<T, DbError> 推导。赋给局部变量时可显式标注
`let result: Result<T, postgres.DbError> = pool.transaction(...)`，随后再用 `?` 或 `!` 解包；
当前推导不保证跨末尾的解包运算符反推闭包结果类型。

事务边界由 Transaction 管理。不要在普通语句中手动提交或回滚事务。池连接成功归还前执行 DISCARD ALL，
不跨借用保留临时表、会话参数或锁。取消排队的获取操作不会执行 SQL；取消已在执行的操作、放弃事务、
数据库执行错误或结果解码失败会弃用该连接，在途事务句柄失效。该后端停止执行的时刻取决于 PostgreSQL
何时观察到断连；下一位借用者不会复用仍在执行的连接。可通过数据库角色配置 statement_timeout 来限制服务端运行时间。

DbError 可用 Show 输出。原 Invalid、Closed、Limit 变体分别改名为 InvalidRequest、TransactionClosed、LimitExceeded；宿主状态码不变。
InvalidRequest 表示 URL、Options 或参数编码无效；TransactionClosed 表示事务连接已被弃用，不能继续操作该事务。
建连失败为 Connect（无 SQLSTATE 时为空串），借出连接失败为 AcquireFailed 或 AcquireTimeout。
LimitExceeded 表示未提交本次 SQL 的请求或服务资源限制，包括 SQL／参数大小、参数数量、后台驱动数量与在途请求上限。ResultRead(UnsupportedType / ResultLimit / ValueRange / ArrayShape) 表示已发送 SQL，但列无法解码、结果超限或值／数组形状超出语言支持范围；自动提交写入可能已经生效，不能直接重试。事务中发生这种错误会弃用连接。
JsonCodec 若来自参数构造则尚未发送 SQL；若来自 FromSql 读取则已接收结果，事务保持可用，错误同样不代表自动提交写入没有生效。
提交或自动提交语句已交给驱动而连接丢失时，结果可能未知；模块不重试 SQL。取消任务不返回错误回执。
结果超限、不能解码、语言任务失败同样不能作为外部效果未发生的证据。每个进程最多 8 个独立池，
每池最多 64 个待完成调用（还受任务预算约束）；使用 share 可以共用池。

[订单示例](../examples/postgres_orders.jk) 在同一个事务中写入唯一键 (customer, request_id)、订单和库存，
使用绑定值读取已有订单并检查数量。为专用示例数据库设置 JOKY_POSTGRES_URL 后运行
`joky run examples/postgres_orders.jk`。重复运行会取回同一订单号。示例会在该库创建两个带 joky_demo_ 前缀的表。

[HTTP 订单服务](../examples/postgres_orders_http.jk) 在启动时打开一个容量为 4 的池，绑定回环随机端口，
为固定演示用户 1 处理 `POST /orders`。用专用示例库运行 `joky run examples/postgres_orders_http.jk`，
将打印的端口赋给 PORT 后可重复执行：

```sh
curl -i "http://127.0.0.1:$PORT/orders" -H 'Content-Type: application/json' -H 'Idempotency-Key: order-42' -d '{"qty":10}'
```

首次确认和同键同数量重放均返回 200 和相同的 order_id。同键变更数量或库存不足返回 409。
请求须携带一个非空、至多 128 字节的 Idempotency-Key，以及正 Int64 数量，输入无效返回 400。
若提交回执丢失，服务返回 503 并提示沿用原键。未收到 HTTP 响应时客户端也可用同一键重试。

安装 PostgreSQL 的 initdb 与 pg_ctl 后，普通用户可运行
`cargo test --test postgres -- --include-ignored`。集成测试自行启动临时回环数据库，并在 COMMIT 回包处断线。

## HTTP 客户端 joky/http

`http.Client.http(host, port)!` 创建明文客户端，`http.Client.https(host, port, tls_config)!` 创建 HTTPS 客户端。
构造时传入主机名或 IPv4 地址和非零端口。每次请求使用以 `/` 开头的路径（可含查询串），向同一主机新建连接。
HTTPS 使用该主机名或 IP 验证证书，可传入 `tls.ClientConfig.web_roots()!` 或自定义 CA 配置。

| 调用 | 行为 |
| --- | --- |
| `client.get(target)` | 发送 GET |
| `client.post_json(target, text)` | 以 application/json 原样发送给定文本，按字节计算 Content-Length |
| `client.request(method, target, headers, body)` | Method 可选 Get、Head、Post、Put、Patch、Delete、Options。正文按字节发送，GET 和 HEAD 须为空 |

三个方法均为 `@suspends`，返回 `Result<ClientResponse, ClientError>`。成功读完响应即可读取
`status: UInt16`、按接收顺序存放的 `headers` 和原始 `body` 字节；404、409 等也作为普通响应返回。
通用请求可传一个 Content-Type 标头，名称忽略大小写，值须为有效媒体类型。
POST、PUT、PATCH、OPTIONS 总是发送按字节计算的 Content-Length，DELETE 带正文时也发送。
旧的 Method.PostJson 调用可改用 post_json，或传 Method.Post 和显式的 application/json 标头。
客户端校验出站目标和头字段，拒绝 CR/LF 注入及覆盖 Host、Content-Length、Transfer-Encoding 等保留头。
客户端不跟随重定向，也不自动重发请求。POST 已发出而响应丢失时，由业务决定是否携原幂等键重试。

`connect_timeout` 默认 10s，合计覆盖 DNS、TCP 建连和 TLS 握手。`exchange_timeout` 默认 10s，
合计覆盖发送和读取完整响应，分段读取不重置期限。两者须为正。错误区分 Connect（携连接错误）、
Handshake（携 TLS 错误）、ConnectTimeout、ExchangeTimeout、Transport、InvalidRequest、InvalidResponse、
SizeLimit 和 UnsupportedFraming。超时／取消会结束当前连接。

HTTP/1.1 响应支持 Content-Length、基本 chunked 以及关闭连接定界。HEAD 响应、204 和 304 没有正文，即使 HEAD 声明非零 Content-Length 也不读取正文；
可跳过临时 1xx 响应，拒绝 101 升级、重复长度及同时声明长度与分块。TLS 关闭定界正文须读到 close_notify。
`max_body` 可设为 0 至 1 MiB，默认 1 MiB。各段响应头共用 16 KiB 预算，每段至多 64 个字段；
分块元数据另限 16 KiB。chunk 扩展、非空 trailer 及其他传输编码返回错误，正文不会自动解压。

运行 `joky run examples/http_client.jk` 可在回环端口启动服务，依次完成健康检查和 JSON POST 后排空退出。
参见[客户端示例](../examples/http_client.jk)。

## TLS 字节流 joky/tls

模块使用 rustls 的 TLS 1.2／1.3 配置。配置与连接都是拥有值，构造和 I/O 方法均为 `@suspends`，
返回 `Result<…, tls.TlsError>`。配置可用于多次握手，独立拥有的配置和 TlsStream 可转移到 Parallel worker。
握手消费调用方已有的 TcpStream，域名解析和 TCP 建连仍由 `tcp.connect` 完成。
`server_name` 只借用，可直接传命名字符串或显式 `&name`；成功、失败或取消后原字符串仍由调用者持有。
TLS 会话在开始握手前保存所需服务名称，不保留调用方的字符串引用，也不再要求先转换成字节数组。

| API | 行为 |
| --- | --- |
| `tls.ClientConfig.web_roots()` | 使用随程序编译的 webpki-roots 公共根证书。系统钥匙串的额外 CA 不会自动导入 |
| `tls.ClientConfig.from_ca_pem(pem)` | 仅信任给定 PEM 中的 CA，空信任集报错 |
| `config.connect(socket, server_name: &String)` | 按 DNS 名或 IP 校验对端服务证书。名字与 TCP 拨号地址分开传入，便于连接指定地址时仍验证服务身份 |
| `tls.ServerConfig.from_pem(chain, key)` | 加载叶证书在前的 PEM 链和匹配的未加密 PEM 私钥。每个输入最多 128 KiB |
| `config.accept(socket)` | 完成服务端握手并返回 TlsStream。首版使用单个服务端身份，未启用客户端证书认证、ALPN 或会话恢复 |
| `config.share()`（ServerConfig） | 返回独立拥有的配置句柄，复用已解析的证书和密钥 |
| `stream.read(limit)` | 返回最多 16 KiB 的当前明文，收到经认证的 close_notify 且缓冲读尽时返回空数组 |
| `stream.read_exact(n)`／`read_until(delimiter, limit)` | 返回 Option 字节数组，保留同一 TLS 记录中剩余字节。分隔符计入长度。读到半帧后关闭返回 UnexpectedEof |
| `stream.write_all(bytes)`／`stream.close()` | 分记录写出所有字节。close 消费流，发送 close_notify 后释放 socket。普通析构直接释放资源 |

单次读写参数上限 1 MiB。`read(0)` 与零长度的分隔符读取返回 Limit，`read_exact(0)` 返回空帧。
底层 TCP 在 close_notify 前结束时返回 UnexpectedEof。错误还区分 InvalidConfig、InvalidName、
Certificate、Protocol、Limit、Io 和 Unusable。挂起的读写若被取消，后续操作返回 Unusable，
由作用域清理连接。发送可能已经写出前缀。应用可用 race 给独立的握手和 I/O 设置截止时间。

[HTTPS 示例](../examples/https_server.jk) 从环境变量读取证书链和密钥路径，复用 HTTP 示例的 handler。
在仓库根目录使用本地测试身份启动服务，将打印的端口赋给 PORT 后执行 curl。部署时使用服务自己的证书和私钥。

```sh
JOKY_TLS_CERT=tests/fixtures/tls/server.pem JOKY_TLS_KEY=tests/fixtures/tls/test-only-key.pem joky run examples/https_server.jk
curl --cacert tests/fixtures/tls/ca.pem "https://localhost:$PORT/health"
```

## Protobuf 代码生成与 joky/protobuf

`protoc-gen-joky` 从 proto3 描述符生成公开记录、字段以及 `encode` / `decode` 方法。
默认生成 Joky，传入 `--joky_opt=godot` 可生成使用相同线格式的 Godot 4 客户端。
生成的 Joky 代码通过 `joky/protobuf` 处理 varint、定宽小端数和长度分隔字段。
`Message.decode(&bytes[..])` 返回 `Option<Message>`，缺失字段取默认值，截断或非法编码返回 None。
生成器的安装、字段支持范围与互操作测试见 [Protobuf 工具](../tools/protoc-gen-joky/README.md)。

## 内置 TCP 模块 joky/tcp

连接成功或接受连接后，可调用 `stream.set_nodelay(true)` 关闭该连接的 Nagle 算法，
`set_nodelay(false)` 可重新启用。两者返回 `Result<Unit, IoError>`。
`stream.nodelay()` 返回操作系统读取的 `Result<Bool, IoError>`。这两个方法均为 `@suspends`，
应在将 `TcpStream` 移入缓冲、TLS 或拆分读写端之前调用。默认使用操作系统的设置。

显式导入 `joky/tcp.{type Address, type TcpListener, type TcpStream, type IoError, type ErrorKind, type Shutdown}`。
CLI、独立 AOT 程序和 Godot 脚本使用同一模块，不需要逐脚本注册 socket 宿主。
所有网络操作标记 `@suspends`；bind、地址查询、shutdown、close 通常在首次 poll 完成。
`TcpListener.bind` 同时绑定并进入监听状态，没有分离的 bind/listen 阶段或 backlog 配置。

日常使用可只导入 `joky/tcp`，通过主机名或数值 IP 字符串建立端点：

| 操作 | 返回类型 |
| --- | --- |
| `tcp.listen(host: &String, port: UInt16)` | `Result<TcpListener, EndpointError>` |
| `tcp.connect(host: &String, port: UInt16)` | `Result<TcpStream, EndpointError>` |

两个入口均为 `@suspends`，支持 Local 和 Parallel。host 与 port 分开传入，格式约束与
`dns.lookup` 相同；例如 `tcp.listen("127.0.0.1", 7777)` 和 `tcp.connect("localhost", 7777)`。
每次调用解析一次，按系统返回顺序逐个尝试地址，首次成功便返回；listen 只创建一个监听器，
不同时监听 IPv4 与 IPv6。数值 IP 直接解析，不进入系统解析线程池；端口 0 在 listen 时分配端口。
`EndpointError.Resolve(dns.ResolveError)` 保留解析错误；全部候选失败则返回
`EndpointError.Io(IoError)`，携带最后一次 socket 错误。各次失败会释放临时 socket。
不进行多地址竞速，也没有隐含超时；可使用 `race` 配合定时器取消等待。
已有 Address 时继续使用下述 `TcpListener.bind` / `TcpStream.connect`，跳过解析。

地址是 Copy 值，内部字段私有，不执行 DNS：

| 构造/查询 | 语义 |
| --- | --- |
| `Address.ipv4(ip: UInt32, port: UInt16)` | 网络字节序整数；`0x7f000001` 为 127.0.0.1，0 为任意 IPv4 地址 |
| `Address.ipv6(high: UInt64, low: UInt64, port: UInt16)` | 网络字节序上下两半；`(0, 1)` 为 ::1，`(0, 0)` 为任意 IPv6 地址 |
| `address.with_scope(index: UInt32)` / `scope_id()` | IPv6 接口 scope ID；IPv4 的非零 scope 在 bind/connect 返回 InvalidInput |
| `port()` / `is_ipv6()` / `high()` / `low()` | 按值查询端口、地址族与地址位；端口 0 在 bind 时请求系统分配端口 |

网络拥有者不可复制，没有公开构造器，可以移入无引用的聚合、容器和 State。
`&mut` 方法的独占借用保持到完成或取消；无引用的多字段拥有包装同样可跨 Pending 借用。
可直接查询、追加和解析返回数组；数组、Slice 和元素引用均可跨挂起，活跃视图仍阻止冲突修改及扩容。

| 操作 | 返回类型 |
| --- | --- |
| `TcpListener.bind(address)` | `Result<TcpListener, IoError>` |
| `listener.accept()` | `Result<TcpStream, IoError>`；对端地址通过 stream.peer_addr 查询 |
| `listener.accept_until(stop: &shutdown.Controller)` | `Result<Option<TcpStream>, IoError>`；收到连接为 Some，停机为 None，接受错误原样返回 |
| `TcpStream.connect(address)` | `Result<TcpStream, IoError>` |
| `stream.split()` | 消费完整连接，返回 `(TcpReader, TcpWriter)` |
| `listener.local_addr()` / `stream.local_addr()` / `stream.peer_addr()` | `Result<Address, IoError>` |
| `stream.read(limit: UInt64)` | `Result<Array<UInt8>, IoError>` |
| `stream.write(bytes: &Slice<UInt8>)` | `Result<UInt64, IoError>` |
| `stream.write_all(bytes: Array<UInt8>)` | `Result<Unit, IoError>`；写完全部输入或返回错误 |
| `stream.shutdown(Shutdown.Read/Write/Both)` | `Result<Unit, IoError>`；保留拥有者和未关闭方向 |
| `stream.close()` / `listener.close()` | 消费拥有者，返回 `Result<Unit, IoError>` |

accept_until 在入口观察到已停机时直接返回 Ok(None)，不取走已排队的连接；否则竞争 accept 与 stop.wait。
停机获胜时取消等待中的 accept，外层取消时清理两个分支，均归还借用且不关闭监听器。
成功接受不触发停机。连接与停机同时就绪时不保证停机优先，应用应在业务准入前再次检查 requested；
取消不会撤销已经接受连接等副作用。该方法不负责连接排空或宽限期。
针对性回环用例见 [tcp_accept_until.jk](../tests/fixtures/tcp_accept_until.jk)。

read 的 limit 必须在 1..=1048576；超过限制或零上限返回 `Err(InvalidInput)`。
`Ok` 最多返回 limit 字节；正上限下的空 `Ok` 表示 EOF。读取任意字节，不隐式验证 UTF-8。
write 借用字节切片并为本次请求复制该范围的宿主快照，单次最多 1 MiB；过大返回 InvalidInput。
可写连接接受空切片并返回 `Ok(0)`。非空成功返回已写入的正字节数。短写后原缓冲区仍由调用方持有，
可用 `bytes.slice(offset, end)` 继续提交同一段的后缀，每次仅按成功返回的计数推进 offset。
write_all 消费最多 1 MiB 的数组，空输入直接 `Ok(())`，过大返回 InvalidInput。
它保留拥有型输入，运行时按已写偏移分块发送。
错误或取消可能留下已发送前缀，接口不返回该前缀长度；不能盲目重发整个输入。
取消释放独占借用，连接可继续使用，但应用协议须自行处理不完整消息，必要时关闭连接。
读满指定长度、分隔符与行读取见下文 BufferedTcp。

`IoError.kind()` 返回 ConnectionRefused、ConnectionReset、ConnectionAborted、NotConnected、
AddrInUse、AddrNotAvailable、BrokenPipe、PermissionDenied、InvalidInput、TimedOut、WriteZero 或 Other。
`os_code()` 返回原生 OS 错误码的 UInt32 位表示，无原生码时为 0；业务逻辑优先匹配 kind。
WouldBlock 留在 Pending，Interrupted 会重新排队；协议错误、就绪驱动故障和运行时配额不足
仍终止任务，不包装成 EOF 或业务成功。

未显式 close 时，作用域退出、任务取消和实例关闭自动同步释放 socket。
close 完成本地句柄释放；它不等待对端确认、冲刷应用缓冲或承诺数据送达。
Mio 的句柄析构没有可取回的 OS close 状态，当前正常 close 返回 Ok；shutdown 的系统错误
通过 Result 单独报告。取消不会撤销已经发生的接收或发送前缀。
活跃 socket 绑定首次登记的执行器，不支持跨执行器迁移。

可执行回环用例见 [tcp.jk](../tests/fixtures/tcp.jk)，包含 IPv4/IPv6、部分读取、EOF、
半关闭、端口占用及取消后复用；连接拒绝由独立测试注入保留端口。运行 `cargo run -- run tests/fixtures/tcp.jk`；
加 `--interpreter` 使用解释器，`joky build tests/fixtures/tcp.jk` 可生成独立原生程序。
每个 Local 执行器或 Parallel 任务池最多准入 4096 个 TCP socket，监听器、空闲连接、正在 connect/accept 的预留名额
均计数；创建前预留，失败、取消、显式关闭或自动清理同步归还。额度不足为终止性 ResourceLimit。
就绪登记另有 4096 上限，字节请求及任务存储预算继续独立生效。

[组合示例](../tests/fixtures/tcp_composition.jk) 包含三个并发客户端、write_all、
`race { pending(&mut listener), task.sleep(2ms) }` 超时取消、监听器复用和发送取消前缀验证。
该例使用 Unit 分支和真实单调时间取消操作；返回数据时可将请求与定时器包装成相同的 Result 类型，
拥有式挂起闭包也可使用 `task.timeout(duration, operation)`；借用监听器的场景继续使用直接 race。
[Godot 网络示例](../integrations/godot/demo/network.jk) 与 GDScript 对端收发并验证引擎生命周期。
域名解析使用下述 `joky/dns`，TLS 由 `joky/tls` 包装已连接的流。

### 独立读写端 TcpReader / TcpWriter

导入 `joky/tcp.{type TcpReader, type TcpWriter}`；`stream.split()` 为消费式 `@suspends` 方法，
通常首轮完成，不进行网络等待。拆分后完整 stream 不再可用。两端不可复制、不可伪造，
各有独立的拥有控制块，保活同一个 socket；不复制描述符，也不增加 socket 准入计数。

| 接收端 | 发送端 |
| --- | --- |
| `reader.read(limit)` → `Result<Array<UInt8>, IoError>` | `writer.write(bytes: &Slice<UInt8>)` → `Result<UInt64, IoError>` |
| — | `writer.write_all(bytes)` → `Result<Unit, IoError>` |
| — | `writer.write_message(bytes, limit)` → `Result<Unit, IoError>`；四字节大端头与有界载荷 |
| `reader.local_addr()` / `peer_addr()` → `Result<Address, IoError>` | `writer.local_addr()` / `peer_addr()` → `Result<Address, IoError>` |
| `reader.shutdown()` → `Result<Unit, IoError>` | `writer.shutdown()` → `Result<Unit, IoError>` |
| `reader.close()` 消费端 → `Result<Unit, IoError>` | `writer.close()` 消费端 → `Result<Unit, IoError>` |

读写上限、实际前缀、EOF 和取消约束沿用完整 stream。同一连接允许一个读和一个写同时 Pending，
每端仍独占借用，两个同方向操作被拒绝；两项等待分别占用一个就绪登记名额。
普通操作取消仅撤销自己的等待与 lease，另一方向不被撤销；所属任务整体取消仍清理全部分支。

shutdown 仅结束本方向并保留端：成功后重复 shutdown 为 Ok，读取返回 EOF，发送（含空写入）
返回 NotConnected。失败仍报告系统错误，不标记成功；close 无论方向 shutdown 成功与否都释放端，
自动清理同步尝试方向 shutdown，忽略无法返回的错误。发送端自动清理 尝试发送 FIN，接收端仍可读取；
接收 EOF 或接收端自动清理 不终止另一端发送，允许 EOF 后回复。关闭后的两端保留建立连接时的地址。
最后一个端释放时关闭底层 socket 并退还名额。拆分发布期间的配额不足为终止性 ResourceLimit。

[拆分回环用例](../tests/fixtures/tcp_split.jk) 覆盖双向字节序、EOF 后回复、方向关闭与自动清理、
操作取消后复用，以及拥有聚合中的两端。发送端 write_message 的格式、上限、输入消费和前缀约束
与下文 BufferedTcp.write_message 相同；合法空消息在 shutdown 后仍返回 NotConnected。

### 缓冲接收端 BufferedTcpReader

`buffered.split()` 消费已有 BufferedTcp，签名为
`@suspends -> (BufferedTcpReader, TcpWriter)`；已有接收数组、消费偏移、capacity 以及
EOF/已记住的 IoError 全部转移到接收端，不重新读取或复制缓存。原包装不可继续使用。

显式导入 `joky/tcp.{type BufferedTcpReader}`。也可用 `BufferedTcpReader.new(reader)`
或 `BufferedTcpReader.with_capacity(reader, capacity)` 消费原始 TcpReader 建立空缓存；
默认 capacity 为 16384，合法范围为 1..=1048576，非法构造返回 InvalidLimit 并释放传入的读端。

read、read_exact、read_until、read_line、read_message 与 capacity、buffered_len、is_eof
沿用下文 BufferedTcp 的签名、读取顺序、上限和错误语义。接收端不提供发送接口。
local_addr/peer_addr、shutdown、消费式 close 的返回值与原始 TcpReader 相同；它们均挂起。
shutdown 只结束底层接收方向，已收到的缓存仍可读取；缓存耗尽后观察 EOF，已记住的 I/O 错误
仍保持原值。close/自动清理丢弃缓存并结束读端，不释放仍存活的写端。

拆分后可以并行借用一个 BufferedTcpReader 和一个 TcpWriter。完整消息读取或发送在取消、
截断和分帧超限后仍不承诺恢复协议边界；应用须协调并释放两端来结束连接。
[缓冲拆分用例](../tests/fixtures/buffered_tcp_split.jk)覆盖缓存交接、双向消息、EOF 后回复与取消。

### 有界接收缓冲 BufferedTcp

显式导入 `joky/tcp.{type BufferedTcp, type ReadError}`。BufferedTcp 消费一个 TcpStream，
在 Joky 库层保存接收数组、消费偏移和读取状态；不引入新的 socket 或执行器。

| 操作 | 语义 |
| --- | --- |
| `BufferedTcp.new(stream)` | 返回 BufferedTcp，默认缓冲上限 16384 字节 |
| `BufferedTcp.with_capacity(stream, capacity: UInt64)` | `Result<BufferedTcp, ReadError>`；上限必须在 1..=1048576，非法时返回 InvalidLimit 并释放传入的 stream |
| `buffered.read(limit: UInt64)` | `@suspends -> Result<Array<UInt8>, ReadError>`；合法上限为 1..=1048576，返回独立拥有的数组 |
| `buffered.read_exact(length: UInt64)` | `@suspends -> Result<Option<Array<UInt8>>, ReadError>`；读取完整 length 字节，合法长度为 0..=1048576 |
| `buffered.read_until(delimiter: UInt8, limit: UInt64)` | `@suspends -> Result<Option<Array<UInt8>>, ReadError>`；读取到单字节分隔符（包含分隔符），limit 为 1..=1048576 |
| `buffered.read_line(limit: UInt64)` | `@suspends -> Result<Option<String>, ReadError>`；读取 LF 结尾的完整行，移除 LF 或 CRLF，验证 UTF-8；limit 包括结束符，为 1..=1048576 |
| `buffered.read_message(limit: UInt64)` | `@suspends -> Result<Option<Array<UInt8>>, ReadError>`；读取四字节大端长度前缀的完整消息，返回载荷；limit 只计载荷，为 0..=1048576 |
| `buffered.write_message(bytes: Array<UInt8>, limit: UInt64)` | `@suspends -> Result<Unit, IoError>`；消费 bytes，先验证载荷上限再发送长度头与完整载荷；limit 为 0..=1048576 |
| `buffered.capacity()` / `buffered.buffered_len()` | 同步共享借用查询缓冲上限与尚未交付的字节数 |
| `buffered.is_eof()` | 同步查询是否已观察到 EOF；对端关闭但本地尚未读到 EOF 时仍为 false |
| `buffered.write_all(bytes)` | 挂起并转发到原 stream，沿用 `Result<Unit, IoError>` 与发送前缀约束 |
| `buffered.split()` | 消费包装，挂起并返回 `(BufferedTcpReader, TcpWriter)`，保留已有接收状态 |
| `buffered.close()` | 消费包装及缓存，挂起并关闭原 stream，返回 `Result<Unit, IoError>` |

read 优先返回缓存中的字节，不拼接下一次 socket 读取；缓存耗尽后才按 capacity 读取一次。
因此成功长度至多为 limit 和 capacity 的较小值，也可能更短。消费前缀通过偏移保留到下次
填充，不逐字节移除或搬移；返回数组的修改与释放不影响剩余缓存。缓冲按需分配，不预先
分配 capacity 字节；缓存、独立返回数组、填充时的旧/新数组和宿主快照均计入实际存储峰值，
capacity 不代表整个操作的内存额度。

ReadError 的 InvalidLimit 表示非法读取上限或构造上限，Io(error) 保存原 IoError。
非法读取不消费缓存，也不改变 EOF/错误状态。read 正上限下的空成功表示 EOF，后续合法 read
继续返回空成功；第一次 I/O 读取失败后，后续合法 read 返回同一错误，二者均不再次读取 socket。
运行时配额或任务故障仍终止任务，不记成业务错误。

三个完整读取方法不把一次 TCP read 当作消息边界，结果可以超过接收缓冲 capacity。
尚未读取任何消息字节时遇到 EOF，返回 `Ok(None)`；成功读取完整边界返回 `Ok(Some(value))`。
read_exact(0) 不读取 socket，始终返回 Some(空数组)，包括已知 EOF 或读取错误状态；空行返回
Some(空 String)，可与 EOF 区分。read_exact 在收到首个字节后才分配目标载荷容量。
read_until/read_line 要求结束符，EOF 前的非空未结束前缀返回 `UnexpectedEof(count)`，
count 为本次已消费的字节数；read_exact 未读满时同样报告该错误。

read_until/read_line 的 limit 计入分隔符或 CRLF；若正好达到 limit 仍未找到结束符，立即返回
`LimitExceeded`，不再探测下一字节或 EOF。底层预读的后续字节留在缓存中；成功结果长度不超过
limit，失败前缀已消费并释放，不返回部分结果。通常应结束连接；明确知道协议边界时可以自行
丢弃剩余消息来恢复，不能直接重试整个读取。I/O 失败也会释放已累积的前缀并传播 Io(error)。

read_line 移除结束符后调用 String.from_utf8；内部 CR、NUL 等保持不变。
`InvalidUtf8(error)` 保留 Utf8Error 的 code 与相对于该行正文的字节 offset。
这时完整行已消费，后续行仍可读取；没有 LF 的末行先报 UnexpectedEof，不作为正常行返回。
接收阶段每次至多扫描/复制 16 KiB，未完成时 yield；最终 UTF-8 校验沿用同步的
String.from_utf8。结果、接收缓存和宿主请求均计入实际存储峰值。

read_message/write_message 使用固定四字节大端无符号长度，头后的载荷可以是任意二进制数据。
长度不包括头，不依赖本机字节序；read_message 只返回载荷，不自动验证 UTF-8。
limit 为 0 时只接受空消息；空消息仍有四字节零头，返回 `Some(空数组)`，可与正常 EOF 区分。

read_message 在读取头前拒绝大于 1 MiB 的 limit；读完头后先比较声明长度与 limit，超限返回
LimitExceeded，不按声明长度分配载荷或继续读取。四字节头已消费，底层可能预读的载荷仍留在
缓存中；应结束协议连接，不直接把载荷当作下一条消息的头。
只有尚未读取任何头字节时遇到 EOF 才返回 None；头未读满或合法非空载荷缺失/截断均为
UnexpectedEof(count)，count 为本条消息已消费的总字节数，包含头：1..=3 表示头截断，
4 表示有完整头但没有载荷，更多表示部分载荷。I/O 错误保持为 Io(error)。

write_message 对非法 limit 或大于 limit 的载荷返回 IoError 的 InvalidInput，释放输入且不写入
任何字节。验证后分开发送头与载荷，不建立「载荷加头」的大数组，因此正好 1 MiB 的载荷仍
合法。空消息也须成功发送完整零头；发送错误保留原 IoError，可能已经写出头或部分载荷。
发送错误后应关闭连接，不能直接重发整个消息。
这两个方法沿用独占可变借用，一次调用不会被同一包装的另一个读写调用交错。

取消任一读取可能发生在 socket 已接收字节但尚未保存到包装中，或消费偏移已推进但返回值尚未
交付时；取消 write_all/write_message 也可能留下发送前缀。首版要求应用在取消操作后 drop/close
该包装并结束协议连接，不承诺恢复未完成消息或安全重试。

[消息回声示例](../examples/tcp_messages.jk) 在同一程序中并行运行有限的 TCP 服务与客户端，
逐条回传 ASCII、UTF-8 与空消息，最后通过关闭连接结束服务。运行
`cargo run -- run examples/tcp_messages.jk`，输出 hello、你好和一行空行；也支持解释器与独立 AOT。

[双向会话示例](../examples/tcp_duplex.jk)在同一连接上拆分缓冲接收端与发送端，
用 join 同时等待推送和发送命令。回环服务独立推送三条消息，再由各自发送端 shutdown
发出 EOF；两端完成后整个会话释放。`cargo run -- run examples/tcp_duplex.jk` 输出 1、2、3，
也支持解释器与独立 AOT。示例用有限轮次结束，应用可将收发循环维持到协议结束或截止时间。

Godot 的[双向会话脚本](../integrations/godot/demo/network_duplex.jk)把网络拥有者留在所属任务中，
通过短 State 调用获取发送命令、发布收发进度。接收空帧或干净 EOF 时通知发送端停止；
截止时间取消整个收发组并释放两端，不能对不完整消息盲目重试。
[引擎验收](../integrations/godot/demo/tests/network_duplex.gd)覆盖接收等待时发送、写背压时接收、
暂停、重载、节点退出/销毁及迟到事件。

Godot 的[缓冲消息脚本](../integrations/godot/demo/network_messages.jk)通过所属任务与短 State 访问
组合消息/行读取；[真实引擎对端](../integrations/godot/demo/tests/network_messages.gd)验证分片与生命周期。


## 本机路径模块 joky/path

`import joky/path.{type Path}` 提供拥有 UTF-8 文本的 `Path`。`Path.from(text)` 移入原文本并保留拼写。
`into_string()` 消费路径并取回文本，`to_string()` 和 `clone()` 创建独立副本。
`IntoPath.into_path(value)` 将 `String` 或 `Path` 移入 `Path`。`IntoPath.copy_path(&value, max_bytes)`
在路径未超过字节限额时返回独立的 `Some(Path)`，否则返回 None。

| 方法 | 行为 |
| --- | --- |
| `join(child: &String) -> Path` | 按运行平台的本机路径规则拼接。绝对子路径可替换原路径 |
| `parent() -> Option<Path>` | 根和空路径返回 None，单个相对组件的父路径为空路径 |
| `file_name() -> Option<String>` | 取最后的文件名，忽略末尾分隔符 |
| `extension() -> Option<String>` | 取最后一个点后的扩展名。单个前导点不算扩展名，末尾点可产生空扩展名 |
| `is_absolute()` / `is_empty()` | 判断本机绝对路径或原文本为空 |

这些操作同步执行词法处理，无需文件服务，也不查询当前目录或符号链接。空路径和 NUL 等文件输入限制
在提交文件请求时检查。路径的拼接和父路径判断不提供目录隔离。

## 内置文件模块 joky/fs

显式 `import joky/fs`。`File` 是非 Copy 的拥有型记录，私有字段为内部资源
`fs.FileOwner`；移动、返回、Result/记录/State 保存与自动清理遵循普通拥有值规则。

| 接口 | 结果 |
| --- | --- |
| `fs.open<P: IntoPath>(path: &P, options: fs.OpenOptions) @suspends` | `Result<File, IoError>`，接受 `String` 或 `Path` |
| `fs.rename(from: &String, to: &String) @suspends` | `Result<Unit, IoError>` |
| `fs.remove_file(path: &String) @suspends` | `Result<Unit, IoError>` |
| `fs.create_dir(path: &String)` / `fs.remove_dir(path: &String)` @suspends | `Result<Unit, IoError>`，创建一级目录或删除空目录 |
| `fs.create_dir_all<P: IntoPath>(path: &P) @suspends` | `Result<Unit, IoError>`，递归创建缺失目录，已有目录视为成功 |
| `fs.write_atomic<P: IntoPath>(path: &P, bytes: &Slice<UInt8>) @suspends` | `Result<Unit, IoError>`，原子发布完整的字节内容 |
| `fs.write_text_atomic<P: IntoPath>(path: &P, text: &String) @suspends` | `Result<Unit, IoError>`，原子发布 UTF-8 文本 |
| `fs.metadata(path: &String) @suspends` | `Result<Metadata, IoError>`，kind 为 Regular、Directory、Symlink 或 Other，size 为宿主报告的字节数。末级符号链接返回链接本身的信息，包括悬空链接 |
| `fs.read_dir(path: &String) @suspends` | `Result<Array<String>, IoError>` |
| `file.read(&mut self, limit: UInt64) @suspends` | `Result<Array<UInt8>, IoError>` |
| `file.write(&mut self, bytes: &Slice<UInt8>) @suspends` | `Result<UInt64, IoError>` |
| `file.read_all(&mut self) @suspends` | `Result<Array<UInt8>, IoError>` |
| `file.read_all_limited(&mut self, max_bytes: UInt64) @suspends` | `Result<Array<UInt8>, IoError>` |
| `file.write_all(&mut self, bytes: Array<UInt8>) @suspends` | `Result<Unit, WriteError>` |
| `file.read_text(&mut self) @suspends` | `Result<String, ReadTextError>` |
| `file.read_text_limited(&mut self, max_bytes: UInt64) @suspends` | `Result<String, ReadTextError>` |
| `file.write_text(&mut self, text: String) @suspends` | `Result<Unit, WriteError>` |
| `file.seek(&mut self, from: fs.SeekFrom) @suspends` | `Result<UInt64, IoError>` |
| `file.sync_all(&mut self) @suspends` | `Result<Unit, IoError>` |
| `file.close(self) @suspends` | `Result<Unit, IoError>` |

带 `IntoPath` 约束的文件操作共享借用 `String` 或 `Path`。可显式传 `&path`，也可让调用自动共享借用。
这些操作在 4096 字节限额内通过 `copy_path` 取得本地快照。
文件服务在提交异步请求时建立所需路径快照，不把语言字符串的引用交给后台工作线程。
字面量和临时字符串保活到调用结束；失败或取消后借用结束，已提交操作仍遵循原有取消规则。
`write_text(text: String)` 继续消费文本，将 UTF-8 缓冲区转交给完整写入流程。

这些路径操作与 `open` 共用服务基准目录。输入路径须为非空 UTF-8 字符串，最多 4096 字节，且不能含 NUL。
`create_dir_all` 在文件工作线程处理路径，中间组件为文件时返回错误。失败或取消可留下已经创建的目录。
缺省服务、未提供此能力的 Rust 宿主和文件服务 V1 描述符返回 `Unsupported`。

原子写入允许空内容，单次上限为 1 MiB。Unix 本机服务在目标目录独占创建临时文件，写完并关闭后原子替换目标目录项。
读者通过目标路径打开文件时只会看到完整旧版或新版。新文件以 `0600` 创建并受 umask 约束，替换会使用新文件的元数据。
如果目标是符号链接，替换的是链接目录项。目标父目录必须存在。
写入失败或提交前观察到取消时，工作线程清理临时文件并保留旧文件。提交后即使结果未交付，新内容也可能已经可见。
此接口保证原子可见性。断电持久化需要独立的同步协议。缺省服务、非 Unix 本机实现及文件服务 V1 返回 `Unsupported`。
本机 `rename` 直接请求操作系统重命名；可在同一文件系统内将写好并关闭的临时文件替换到目标文件名。
跨文件系统移动会返回错误。`remove_file` 删除单个文件，缺失返回 `NotFound`，不会递归删除目录。
两种操作开始执行后，即使调用被取消，文件系统也可能已经改变。

`read_dir` 返回目录直接子项的名称，包含文件和子目录，空目录返回空数组；需要固定顺序时可对结果调用 `sort()`。
名称保留空格、换行等合法字符。遇到非 UTF-8 名称返回 `InvalidInput`。单次最多 4096 项，UTF-8 名称
连同项间分隔符合计最多 1 MiB，超限返回 `LimitExceeded`；遍历失败时整个调用返回错误。
Rust 自定义文件服务可以分别实现这些路径操作。未安装文件能力、未实现相应方法或使用 C 版
`FileServiceV1` 时，合法请求返回 `Unsupported`。

`OpenOptions.default()` 仅启用 read。六个公开 Bool 字段为 read、write、append、create、
create_new、truncate。访问模式只能是 read、write、read+write、append、read+append；
write 与 append 不可同时启用。只读不能创建或截断；create 与 create_new 互斥；
truncate 仅可用于 write，不能与 create_new 同用。create 不隐式截断；create_new
要求排他创建；append 每次写入追加，不承诺多次 write 合为原子操作。

`SeekFrom` 为 `Start(UInt64)`、`Current(Int64)`、`End(Int64)`。定位返回绝对字节位置。
路径是非空 UTF-8 String，最多 4096 字节，拒绝 NUL。read 上限为 1–1048576；
返回空数组表示 EOF，允许短读。write 借用输入切片，单次快照最多 1 MiB，超限返回 LimitExceeded。
原 `file.write(bytes)` 调用可改为 `file.write(bytes.slice(0, bytes.len()))`；文本可直接传 `text.bytes()`。
成功短写后可从同一缓冲区按已确认偏移继续写。合法空写返回 0，非空零进度返回 WriteZero。
错误或取消可能留下部分文件内容，缓冲区所有权不能用来判断应重试的文件位置。
close 消费 File；自动清理仅安排后台关闭，需要观察错误时显式 close。

`IoError` 拥有 `kind: ErrorKind` 和 `message: String`。ErrorKind 包括 Unsupported、
PermissionDenied、NotFound、AlreadyExists、InvalidInput、Busy、Closed、LimitExceeded、
WriteZero、SystemFailure；消息最多 1024 UTF-8 字节。没有宿主服务时仍可导入/编译/加载，
合法 open 返回 Unsupported；输入校验先于服务选择。Busy 表示服务未准入该请求。

文件内容是字节；用 `text.into_bytes()` 写入文本，用 `String.from_utf8(bytes)` 显式验证和
转为 String，转换失败得到 Utf8Error。单次 read 可能截在 UTF-8 字符中间；多块读取时
应先拼接或由调用方维护跨块状态；`read_text` 与 `read_text_limited` 已封装完整读取与整体 UTF-8 校验。

`read_all()` 从当前游标读到 EOF，短读继续，每次最多 64 KiB；不隐式 seek，不设置额外的
内容大小上限。数组按实际内容增长，底层请求额度与宿主配置的任务内存预算仍然生效；
分配或预算耗尽遵循既有运行时错误语义。无参数不表示无限内存，也不保证持续产生内容的文件会到达 EOF。

`read_all_limited(max_bytes)` 额外检查内容大小。max_bytes 允许 0，是返回内容的字节上限，
不是总内存预算。达到上限后多读 1 字节探测 EOF；有额外内容则返回 LimitExceeded，
已读内容丢弃，游标可能推进 max_bytes + 1 字节；恰好上限且 EOF 则成功。
两种读取遇到 I/O 失败均丢弃累积内容，不回滚游标；扩容与临时块仍占任务内存。

`read_text()` / `read_text_limited(max_bytes)` 分别在对应字节读取成功后严格解码，返回
`ReadTextError.Io(IoError)` 或 `ReadTextError.Utf8(Utf8Error)`；保留 UTF-8 原因及相对
本次读取起点的错误偏移。字符可跨读块；保留 BOM、NUL 与换行，不做替换或规范化。
I/O 或受限版的超限失败先于 UTF-8 校验。

原来的 `read_all(max_bytes)` / `read_text(max_bytes)` 调用需改为 `_limited` 接口；
不需要内容上限的调用直接省略参数。写入接口保持不变。

`write_all(bytes)` 消费完整输入，每次最多写 64 KiB，继续处理成功短写；输入可超过单次
write 的 1 MiB 限制。遇到错误立即停止，不自动重试 Busy。`WriteError` 有公开字段
`written: UInt64` 与 `error: IoError`；written 只统计此前成功确认的字节，不包含失败请求
中未知的副作用，不能据此盲目重试。非空零进度为 WriteZero。空输入仍走底层空写的状态检查。
`write_text(text)` 按 UTF-8 写完整字符串，错误进度也按字节计算。

完整写入不自动定位、创建、截断、同步或关闭；这些由 OpenOptions 与显式操作决定。
成功不保证持久化或多块原子性；追加模式下各块之间可被其他写入者插入。
取消便利方法不返回部分进度、不回滚效果，当前请求沿用下述取消规则。
[可执行示例](../examples/files.jk)演示 UTF-8 文件的完整读写。

单文件 CLI 的 JIT/解释器与 `joky build` 生成的程序安装本机服务，相对路径以服务启动时的工作
目录为基准，支持绝对路径；该基准不是安全沙箱。嵌入 VM/AOT 默认没有文件服务，
宿主在加载前显式配置，嵌套 VM 不继承。Godot 适配器仅用于嵌入验证，不提供文件服务或
能力开关；合法 open 返回 Unsupported。详见 [Godot 验证范围](../integrations/godot/README.md#嵌入验证范围)。

文件服务使用独立有界工作池，不占 DNS 的线程池，不在调度器 poll/stop 中调用阻塞文件 API。
默认 2 个 worker、64 个排队请求、128 个未回收请求、256 个文件和 16 MiB 请求存储。
取消尚在队列中的操作不关闭既有 File；取消已经开始或完成待领取的操作会逻辑关闭 File，
后台完成后回收。取消不回滚文件效果，也不保证系统调用马上结束。关闭使用打开时预留的
清理位置，不受普通队列已满影响。宿主配置、保活与卸载见[架构说明](architecture.md#文件服务能力与后台生命周期)。

## 内置 DNS 模块 joky/dns

显式导入 `joky/dns.{type ResolveError, type ErrorKind}`；地址类型从
`joky/tcp.{type Address}` 导入，数组与 Result 使用既有标准库类型。
CLI、JIT、解释器、独立 AOT 与 Godot 共用系统解析实现。

`dns.lookup(host: &String, port: UInt16) @suspends -> Result<Array<Address>, ResolveError>`
消费 host，返回可供 `TcpStream.connect` 使用的地址列表。host 和 port 分开传入；
host 限制为 1–1024 字节 ASCII，拒绝 NUL、控制字符、空白、URL、host:port、方括号和 `%zone`。
调用方可传已转换的 punycode，库不执行 IDNA 转换或自行修剪输入；允许系统支持的其他名称，
不额外实施 DNS 标签校验。数值 IPv4/IPv6 直接返回单个地址，不进入线程池；IPv6 不加方括号。
带接口 scope 的数值地址使用 `Address.ipv6(...).with_scope(...)` 构造。

域名查询由系统名称服务处理，包括 hosts、搜索域及系统缓存；不提供 TTL、任意记录查询或
自定义 DNS 服务器。结果保留系统顺序、IPv6 scope ID，按完整地址去重，所有端口使用传入值
（包括 0）。最多返回 64 个地址；超过上限返回错误，空结果同样返回错误。
解析成功不保证连接成功；应用可自行选择候选地址，或使用 `tcp.listen` / `tcp.connect`
按系统顺序尝试。当前不提供多地址连接竞速。

`ResolveError` 有公开字段 `kind: ErrorKind` 与 `message: String`。错误消息最多 1024 字节，
保持有效 UTF-8；系统消息与平台相关，不能根据其文本可靠区分 NXDOMAIN、SERVFAIL 或超时。

| ErrorKind | 含义 |
| --- | --- |
| `InvalidInput` | 主机名格式或输入长度不受支持 |
| `Busy` | 共享服务队列或未回收请求额度已满；立即返回，不等待空位 |
| `NoAddresses` | 系统查询成功但没有地址 |
| `LimitExceeded` | 去重地址超过 64 个 |
| `SystemFailure` | 系统解析失败或服务关闭时排队请求未能执行 |

每份运行时固定共享 4 个工作线程，最多 64 个排队请求与 128 个未回收请求。未回收计数包含
运行中、完成未领取和取消后仍在执行的请求；取消不能绕过并发限制。任务预算耗尽、服务初始化
失败及运行时协议故障沿用终止性错误，不包装为 ResolveError。

lookup 等待时执行器与 Godot 帧可以继续推进。取消只结束当前等待并撤销交付；已开始的系统
解析可能继续阻塞，其额度直到后台结束才释放。可用既有 Unit 分支 race 与定时器停止等待，
不承诺系统调用有界终止。手动驱动原生 CPS 的宿主须在 poll 前初始化 DNS；关闭/卸载契约见
[架构说明](architecture.md#dns-线程边界与关闭)。

[有限解析示例](../examples/dns_lookup.jk)查询 localhost；
[回环行为用例](../tests/fixtures/dns.jk)覆盖数值地址、输入错误、系统查询及解析后 TCP 连接，
无需公网。运行 `joky run examples/dns_lookup.jk`，加 `--interpreter` 使用解释器；
`joky build examples/dns_lookup.jk` 生成独立原生程序。

## JSON 值与数字

显式导入 `joky/json.{type Value, type Number, type NumberError, type NumberErrorKind}`。
模块提供值模型、数字转换和严格编解码；TCP JSON 组合见下文示例。

Value 为非 Copy 的拥有枚举：Null、Boolean(Bool)、Number(Number)、Text(String)、
Array(Array<Value>)、Object(Map<String, Value>)。Boolean/Text 避开基础类型的保留名。
数组保存顺序，对象无顺序契约；没有隐式深拷贝或数值意义的 Eq/Hash。
构造、共享/独占 match、mem.replace、Array.remove/Map.remove 使用普通拥有权规则，
移出的子树独立拥有，取消或作用域退出统一清理。

对象按键、数组按下标均可用 get_ref 查询；越界借用仍是终止性错误。
对象删除返回 Option<Value>，None 表示缺失，Some(Value.Null) 表示移出一个存在的空值。
查询不会复制子树，也不新增 Option<&Value> 接口。

Number 私有保存完整且验证过的 ASCII JSON 数字文本，统一硬上限 1024 字节。
原始拼写保留尾零、指数大小写/符号及负零，超出机器数范围的合法文本仍可保存。
长度检查先于扫描或复制；它不承诺任意精度算术。

| 接口 | 行为 |
| --- | --- |
| Number.from_text(input: &String) | Result<Number, NumberError>，验证完整语法并复制输入 |
| Number.from_i64(value: Int64) / from_u64(value: UInt64) | 拥有十进制 Number |
| Number.from_f64(value: Float64) | Result；拒绝非有限值，有限值最短往返格式，负零保留为 `-0` |
| number.as_text() | &String，共享借用已验证拼写 |
| number.to_i64() / to_u64() | Result；只接受无小数/指数的整数拼写，逐位检查范围 |
| number.to_f32() / number.to_f64() | Result；正确舍入，溢出拒绝，下溢可返回保留符号的零 |

整数转换不经过浮点、不截断小数。`1.0`、`1e0` 返回 NotInteger；这一检查先于整数范围检查。
Int64 接受 `-0` 为 0；UInt64 拒绝带负号的整数拼写，包括 `-0`。
Float64 转换允许精度损失，例如 9007199254740993 舍入为 9007199254740992；文本自身不变。
没有通用 Int64/UInt64/Float64.from_text 入口。

NumberError 的公开字段为 kind、offset；offset 是零基文本字节位置。
kind 包括 InvalidSyntax（首个错误字节或 EOF）、NotInteger（小数点/指数标记）、
OutOfRange（首个使整数超范围的数字，UInt64 负号或浮点溢出为 0）、NonFinite（0）、NumberLimit（1024）。
语法/范围错误是可恢复 Result；内存或执行预算不足沿用终止性运行时错误。
行为样例见 [三后端验收 fixture](../tests/fixtures/json_values.jk)。

### JSON 解码

显式导入 `joky/json.{type Value, type Limits, type DecodeError, type DecodeErrorKind}`。
接口同步返回 `Result<Value, DecodeError>`：

| 接口 | 输入与拥有权 |
| --- | --- |
| json.decode(input: &String) | 默认限额；结果独立拥有字符串、数字文本及子树，不保留输入借用 |
| json.decode_with_limits(input: &String, limits: Limits) | 指定限额，输入保留 |
| json.decode_bytes(input: &Array<UInt8>) | 借用字节数组；先检查长度和严格 UTF-8，成功或失败均保留输入 |
| json.decode_bytes_with_limits(input: &Array<UInt8>, limits: Limits) | 字节入口的指定限额版本 |

只接受一个完整值及前后空白（空格、tab、CR、LF），顶层可为标量。
拒绝 BOM、注释、尾逗号、未转义控制字符、孤立代理项、重复对象键与尾随数据。
JSON 的 `\uXXXX` 支持成对代理项，解码后的 NUL 和非 BMP 标量保留；不接受 Joky 的 `\u{...}` 语法。
重复键按解码后的字符串判断，`"a"` 与 `"\u0061"` 相同；不做 Unicode 规范化。
Number 保留原始拼写和超出机器数范围的合法数字。

Limits 是 Copy 记录，字段均为公开 UInt64；`Limits.default()` 返回以下默认值，它们同时是硬上限。
`limits.is_valid()` 检查配置是否在硬上限内；调用者可降低到零但不能增大，边界按 `实际值 <= 上限` 接受：

| 字段 | 默认/硬上限 | 计数 |
| --- | --- | --- |
| max_input_bytes | 1048576 | 仅解码：完整原始 UTF-8 输入，含空白 |
| max_output_bytes | 1048576 | 仅编码：实际输出字节，含转义及分隔符 |
| max_depth | 128 | 标量根为 0，每层数组/对象加 1，空容器也计入 |
| max_nodes | 65536 | 每个 Value 计 1，含容器和 Null；对象键不另计 |
| max_string_bytes | 262144 | 每个解码后或编码源字符串/对象键的 UTF-8 字节数 |
| max_number_bytes | 1024 | 每个数字的完整原始拼写字节数 |

DecodeError 的公开字段为 kind、offset；offset 是零基原始输入字节位置，EOF 为输入字节长度。
kind 为 UnexpectedEof、UnexpectedToken、InvalidEscape、InvalidUnicode、InvalidUtf8、
InvalidNumber、DuplicateKey、TrailingData、InputLimit、DepthLimit、NodeLimit、StringLimit、
NumberLimit、InvalidLimits。与数字转换的同名标签通过 `DecodeErrorKind.NumberLimit` 区分。
转义错误指向相关反斜线，重复键指向第二个键的起始引号；DepthLimit/NodeLimit 指向当前值起始处，
StringLimit 指向使解码后长度超限的标量或转义起始处，数字/输入超限指向第一个超限字节。
无效 Limits 位置为 0，先于输入长度检查；字节入口之后先验证整个 UTF-8，再扫描 JSON。
数字 token 先受限扫描再验证语法，超长的非法数字可能先返回 NumberLimit。
详细转义错误优先级见 [错误位置契约](json-codec.md#52-错误位置与恢复边界)。

语法和限额错误不返回部分树；内存或执行预算不足仍为终止性运行时错误。
限额不等于实际总内存预算，也不保证同步调用的帧耗时；JIT/AOT 同步 helper 不主动让出。
公开用法及边界样例见 [解码 fixture](../tests/fixtures/json_decode.jk)。

### JSON 编码

显式导入 `joky/json.{type Value, type Limits, type EncodeError}`。
`json.encode(value: &Value) -> Result<String, EncodeError>` 使用默认 Limits；
`json.encode_with_limits(value: &Value, limits: Limits)` 使用指定限额。
两者均同步借用输入，输出独立拥有，成功或可恢复错误后输入树保持不变。

输出紧凑 JSON，不添加空白或 BOM；数组保留顺序，对象无键排序或输出顺序契约。
Number 直接输出已验证的原始拼写，不先转换机器数值；`1e400`、大整数、负零及指数大小写均保留。
字符串与键转义引号、反斜线和控制字符；b/f/n/r/t 使用短转义，其余控制字符使用小写 `\u00xx`。
其余 Unicode 标量直接输出 UTF-8，斜杠不转义。

EncodeError 为枚举：InvalidLimits、OutputLimit、DepthLimit、NodeLimit、StringLimit、NumberLimit，
无 offset 或 JSON 路径字段；同名标签可用 `EncodeError.NumberLimit` 等类型限定形式构造或匹配。
Limits 的硬上限和计数方式同上；编码忽略 max_input_bytes，解码忽略 max_output_bytes，
两者仍检查全部配置是否合法。每个 Value 只计一个节点，键不另计；标量根深度为零。
字符串/数字先检查源长度，输出限额在追加前按实际 UTF-8 字节检查，包含转义增长和所有标点。
限额同时违反时按遍历/追加顺序返回首先触发的错误；InvalidLimits 先于工作分配。

失败清理本次输出及索引栈；内存或执行预算不足仍为终止性运行时错误。
编码不存借用到拥有容器，也不按树深度递归；每步重新借用索引路径上的节点，最多遍历 128 层祖先。
同步接口不主动让出，JSON 上限不保证帧耗时。TCP 载荷仍需单独满足 write_message 的限额。
样例见 [编码 fixture](../tests/fixtures/json_encode.jk)与 [独立语义往返模型](../tests/fixtures/json_model.jk)。

### Struct 与类型化 JSON

`joky/json/typed` 在值 codec 上提供普通 `ToJson` / `FromJson` trait。
struct 和 enum 可以自动派生或手写映射，再调用 `typed.encode(&value)` 或 `typed.decode::<User>(&text)`。
[自动派生示例](../examples/json_derive.jk)与[手写示例](../examples/json_struct.jk)均输出 `Ada`、`37`、`/age`。

```joky
import joky/json/typed
import joky/option.{type Option}

#derive(ToJson, FromJson)
struct User { name: String, age: UInt8, nickname: Option<String> }

#derive(ToJson, FromJson)
struct Envelope<T> { value: T }
```

- JSON `#derive` 位于 struct、enum 或其 pub 修饰符之前，支持 `ToJson`、`FromJson`。可以只选择一个方向，
  也可分成多个属性或与 `Clone`、`Eq`、`Hash` 组合。重复、空列表、未知派生名均拒绝。
  用户同名 trait 或导入别名不改变派生协议；生成代码自动取得所需标准库依赖。
- 支持命名字段 struct，包括空 struct、泛型及经拥有容器间接存储的有限递归树。
  字段按声明顺序映射，默认使用原字段名。字段前的 `#json(rename: "userId")` 为编解码和错误路径指定 JSON 键。
  同一 struct 的 JSON 键必须唯一，`#json` 字段属性要求派生至少一个方向。私有字段在定义模块内处理，可跨模块使用派生实现。
  参与映射的字段类型须已有对应 trait 实现，用户自定义嵌套类型可以分别派生或手写。
- 泛型实现按字段义务推导条件约束，例如 `Map<K, V>` 的解码要求 K 满足 ObjectKey、Eq、Hash，
  V 满足 FromJson；未被字段使用的参数不额外要求 JSON trait。支持可转写到类型参数上的关联类型等式，
  无法表达或存在多个可适用约束方案时拒绝，使用手写 impl 表达该情况。
- 生成普通 ToJson/FromJson 方法，复用下面的 Context、缺失/未知字段、null、错误路径与限额规则。
  具体字段类型不满足条件时诊断指向原字段；不满足泛型约束的具体使用在调用处拒绝。
  同一方向同时派生和手写实现按重叠 trait impl 拒绝。可与有效的 `#repr(C)` 组合。
- 每个派生实现的约束推导最多 256 次义务展开、32 层依赖；派生方法及其调用产生的泛型实例
  继续计入全局生成预算。

派生 enum 使用带标签的 JSON 对象。`enum Payment { Pending, Paid(UInt64) }` 的
`Pending` 编码为 `{"type":"Pending"}`，`Paid(42)` 编码为 `{"type":"Paid","value":42}`。
`type` 必须是与变体同名的字符串，未知标签返回路径为 `/type` 的 `UnknownVariant`。
有载荷的变体要求 `value` 存在，显式 null 由载荷的 `FromJson` 处理。无载荷变体只映射 `type`，
多出的键沿用未知字段规则。泛型条件从载荷的 JSON trait 义务推导，载荷错误的路径从 `/value` 开始。

| 接口 | 行为 |
| --- | --- |
| `typed.encode<T: ToJson>(&T)` | 借用输入，返回独立拥有的 `Result<String, CodecError>` |
| `typed.decode<T: FromJson>(&String)` | 输入保留，返回独立拥有的 `Result<T, CodecError>` |
| `typed.decode_bytes<T: FromJson>(&Array<UInt8>)` | 借用字节解析，成功或失败均保留输入；结果独立拥有 |
| 以上接口的 `_with_options` 版本 | 最后一个参数为 `Options`，默认使用 `Options.default()` |

`Options` 包含 `limits: json.Limits` 和 `reject_unknown_fields: Bool`（默认 false）。
标准实现覆盖 Unit、Bool、String、Number、八种整数、Float32/Float64、Option<T>、Array<T>
和 Map<String, T>。数组保持顺序；Map 无对象顺序契约。整数沿用 Number 的整数拼写与范围规则，
不经浮点转换；Number 保留拼写；非有限浮点数拒绝编码。Float32 解码按目标精度直接舍入，溢出拒绝，可下溢为带符号零。
Float32 编码先精确拓宽到 Float64，输出可往返但不保证最短 Float32 拼写。

`ToJson.to_json(&self, &mut Context) @noescape -> Result<Value, MappingError>`
使用 `context.object()` 创建对象，`context.put_field(&mut fields, name, &value)` 编码每个字段，
最后返回 `Value.Object(fields)`。拥有字段可借用；Copy 字段先读入局部变量再借用。
`FromJson.from_json(Value, &mut Context) @noescape -> Result<Self, MappingError>`
使用 `read_object` 消费对象、`take_field::<T>` 移出并解码字段，最后 `finish_object(fields)`
处理剩余字段。默认忽略未知字段，严格模式返回 UnknownField；多个未知字段时不保证选择顺序。
重复字段在文本解析时拒绝；编码 `put_field` 也拒绝重复名称。

缺失字段通过 `FromJson.accepts_missing() -> Bool` 判断是否可用 null 补齐。
默认 false 表示 MissingField；Option<T> 返回 true，因此缺失和显式 null 均解码为 None。
补齐的 null 经过同一映射与限额检查。
派生 `FromJson` 的字段可用 `#json(default: 0)` 指定整数、布尔或字符串字面量，也可用
`#json(default: make_value)` 指定一个同步无参函数。默认值按字段类型检查，可以与 `rename` 同用。
只有键缺失时才求值，消耗一个映射节点。显式 null 仍通过字段自身的 `FromJson` 解码。
`#json(skip)` 从映射中省略字段，字段无需实现 JSON trait。派生解码时用
`#json(skip, default: make_value)` 构造字段，输入中的同名键按未知字段处理。跳过字段不能同时改名。
编码 None 输出 null；Some 透明编码，
故 Option<Unit>、嵌套 Option 等能产生 null 的类型不保证可区分所有原始状态。

错误分为 `CodecError.Syntax(DecodeError)`、`Mapping(MappingError)` 和 `Encoding(EncodeError)`。
Syntax 保留原始字节 offset，包括解析阶段的限额错误；Mapping 保存拥有的 `path: Array<PathSegment>`
和 `kind`。路径段为 Field(String) / Index(UInt64)，`error.pointer()` 生成诊断 JSON Pointer：
根为 `""`、字段/索引用 `/` 分隔，键里的 `~` 与 `/` 转为 `~0` / `~1`，例如 `/users/1/age`。
Mapping 不声称能恢复原始文本 offset。kind 包括 ExpectedNull/Boolean/Number/String/Array/Object、
MissingField、UnknownField、DuplicateField、UnknownVariant、NotInteger、OutOfRange、NonFinite、InvalidLimits、
DepthLimit、NodeLimit、StringLimit、NumberLimit、CallLimit。

Context 不可从外部构造。嵌套映射必须经过 `context.write` / `context.read::<T>`，
它们限制同时活动的映射调用为 256，且在成功和错误后恢复容器深度；字段/数组 helper 同样恢复路径。
自定义标量实现调用 `scalar()`，容器调用 `container()`（已计一个节点），字符串/数字额外调用
`string` / `number` 检查长度；`error(kind)` 快照当前路径，`options()` 返回当前配置。
不要绕过 dispatcher 直接递归 trait 方法，也不要为子值重新调用顶层 encode/decode。

映射阶段沿用 JSON 的深度、节点与单字符串/数字限额，先检查再复制载荷；对象键不单计节点。
失败过的尝试与缺失字段的默认值也消耗映射节点预算，恢复深度不会归还节点。
解析先检查完整输入（含会被忽略的字段），映射另起计数；编码先映射后由值 codec 检查完整输出。
自定义实现若直接构造 Value，最终编码仍检查结果树，但无法约束构造前的用户代码；
这些上下文规则是 trait 契约，运行时内存/指令预算仍独立生效，耗尽仍为终止性错误。

Map 实现通过 `ObjectKey` 表达字符串键，内置仅为 String 提供实现。
`to_key(&self) @noescape -> String` 返回独立拥有的完整键名，`from_key(String) -> Self` 消费键名；
自定义键须保证转换互逆且不改写拼写，解码还要求 Eq + Hash，转换后键冲突返回 DuplicateField。
这使用现有完整泛型 impl；没有引入 `Map<String, T>` 部分特化。
类型化映射沿用每次编译 4096 个泛型实例与隐藏闭包入口的合计预算，标准库内部实例也计入。
嵌套 `Map<String, Array<Option<UInt64>>>` 的同程序双向往返由三后端回归覆盖；
编译实例预算独立于 JSON 运行时深度、节点与字节限额。

### JSON over TCP 示例

[tcp_json.jk](../examples/tcp_json.jk) 将紧凑 UTF-8 JSON 放入 `write_message` 的长度前缀帧，
使用 `[kind, id, payload]` 应用信封：kind 为 `request`、`reply`、`push` 或 `error`，
id 必须能精确转换为 UInt64，payload 为任意拥有 Value。服务端先推送，再按序回复；
客户端拆分接收与发送方向，整个会话持有两个方向的所有者。运行
`cargo run -- run examples/tcp_json.jk` 输出 `push`、`error`、`reply`、`error`、`reply`。

示例将帧和编解码输入/输出同时限制为 65536 字节，深度 16、节点 4096、单字符串 32768 字节。
编码成功后才发送帧头；解码借用完整帧正文，非法 JSON/UTF-8 或不符合信封的值得到业务错误回复，
后续有效请求仍可处理。帧截断、传输长度超限、写失败或取消结束整个会话，不恢复协议前缀。
这些限额和信封属于示例，不新增标准库协议或连接重试策略。

[Godot 示例](../integrations/godot/demo/network_json.jk) 让 JSON 树、编码字符串和 socket
留在所属任务局部，State 只提供标量状态。有限批次成功写入后显式 `yield_now`，
让接收分支有机会处理推送；同步成功的写入和 codec 不保证主动让出。
真实任务时间片、背压与取消验收见 [JSON3 记录](json-codec.md#11-json3-tcp-组合与联合验收)。
