# 17　用匿名函数组织 HXS 绘图库

一份图稿用圆标出两个位置，另一份图稿要把同样的圆放在散点和图例里。两份图稿共用一个 `symbols.hxs`，改圆的外观只改这一份文件。库作者用 HXS 写函数，使用者只需要图稿、库文件和编译器。

[第 16 篇](16-data-graphics.md)确定了散点和图例接收的组值。这里选择用匿名函数构造组值，再通过文件的返回值共享函数。CLI、Rust 和 WASM 已通过[跨宿主验收](../maintenance/hxs-libraries.md#p3-到-p5-实测)。现行语法见[静态导入](../spec/programs.md#静态导入)，库文件的交付方式见[第 18 篇设计稿](18-standard-library.md#文件和交付)。

## 先试文件返回值

一个文件可以返回一个函数。下面的文件只有一条表达式，末尾没有分号。

```hxs
c => group([circle([0,0],3,fill=@c)])
```

另一个文件可以返回一组函数。这里的记录沿用[按字段取值](../spec/data.md#按字段取值)的键值对数组。最后一行选出对外提供的两个字段。`@radius` 和 `@make` 留在定义处。

```hxs
3 as @radius;
(c => circle([0,0],@radius,fill=@c)) as @make;
(c => group([@make(@c)])) as @dot;
(c => group([circle([0,0],@radius,stroke=@c,width=1)])) as @ring;
[["dot",@dot],["ring",@ring]]
```

把第二份文件保存为 `symbols.hxs`。同目录的图稿可以直接导入这份文件。

```text
import("./symbols.hxs") as @symbols;
@symbols:ring as @outline;
draw @symbols:dot("accent") | with(at=[10,10]);
draw @outline("warm") | with(at=[30,10]);
```

`@symbols:dot("accent")` 先取字段，再把颜色传给函数。需要短名时用已有的 `as` 绑定。两个库都有 `dot` 时，分别写 `@a:dot` 和 `@b:dot`。库也可以先接收颜色和半径，再返回捕获这两个值的函数记录，见[双实例实验](../maintenance/hxs-libraries.md#双实例与散点图例)。

这里没有专门的模块类型。函数、记录、数字、选项和图元都沿用原有值。记录的字段名也沿用原有规则。重复字段会取第一项，缺字段会得到 `null`。因此不能承诺导入时能检查所有公开名字。若需要检查官方库的字段唯一性，先在该库的测试中检查。随意把成对的数组当作导出表会误判普通数据。

## 三种语言怎样组织库

| 原始材料 | 实际写法 | 对 HXS 的影响 |
| --- | --- | --- |
| [Nix 的函数](https://nix.dev/tutorials/nix-language.html)与 [import](https://nix.dev/manual/nix/2.28/language/builtins.html#builtins-import) | 函数本身匿名。导入文件独立求值，调用方局部名字不会进入文件。需要的值可通过函数参数传入 | 分开考虑文件求值与函数调用。相同的库值可接收两套参数 |
| [Nixpkgs 的库入口](https://github.com/NixOS/nixpkgs/blob/master/lib/default.nix) | `lists` 和 `strings` 分别由 `callLibs` 加载，库入口再组织各组接口 | 一个入口可以组合多个文件。首轮只试无环依赖，暂不采用可递归扩展的库 |
| Dhall 的 [List/map.dhall](https://github.com/dhall-lang/dhall-lang/blob/master/Prelude/List/map.dhall) 与 [List/package.dhall](https://github.com/dhall-lang/dhall-lang/blob/master/Prelude/List/package.dhall) | 前者用多层匿名函数定义 `map`，文件最后返回它。后者在记录的 `map` 字段中引用该文件 | 单函数文件和入口记录可以并存。类型参数和内容校验机制不随例子引入 |
| [Jsonnet 规范](https://jsonnet.org/ref/spec.html)与[函数简写](https://jsonnet.org/ref/language.html) | 有具名函数简写，底层可化为函数值。导入文件隔离检查，按文件名缓存，支持惰性加载 | 借用一次求值期间文件内容稳定的约定。首轮静态检查所有依赖，不照搬惰性递归导入 |
| Grafonnet [v13.0.0 入口](https://github.com/grafana/grafonnet/blob/main/gen/grafonnet-v13.0.0/main.libsonnet) | 生成的入口对象把 `panel`、`dashboard` 等字段分别指向其他文件 | 可用字段把不同领域的组件分开。这个例子构造仪表板配置，不能据此推断 HXS 的图形布局成本 |

这几份材料分别回答函数如何取名、文件返回什么、库入口怎样编排。匿名函数已有名字绑定、词法捕获和调用规则。首轮保留 `=>`、`as`、块的末表达式和字段访问，不加 `fn`、`return`、`export` 或选择性导入语句。用户函数目前按位置传参。先试用记录传递可选外观，再决定是否需要给 HelixExpr 增加通用参数机制。

## 文件边界的选择

| 方案 | 能做什么 | 需要承担的工作 |
| --- | --- | --- |
| 宿主求值后注入 `Var::Value` | 现有 Rust 调用方即可传函数或记录 | 每个宿主要自行组织依赖，单独交付的图稿没有说明从哪里取得变量 |
| 按位置包含源码 | 将一张大图拆成几段 | 同名绑定、重复绘制和行列映射都依赖拼接位置 |
| 静态导入文件结果 | 两份图稿共享组件，库内变量彼此隔离 | 宿主提供文件，HelixExpr 遍历依赖，HXS 管理图稿诊断和工作量 |

以第一种作对照，采用第三种。两份图稿都能直接调用返回值，暂缓源码包含。另一个独立需求是把已经画好的整张图放在另一页，需要先决定纸张、裁切、锚点和来源的归属，不能用导入时自动执行绘制来代替。

### 静态导入规则

[导入声明](../spec/programs.md#静态导入)写在文件开头，路径在执行前就能确定。这样可以先检查所有依赖和入口，再初始化库。如果把 `import` 注册成普通函数，未选中的分支就可能隐藏缺失文件，前面的表达式也可能在发现闭环之前已经执行。

库用末表达式选择对外提供的值。把所有绑定都导出会使辅助函数也成为接口。库内只构造图元，由入口决定画几次、放在哪里。表格和列通过参数传入，同一个函数可以在两份图稿中读取不同的数据。

### 文件由谁提供

[命令行](../spec/output.md#命令行-hxs)从入口目录读取文件，[Rust 与 WASM](../INTEGRATIONS.md#多文件图稿)可以使用虚拟文件。三者都先把相对路径解析成项目内的文件名，再按文件身份复用结果。这样两个别名引用同一份库时只初始化一次，下一次编译仍能读到修改后的源码。

### 求值、来源和用量

现有 [HelixLang 求值入口](../../src/syntax/parse/eval.rs)将图元构造交给调用时的宿主。HelixExpr 的拥有型函数值保存定义程序和捕获值。传递函数时保持原值，不能先转成显示文本或 JSON。浏览器传源码集合，在 WASM 内部完成求值。Rust 与渲染器之间仍只传入已展开的图元。

库内调用失败时，首个位置应是产生错误的文件和行列，再列实际调用位置。加载失败应列导入链。两条链可能不同，例如入口经聚合库取得 `dot` 后直接调用它。绘图来源仍记录实际消费图元的 `draw`。已经丢失字段来源的普通记录只能报告消费位置和子项，不能从值反推定义行。

每次编译分别记录读取的文件数、源码总字节、依赖深度、求值工作量和图元展开量。缓存命中跳过文件求值，函数调用、参数和图元仍按原规则计量。单次 `execute` 的限制不能证明整个依赖图有相同的上限。[联合预算实验](../maintenance/hxs-libraries.md#p2-联合预算复现)复现了分开求值时额度重置的问题。多文件编译用 HelixExpr 0.1.6 的 `WorkBudget` 让库和入口共享额度。文件读取和库搜索仍由宿主负责。

## 收尾判据

[双实例与散点图例](../maintenance/hxs-libraries.md#双实例与散点图例)核对了半径变化和单文件对照。[依赖与错误矩阵](../maintenance/hxs-libraries.md#依赖与错误矩阵)覆盖同名库、共享依赖、闭环和超限程序。这些实验确认两份图稿能共享同一份源码。哪些函数适合随项目提供，留给[标准绘图库的接口取舍](18-standard-library.md#接口取舍)。
