# 名字与挂载 · WD1

[English](names.md) · [核心语言](core.zh-CN.md) · [库的引用](libraries.zh-CN.md) · [一致性用例](../conformance/README.zh-CN.md)

天气模板的作者写 `{province:p}{{p}-city:c}`，项目把 `province` 绑定到一张词表，部署者决定这张表存放在哪里。三件事可以分别调整。

## N1. 定义的身份

**名字空间、实例名、种类**共同确定一个定义。以全名 `geo/cn/province.vocabulary` 为例，先按最后一个斜杠分开，再按唯一的点号分开。名字空间为 `geo/cn`，实例名为 `province`，种类为 `vocabulary`。空间名前缀不产生可见性或继承关系。

- 名字空间的每一段、实例名、种类和导入别名都必须完整匹配 `[a-z0-9]+(-[a-z0-9]+)*`。名字空间至少有一段，段间用 `/` 分隔。
- 每个名字成分都禁用 `con`、`prn`、`aux`、`nul`、`com1` 至 `com9`、`lpt1` 至 `lpt9`。大写、重名及仅大小写不同的冲突均须报错，不得悄悄改变声明的大小写。
- 这些限制只管逻辑名。字段值和模板正文可用任何语言。角色名遵循 C2。

## N2. 绑定文件系统

宿主指定一个读取期间稳定的部署根目录。根目录下可放一张 `mounts.schemeta` 关系表。以下两条取自[一致性用例](../conformance/corpus/mounts.schemeta)。

~~~text
{namespace:space}｜{directory:root}

geo/cn
labels

weather
reports
~~~

省略这张表时，把 `main` 挂载到 `.`。提供时至少有一条记录。挂载路径以部署根目录为起点。单独的 `.` 指向根目录本身。其余写法用 `/` 连接非空的相对路径段。禁止内嵌 `.` 或 `..`、绝对路径、末尾斜杠、反斜杠、冒号、控制字符以及以点或空格结尾的路径段。宿主允许时，物理目录名可以包含空格和非 ASCII 字符。

一个名字空间必须恰有一个挂载根。各挂载根解析后不得相同或互相包含。目录缺失、越出部署根目录、通往挂载根的路径含符号链接、扫描遇到链接或特殊文件、挂载目录没有源文件，都须报错。递归扫描普通文件，跳过名字以点开头的条目和部署根目录自己的 `mounts.schemeta` 与 `libraries.schemeta`。其余文件必须是名为 `instance.kind` 的 UTF-8 源文件。说明和测试放在挂载范围之外。宿主必须保证加载期间读到一致的内容。

## N3. 可移植布局

普通目录只用于整理文件，不参与命名。以 `geo/cn` 挂载根为例。

| 相对路径 | 全名 |
| --- | --- |
| `regions/province.vocabulary` | `geo/cn/province.vocabulary` |
| `jiangsu-suzhou-district.vocabulary` | `geo/cn/jiangsu-suzhou-district.vocabulary` |
| `@/jiangsu/suzhou/district.vocabulary` | `geo/cn/jiangsu-suzhou-district.vocabulary` |

分发时优先用平铺文件名。为兼容分层布局，在挂载根的直接子目录 `@` 下，把后续各级目录名和实例名用连字符相接，种类不变。两个源文件对应同一全名时必须报错，所以上表末两行只能取其一。禁止按扫描次序决定取舍。

在 POSIX 下，`@/` 可指名为 `@` 的目录，斜杠分隔路径成分。POSIX 的[可移植文件名字符集](https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/V1_chap03.html)不含 `@`。这项目录约定不进入模板、导入或全名。可移植库包完全可以采用平铺文件。路径及各段的长度仍需满足目标宿主的限制。

## N4. 可见名与导入

先登记全部定义，再解析引用。在定义所属的空间里，可用 `instance.kind` 引用它。若该实例名在各种类中唯一，也可以只写 `instance`。同时有 `chords.law` 和 `chords.construction` 时，查找 `chords` 有歧义，应列出两个候选。写明种类便能分别引用。

只有挂载根可放 `imports.schemeta`。每条记录把一个本地别名绑定到一个已有定义的全名。天气库包可写成

~~~text
{name:local}｜{name:source}

province
geo/cn/province.vocabulary
~~~

右栏必须直接指向定义。别名链、通配导入、目标缺失、别名重复、遮蔽本地实例名均须报错，即使本地实例名已有歧义。两个不同别名可以指向同一定义。导入不增加记录或抽样机会。解析所得的可见名表本身也可写为 `{namespace:space}｜{name:local}｜{name:source}`。

槽只使用**模板定义所在空间**的可见名。全名写在导入关系里。槽不得解释为路径，也不搜索调用方、上级空间或全局目录。句子式首行的词表同样在此解析。共享选择遵循 C2。

## N5. 动态词表

对于 `{province:p}{{p}-city:c}{{c}-district:d}`，子表沿用父词表定义所在的空间，即使父表是导入的。从选中值的英文表述提取连续的 ASCII 字母数字串，转成小写，以 `-` 连接。将所得键接在本次级联的祖先键之后，再接选择器的后缀和 `.vocabulary`。每步直接查找定义，不经过别名。

| 依次选中的值 | 需要的子表 |
| --- | --- |
| Jiangsu | `geo/cn/jiangsu-city.vocabulary` |
| Jiangsu, Suzhou | `geo/cn/jiangsu-suzhou-district.vocabulary` |
| Anhui, Suzhou | `geo/cn/anhui-suzhou-district.vocabulary` |

祖先来自当前级联。直接从城市词表起步就另起一条链，不从文件名反推祖先。加载时检查引用的各组子表。派生键为空、子表缺失或不同父值指向同一子表，均须报错。同一父表中完全相同的重复行保留各自的抽样机会，共用子表。不得回退到译名、较短的名字或调用方的同名表。生成只沿抽到的分支展开。反查使用相同的绑定。

## N6. 解释与加载

对 `parts`、`choices`、`links` 和 `predicates` 逐一在定义所在的空间选择本地同名 `.schemeta` 表，或用该名字显式导入的同类表。缺省时使用宿主[解释规则](../profile/)中的对应表。每次整表替换。定律所用的谓词名在定律所属的空间中解析。给谓词换别名不改变它的运算。

在一致性用例中，`proof/chords.law` 读作序列。同一空间中的 `problem` 指向 `geometry/chords.law`，其中的记录读作约束。即使两份源文件逐字相同，两种读法也各自成立。

开始服务前须检查挂载、可选的[版本锁定](libraries.zh-CN.md)、定义、导入、解释方案及静态引用。解析名字不消耗随机数。重新加载失败时必须保留已发布的部署。
