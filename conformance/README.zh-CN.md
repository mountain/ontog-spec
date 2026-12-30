# WD1 一致性用例

[English](README.md) · [核心语言](../spec/core.zh-CN.md) · [名字与挂载](../spec/names.zh-CN.md) · [库引用](../spec/libraries.zh-CN.md)

[cases.json](cases.json) 共收录 44 项用例，预期成功 23 项，预期拒绝 21 项。用例选取了 WD1 的部分规则，也涉及反向查询和整数约束两项可选能力。全部通过只能说明实现符合这些用例的预期。测试未覆盖所有语言规则，也不测量随机抽样的频率。

| 编号 | 验证内容 |
| --- | --- |
| N01–N06 | 名称解析、歧义、作用域与标识投影 |
| N07–N12 | 路径概率、重复记录、同名异地、别名与共享绑定 |
| N13–N20 | 字面量井号、顺序展开、导入的谓词与约束求解结果 |
| N21–N22 | 迁移挂载目录、把平铺文件改为等价的分层布局 |
| N23–N34 | 无效定义、导入、挂载、依赖与循环 |
| N35–N36 | 局部连接方式、同一绑定指向不同实体 |
| L01–L08 | 库锁定、迁移、内容或导入变化、无效锁定记录 |

## 运行检查

在仓库根目录执行下列命令。需要 Python 3.7 或更高版本，只用标准库。

~~~sh
python3 conformance/check.py
python3 conformance/check.py --adapter /path/to/adapter
~~~

第一条命令核对 [libraries.schemeta](libraries.schemeta) 中的五个基准摘要，并准备所有用例，不调用引擎。第二条命令还会运行你提供的适配器。也可以用 `--adapter python3 my_adapter.py` 这样的命令前缀。检查遇到首个失败即停止。

每项用例开始时，[check.py](check.py) 先将 [corpus](corpus/) 复制到独立的临时目录。若 `pin` 为真，加入 `libraries.schemeta`。随后依次执行 `move`、`remove`、`write`，路径均相对于副本根目录。检查程序将环境变量 `ONTOG_ROOT` 设为副本根目录的绝对路径，保持工作目录不变，并将用例的 `argv` 逐项追加到适配器命令之后，不经过 shell 解析。每次调用限时 180 秒。

## 适配器约定

使用 [WD1 解释规则](../profile/)，从 `ONTOG_ROOT` 加载部署。以下命令和输出约定仅用于这套测试。

| 参数 | 预期行为 |
| --- | --- |
| `list` | 加载并校验整个部署，包括导入和已有的库锁定记录。 |
| `where SPACE NAME` | 首行输出定义的全名。 |
| `run SPACE NAME [SEED [KEY=VALUE ...]]` | 按给定的数值绑定解释定义。 |
| `reverse SPACE NAME FORM TEXT` | 匹配指定表征（如 `zh`）的完整文本。首行输出路径数与概率总和，随后按用例要求输出路径细节。 |

如有随机种子，应接受十进制参数。WD1 允许实现自行选择随机数生成器，不要求相同种子跨实现产生相同序列。这里的 `42` 只用于结果确定的约束题。N07 中，杭州在[三条记录](corpus/labels/weighted.vocabulary)里出现两次，因此应得到 `2 paths, mass 2/3`。

输出使用 UTF-8。成功时退出码为零。检查程序统一换行符，去掉标准输出末尾的换行，再逐项检查所有给出的条件。`exact` 比较全文，`first` 比较首行，`contains` 要求列出的每个子串都出现。N17 成功返回 `Conflict`。N36 返回 `0 paths, mass 0` 也算成功。

对于 `reject`，退出码须为正数，标准错误须含指定片段，区分大小写。适配器可以将引擎原有的诊断转换成这些片段。例如 N18 的已知量不足，诊断中须含 `underdetermined`。
