# OntoG 词汇 · 第一份审阅稿

[English](README.md) · [命名研究](../naming/README.zh-CN.md) · [O0](../foundation/README.zh-CN.md) · [O5](../distinction/README.zh-CN.md)

建议从[本体](ontology.ontog)读起。杭州是一座城市。在杭州出发、途经营波、回到杭州的行程中，同一座城市承担了两个角色。这里可以分别考察定义叫什么、实例属于什么种类、对象在关系中做什么。

| 分组 | 概念数 | 可以对照的例子 |
|---|---:|---|
| [区分与指示](distinction.ontog) | 7 | 边界保持不变，换一个指示方向 |
| [本体](ontology.ontog) | 9 | 杭州同时是出发地和目的地 |
| [同一性](identity.ontog) | 11 | 查询省会，分开两座名为 Suzhou 的城市 |
| [集合与结构](structure.ontog) | 14 | 三个位置，两个成员 |
| [表征与描述](representation.ontog) | 12 | 从三条普通记录恢复 108 个词条的共同表头 |
| [变换与计算](mechanism.ontog) | 14 | 交换取负和取绝对值的次序 |
| [协议与行为](protocol.ontog) | 13 | 何时可以重复调用，何时可以交接 |
| [逻辑与知识](logic.ontog) | 13 | 默认结论失去支持，尚不能断定它的反面 |
| [证明与核验](verification.ontog) | 15 | 分别核对成员、抽样概率和出现次数 |

每个英文词都有一个独立的 `*.concept` 定义，正文依次是中文名、英文释义和中文释义。这里提出的命名可逐项讨论。收录这些词没有增加关键字、解释器原语或标准库包。

每份文件里都能找到一对同名的 `.schema` 和 `.relation`。前者在每个角色处填入一项概念定义的名字，后者把这项概念用作相应字段的种类。例如 `classification.schema` 的第一项是 `instance.concept`，角色是 `subject`，于是 `classification.relation` 首列写成 `{instance:subject}`。

这是词汇稿内部可核对的写法。九份文件共同组成一份目录，跨文件的定义名按显式数据核对，不触发隐式导入。定义词条使用的 `name`、`description` 等表头类型由本稿的读取约定给出。

建议保留三个审阅问题。属性和特征是否值得分成两个词？变换是否必须保持输入的种类？读取器和写入器是角色、协议，还是可以兼有两种用法？示例只给出本次采用的一种解释。医院例子为假想情境，判断取决于例中给定的前提。

在本目录运行 `python3 -B check.py`，需要 Python 3.9 或更高版本。脚本只读取本稿用到的源码子集，检查名字、记录、概念引用、字段对应及模式目录，并复算部分例子。没有调用正式解释器，也没有把这些定义写成公理或给出一般性的形式证明。

在本目录运行以下命令可生成离线双语审阅页，并检查检索和源码链接。第二条命令可选，使用 Node 18+ 和模拟 DOM。

~~~sh
python3 -B view.py . OntoG-Vocabulary.html
node check-review.js . OntoG-Vocabulary.html
~~~
