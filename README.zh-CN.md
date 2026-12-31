# OntoG 语言规范

[English](README.md) · [引擎与示例](https://github.com/mountain/ontog) · [标准库](https://github.com/mountain/ontog-stdlib) · [MIT](LICENSE)

**第一版工作草案 · 2026-12-30。** 英文为主，中文版采用相同的段号。草案开放讨论。已发布引擎与工作草案的功能范围有所不同。

一份 OntoG 源文件描述一个关系。首个有效行描述一条记录，文件种类决定怎样组合各条记录。[这篇天气简报](conformance/corpus/reports/today.article)的两段文字共用一座城市，中英文也共用同一次选择。

~~~text
{template:zh}｜{template:en}

{{p}-city:c}今日天气
Today's weather in {{p}-city:c}

{province:p}省{{p}-city:c}有雨。
Rain in {{p}-city:c}, {province:p}.
~~~

沿[导入关系](conformance/corpus/reports/imports.schemeta)可以从 `province` 找到[省份词表](conformance/corpus/labels/regions/province.vocabulary)。如果抽到江苏，下一步便从[江苏城市表](conformance/corpus/labels/jiangsu-city.vocabulary)抽取城市。在同一挂载范围内移动词表，保留文件名，模板和导入关系就都不用改。若移动挂载根目录，更新[挂载记录](conformance/corpus/mounts.schemeta)即可。

## 阅读草案

| 章节 | 内容 |
| --- | --- |
| [C1–C8 · 核心语言](spec/core.zh-CN.md) | 记录、注释、共享角色、动态选表、组合、抽样、重放和可选求解能力 |
| [N1–N6 · 名字与挂载](spec/names.zh-CN.md) | 逻辑身份、物理布局、导入、名字解析和解释规则 |
| [L1–L5 · 库的引用](spec/libraries.zh-CN.md) | 库包复用、安装、依赖绑定和可选的版本锁定 |
| [初始解释规则](profile/) | 用于解释示例的六份关系文件 |
| [一致性用例](conformance/README.zh-CN.md) | 48 项正反用例、源文件及适配器约定 |

## 讨论中的设计札记

以下札记探讨 WD1 之外的问题，不增加一致性要求。

1. [0001 · 执行](docs/0001-execution.zh-CN.md)讨论用同一份模板生成和解析表征时，选择、求值与副作用如何配合。
2. [0002 · 贯穿多种形式的同一性](docs/0002-identity-across-forms.zh-CN.md)追问程序凭什么能跨越内存、文件和流认出同一个对象。
3. [0003 · 存储、访问与计算](docs/0003-storage-access-and-computation.zh-CN.md)讨论协议在什么条件下允许搬运字节、把计算送到数据所在处，或凭已核验的摘要直接作答。

[可运行的示例](research/cells/README.zh-CN.md)把 0003 用于元胞自动机、两格温度和编辑缓冲区。

## 检查示例

~~~sh
python3 conformance/check.py
~~~

这条命令核对五份基准摘要并准备各项用例。测试具体实现请参阅[适配器说明](conformance/README.zh-CN.md)。实现宜列明支持哪些可选能力。示例仅为测试数据，是否收入标准库另行审议。

[S0 · 源码关系与编辑器研究](lsp/README.zh-CN.md)（非规范性）

[命名、单复数与 schema 迁移预演](research/naming/README.zh-CN.md)（非规范性）

[R0 · 结构与集合的双向读写](research/r0/README.zh-CN.md)（非规范性研究）

[F0 · 区分、指示与等式核验](research/form/README.zh-CN.md)（非规范性研究）

[P0 · 观察、函数与协议的证明义务](research/protocol/README.zh-CN.md)（非规范性研究）

[O0 · 区分、指示与对象](research/foundation/README.zh-CN.md)（非规范性研究）

[O1 · 区分充分，就能认出同一个对象吗？](research/identity/README.zh-CN.md)（非规范性研究）

[O2 · 从变化过程辨认同一实体](research/continuity/README.zh-CN.md)（非规范性研究）

[O3 · 变换的同一性与上下文中的替换](research/transformation/README.zh-CN.md)（非规范性研究）

[O4 · 协议的同一性与组合](research/protocol-identity/README.zh-CN.md)（非规范性研究）

[O5 · 最少要观察什么？](research/distinction/README.zh-CN.md)（非规范性研究）

[词汇草案 · 九组概念及其用例](research/vocabulary/README.zh-CN.md)（非规范性研究）
