# OntoG 的命名与单复数

[English](README.md) · [名字与挂载](../../spec/names.zh-CN.md) · [绑定与选择](../../spec/core.zh-CN.md) · [S0](../../lsp/README.zh-CN.md)

**研究提案 · 2026-12-31。** 依据 S0 提交 `0aba938` 和 `mountain/ontog@de8df9a` 的参考快照。保留 WD1 与 S0 的原有行为，不增加语法。

## 一、先分清三件事

“杭州”是一座城市，“城市”是一个概念，“浙江的城市”可以指一个集合。再往前一步，“浙江有哪些城市”可以由省市关系回答。要描述这张关系有哪些列、按什么规则读取，又要用到一份 schema。

同一对象可以在另一张关系里充当个体。例如 `source.schema` 描述源码结构，在描述目录中，它又是可以指名的一项。给一个名字选单数还是复数，要看它在这里指什么。

1. **定义叫什么。** `namespace/instance.kind` 中的 `instance` 是定义在该种类下的名字。它既可以指一座城市，也可以指一部词典或整张关系。可数的种类名通常用单数。已有的 `facts`、`alternatives` 等读取规则保留原名。
2. **此处在读什么。** 表头里的 `{city:c}` 声明一列。WD1 生成模板里的左项查可见定义。句式表头查词典，匹配后绑定 ID。程序输出模板还可以从已选记录或求解器取值。改名之前先分清上下文。
3. **这个值在这里做什么。** 角色宜写用途，如 `origin`、`destination`、`low`、`high`。短小级联里用 `p`、`c` 很自然。另一个规则一旦按这个角色取值，角色名就是接口的一部分。

| 所指 | 定义名 | 字段或模板写法 | 含义 |
| --- | --- | --- | --- |
| 个体 | `hangzhou.city` | `{city:id}` | 一座城市。跨语言使用稳定 ID。 |
| 概念 | `city.concept` | `{name:zh}` | “城市”这个概念的中文名称。试验配置把它读成事实。 |
| 概念的词表 | `city.vocabulary` | `{city.vocabulary:destination}` | 一次抽取一个出现位置，重复行仍有各自的机会。 |
| 集合的外延 | `cities.relation` | `{city:member}` | 整体用复数，每行的一个成员用单数。 |
| 关系 | `province-city.relation` | `{province:p}｜{city:c}` | 用两个论元命名。若两端同类，就用角色区分方向。 |
| 描述 | `source.schema` | `{relation:steps}` | 一份描述可以引用许多步骤组成的一张表。 |
| 描述目录 | `schemata.relation` | `{operation:use}｜{relation:schema}` | 每种用途指向一份描述。 |
| 对目录的描述 | `schemata.schema` | `{file:source}｜{text:pattern}` | 目录里可以有许多项，描述目录的这一份 schema 仍用单数。 |

**单复数不参与求值。** `{relation:cities}` 可以保存一张城市表的名字。把生成模板的角色写成 `{city:cities}`，也不会自动取出全部城市。一个集合即使暂时为空，名字仍可用复数。若从用途命名，一张列表也可以叫 `itinerary`。不按英文词尾做单复数转换、名称解析或隐式导入。

集合的成员按什么判同，重复出现是否保留，由读取规则决定。描述一个地方的人文文章仍然可以叫 `hangzhou.article`。提案中的 `.schema` 专用于描述结构或解释方式。

## 二、省市：一座城市、一个概念与一次选择

[省市样例](examples/places.ontog)分别写出杭州、城市这个概念、城市词表、城市 ID 的一元关系，以及省市二元关系。样例在本地将 `concept` 声明为事实读取。给概念命名还不足以自动判定某物是否属于这个概念。

~~~text
抵达{city.vocabulary:destination}。
Arriving in {city.vocabulary:destination}.
~~~

同一名字空间里若同时有 `city.concept` 和 `city.vocabulary`，按 N4，短名 `city` 有歧义。目录查询能指出歧义，当前双语编译器只报 `Unknown class city`。编辑器可以列出两个候选。此时宜写明种类，或引入唯一的局部别名。把词表改成 `cities.vocabulary` 只会把冲突移到 `cities.relation` 那里。

- **重复记录。** 词表含杭州、杭州、宁波。改用复数名字并同步更新引用后，中英联合反查杭州仍有两条路径，概率质量为 2/3。往 `cities.relation` 追加同一 ID，读取器返回三条事实、两个不同 ID，随机抽取次数为零。试验配置没有为 `set` 指定读取规则，直接改名为 `cities.set` 会被拒绝。
- **同名个体。** 对 L1 原始省市数据用 Rust 独立投影，九个城市 ID 得到九次英文名出现，按拼写去重只剩八项。苏州与宿州的英文都是 Suzhou。按 `jiangsu-suzhou` 和 `anhui-suzhou` 两个 ID 判同，才能保留两座城市。
- **局部角色。** 下面两种写法在 256 个种子下得到相同的双语文本、选择树和抽样后的随机数状态。姑苏、吴中、埇桥的中英联合反查概率分别保持 1/4、1/4、1/2。把江苏的中文和安徽的英文拼在一起，匹配概率为零。保留 `-city` 和 `-district`，它们参与 N5 的动态选表。

~~~text
{province:p}{{p}-city:c}{{c}-district:d}
{province:region}{{region}-city:city}{{city}-district:district}
~~~

还有一个容易忽略的情形。若 `province` 和 `region` 是同一词表的别名，`{province:p}与{region:p}` 共享一次选择，生成“江苏与安徽”的概率为零。中英文同时把第二项改成 `{region:other}` 后，概率变为 1/4。**共享的是同一定义在同一模板单元中的同一角色。**

## 三、天气简报：局部变量何时变成接口

`observations.forecast` 有四条记录。先等概率选城市，再在该城市的记录中选一个位置。杭州有两条相同的阵雨记录和一条晴天记录，南京有一条多云记录。因此杭州阵雨的概率是 1/3。已知杭州后，阵雨的条件概率是 2/3。这两个数来自路径求和。

| 临时副本中的改动 | 实测结果 |
| --- | --- |
| 同步把 `observations.forecast` 及入口引用改为 `observation.forecast` | 无条件和已知杭州各 256 个种子。标题、双语正文、轨迹和随机数状态全部相同。为了表示一批观测，仍建议用复数。 |
| 把表头和输入匹配的 `{city:c}` 改成 `{city:city}` | 读取失败，报 `unknown role c`。宿主的 `by-city` 仍按原来的角色选列。 |
| 同步更新本地 `by-city` | 512 次配对运行重新得到相同结果。 |
| 标题与中英文共用 `{(weather.ontog):w}` | 只调用一次。读标题不求解温差，两种正文共用一次 `change.law` 求解。 |
| 英文单独换一个调用角色 | 变成两次独立调用。 |

~~~text
{name:place}今日{word:weather}，最低气温{n:low}℃，最高气温{n:high}℃。
昼夜温差{n:span}℃，早晚出行可备一件薄外套。
~~~

这里的地名、天气和高低温来自已选记录。`{n:span}` 通过规则求得。三个数都属于 `n`，分别以用途命名。角色区分的是它们在句中承担的任务。

## 四、S0：目录、目录中的一项、目录的描述

[自描述样例](examples/registry.ontog)给出试验配置的开头。测试再接上 S0 的读取和还原定义。

~~~text
schemata.relation {
    {operation:use}｜{relation:schema}

    read
    source.schema

    render
    presentation.schema
}
~~~

原配置写作 `{name:schema}`。保持右侧的角色不变，把左侧换成 `relation`，启动器仍按原角色装入。S0 会把 `name` 列当作字面数据，把 `relation` 列标为引用。静态识别的关系引用由六处增至八处，新增的恰好是上面两项。还原后重新装入，解析结果相同。仅把右侧改成复数 `schemata`，启动器就找不到原来的列。其他普通名称列仍按字面处理。

这里值得保留两个独立的定义。WD1 的自举种子按来源查表头，S0 的目录按用途查描述。实验中的 `schemata.schema` 能用自身记录复原表头，两个全名均可解析，裸名 `schemata` 则有歧义。S0 仍从用途目录启动。下节另用 WD1 读取器实测自举入口的迁移。

## 五、怎样迁移 schemeta

建议种类用单数 `schema`，收录多份描述的集合用 `schemata`。保留历史 WD1 原文，以显式选择的新配置版本迁移。部署清单未来是否应改用普通关系，可以单独讨论。这次预演只改拼写及其依赖。

| 原名 | 建议名 | 配套改动 |
| --- | --- | --- |
| `schemeta.schemeta` | `schemata.schema` | 同步修改内嵌种子、自指记录和重建目录。 |
| `choices.schemeta`、`parts.schemeta` 等 | `choices.schema`、`parts.schema` 等 | 同步修改解释规则查找及种类到事实的映射。 |
| `mounts.schemeta`、`imports.schemeta`、`libraries.schemeta` | 保持主名，后缀改为 `.schema` | 发现入口、导入目标和库锁一起迁移。 |
| `{schemeta:plan}` | 候选 `{schema:plan}` | 先查明使用该字段的规则以及现有类型的含义。 |
| `schemata.relation` | 原样保留 | 继续作为 S0 的用途目录。 |

**清点。** 引擎快照共 137 份模块。其中 56 份在注释和复合词以外含有旧拼写，包含 120 个旧种类声明、23 个字段类型、10 个独立字段值和三处点号后缀。另有 56 份独立清单，包括 33 份导入、17 份挂载和六份锁文件。部分属于历史样例。L1 的 `{schema:columns}` 已经用 `shared`、`same` 等值描述列的匹配方式。应先区分列策略和描述引用，再考虑类型名合并。

**预演。** 在临时副本内重建新旧两个 WD1 读取器。24 个成功用例的标准输出逐字节相同，24 个拒绝用例保持原有诊断类别。迁移涉及六份配置和含锁在内的七份部署文件。沿用 WD1 摘要算法，五个名字空间里 `geometry`、`proof`、`weather` 需要更新锁，`geo/cn`、`math` 保持不变。旧锁、六种旧版或混用清单，以及跨目录逻辑重名均被拒绝。恰好取名 `schemeta` 的局部别名、正文和注释保留原文，别名指向的目标得到更新。

**正式迁移的条件。** 由宿主显式选择版本。先按挂载和模块依赖闭包建立新旧完整名称的对应，检查重名、新歧义、缺失引用与版本混用。尤其不能把旧锁误判为没有锁。另建候选目录，复核所有引用和自举过程，根据可信基线更新受影响的锁，再对照新旧结果。所有使用者通过后，整套切换目录与解释配置，保留旧目录、旧锁和旧读取器供回退。本次脚本只处理固定 WD1 测试布局，未迁移正式模块加载器、流程验证程序、L1、历史归档和标准库。

## 复现

[Rust 对照结果](results/probes.txt) · [清点结果](results/inventory.json) · [WD1 预演](results/rehearsal.json)

离线包中运行 `sh verify.sh`，可重建读取器并逐项核对三份报告。也可按[英文版](README.md#reproduce)在匹配版本的源码目录中执行。清点脚本以文本为线索，无法代替名字解析。预演脚本处理固定样例和临时 Rust 适配器，不宜直接用来转换用户项目。
