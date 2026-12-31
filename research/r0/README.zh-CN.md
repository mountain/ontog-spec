# R0 · 一种关系，两个读写方向

[English](README.md) · [读写方案](profile/io.ontog) · [分词规则](profile/lexical.ontog) · [Rust 接口](src/lib.rs) · [测试](tests/roundtrip.rs) · [测量记录](results/bench.txt)

非规范性研究，2026-12-31。基于[命名提案](../naming/README.zh-CN.md) `a91025b`、[S0](../../lsp/README.zh-CN.md) `0aba938` 和引擎 `mountain/ontog@de8df9a` 的快照。在规范仓库中单设 Rust 研究程序，不改变 WD1 和已有引擎，不增加标点、导入写法或文件后缀规则。`io.schema` 在本实验中沿用单数命名。

## 一条天气记录怎样读写

取杭州的一次观测。下面摘出[关系表](profile/io.ontog)中描述它的字段，以及四种表征各自的模板。

~~~text
{text:place}｜{text:outlook}｜{integer:low}｜{integer:high}

{csv:place},{csv:outlook},{csv:low},{csv:high}
{utf8le:place}{utf8le:outlook}{i16le:low}{i16le:high}
{city-zh:place}今日{sky-zh:outlook}，最低气温{decimal:low}℃，最高气温{decimal:high}℃，昼夜温差{decimal:span}℃。
{sky-en:outlook} in {city-en:place} today, with a low of {decimal:low}°C and a high of {decimal:high}°C. The temperature range is {decimal:span}°C.
~~~

`low` 始终指同一个角色。结构里写 `integer`，中文里用 `decimal`，二进制里用 `i16le`。不同表征可以改变字段顺序。`span` 由 `high − low` 确定。写出简报时才求差，读回简报时核对差。如果先遇到温差，等两个操作数都已绑定再核对。

| `io.schema` 中的角色 | 这次选用的关系 | 决定什么 |
| --- | --- | --- |
| `reader` | `forms.relation` | 匹配字面量、解码字段、核对重复角色 |
| `writer` | `forms.relation` | 取得绑定值、编码字段、写出字面量 |
| `structure` | `structures.relation` | 一种记录有哪些字段，各自是什么类型 |
| `collection` | `collections.relation` | 只有一条、有序可重复、按键唯一。抽样方式另列 |
| `labels` | `labels.relation` | 哪一列给出标识，哪一列给出可逆的显示名 |
| `laws` | `laws.relation` | 哪两个角色通过哪种运算确定第三个角色 |

前两个角色指向同一张表，共享一份编译结果。也可以选不同的表，例如只允许导出某种格式。双向保证仅适用于两个方向都支持且定义相容的表征。启动时由 S0 读取可信的规则。作为数据读入的源码无法替换规则，不加载导入项，不验证或运行其中的程序。

另一个测试在规则中增加 `station` 结构和 `stations` 集合。`North [9]` 对应一个字节的编号和一个带长度的站名。编号按整数判等，再出现 `+09` 就违反唯一性。只需新增关系记录，解释器不认识气象站也可以完成读写。

## 无损有两个含义

设 `read(f,b) = (x,w)`。`x` 保存对象的有序记录、重复出现的位置和各个字段的值。`w` 保留不同于规范形式的拼写和记录边界。

1. **对象往返**满足 `value(read(f,write(f,x))) = x`。先独立构造对象，再写出和读回。在目标格式能表达的范围内，对象值不变。
2. **字节往返**满足 `write(f,x,w) = b`。未改动的对象按原方案写回，连引号和行尾都要一致。
3. 丢弃 `w` 后只能要求 `write(f,x) = canonical(f,b)`。转换到另一种表征时，新的格式未必携带旧格式的拼写。

[拼写样本](examples/variants.csv)的第一行用 CRLF，末行没有换行。`"+014"` 和 `0023` 对应 14 和 23。把最低温改为 15，写回时只让旧的最低温写法和依赖它的温差失效，`0023` 仍可保留。原始 57 字节经规范化成为 43 字节。只带着二进制里的数值返回 CSV，无法推知原来的引号和前导零。要保留原貌，就要留下带拼写的记录。同样，两条相同的简报也无法说明抽中了哪个位置，需要另存选择路径。

## 怎样检验

- **省市**。九个城市标识有八种英文写法。`jiangsu-suzhou` 和 `anhui-suzhou` 在 CSV、带表头的 WD1 简单词表和二进制之间都保持独立。原 WD1 读取器逐一核对了 36 个字段。列表保留重复项，唯一索引拒绝重复键。用重名标签反向确定单一标识的词典在编译时就被拒绝。
- **天气**。四条观测里有两次相同的阵雨。四种集合表征逐对转换。原引擎的中英文两段式简报另用单条观测验证。温差错误、重复角色不一致、长度字段截断和整数越界都有反例。写二进制时不查城市名字，遇到词典之外的城市，直到要求输出相应文字才会失败。
- **源码**。对象是由 `(part, spelling)` 组成的 S0 物理片段序列。位置由前面各段的字节数累加得出。归档每条写作 `{utf8le:part}{bytesle:spelling}`。独立 S0 进程给出类别、偏移与原始拼写作对照。删除临时输入及 S0 导出后，另起进程仅凭归档恢复文件，重新编码也要逐字节相同。伪造类别或切分会被拒绝。完整且未编辑的同方案转换已经逐片段见证了边界。编辑过的对象、异格式转入和截断的前缀仍要复扫。例如截掉 `#` 后的空格可能让它失去注释身份。
- **覆盖范围**。[203 项](results/roundtrip.tsv)均通过两种往返。包括 137 份引擎模块、1 份 S0 规则、15 个固定样本、46 个生成样本、2 份命名研究源码及 2 份 R0 规则，覆盖错误、未完成、非 UTF-8、BOM 和混合行尾。[审计](results/audit.txt)逐一核对了 2,193,238 字节中的 804,433 个片段。归档共 12,087,761 字节，约为原文的 5.51 倍。这种逐段保存证据的写法没有压缩，也没有构建 S0 的上层编辑器索引。

## 按需执行与抽样

`Schema::visit` 借用输入字节，逐条交给调用方，返回已经消费的字节数。第二条损坏也不妨碍只取第一条。这不保证未读后缀合法，也无法提前断言全表没有重复键。`read` 保存全部记录。`convert` 逐条把读取结果交给写出端，保留输入、输出、一条工作记录以及必要的键索引。命令行会先读入整个文件。一个很长的字段仍要扫完。这里实测的是内存中按需解析，尚未实现从网络分块读取。

读、写、转换都不消耗随机数。`sample` 接收合格记录和调用方的随机函数，返回**出现位置**。分组抽样按首次出现的顺序排列不同的键，等概率选一组，再在组内等概率选一个位置。即使只有一个位置也保留这次抽取。杭州两条阵雨在全部记录中的合计概率为 `1/2 × 2/3 = 1/3`，给定杭州后为 `2/3`。这一步需要现有候选记录、键向量和分组信息，不枚举组合，写出失败也不重抽。

[原引擎对照程序](tools/choice-check.rs)分六组，每组 1,024 个种子。WD1 重复词项与省市区级联逐层核对选择。天气覆盖全体、指定杭州、指定阵雨和指定南京，核对 `Schema::sample` 和两种简报的读写。[6,144 组](results/choices.txt)输出、选择路径、最终随机数状态的 624 个字以及游标全部相同。另有 8,192 次对原版中英文简报的精确回读。两个实现使用相同的随机数算法。

## 时间和内存

Linux x86-64，Xeon Platinum 8573C，固定 CPU 1，Rust 1.89.0 release。[九轮原始记录](results/bench.json)和[较早的五轮记录](results/bench-repeat5.json)均保留。每项分别启动九个进程，每进程预热一次，计时到 127 次或累计 0.5 ms 为止。先取进程内中位数，再取进程间中位数。内存取各进程第一次持有结果时的最高 VmHWM，包含输入和准备工作。计时排除文件读取、建表、最终析构和操作以外的结果核对。写出端本身所需的检查计入时间。另用 27 个冷启动进程测得 schema 构建中位数 0.282 ms，进程峰值 1.51 MiB。

| 内存中的输入 | 读取首条 | 逐条遍历 | 保存全部对象 | 原格式读写 | 峰值 MiB，遍历 / 保存 / 读写 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 9 条省市 | 0.37 µs | 2.40 µs | 2.63 µs | 3.64 µs | 1.50 / 1.50 / 1.52 |
| 900 条省市 | 0.37 µs | 235 µs | 332 µs | 373 µs | 1.54 / 1.64 / 1.54 |
| 90,000 条省市 | 0.37 µs | 28.40 ms | 37.55 ms | 41.97 ms | 4.62 / 20.36 / 7.76 |
| 4 条天气 | 0.29 µs | 0.93 µs | 0.99 µs | 1.48 µs | 1.50 / 1.50 / 1.50 |
| 40,000 条天气 | 0.29 µs | 10.47 ms | 13.53 ms | 14.41 ms | 2.34 / 9.30 / 3.20 |
| 中文简报, 118 B | 0.34 µs | 0.35 µs | 0.37 µs | 0.78 µs | 1.50 / 1.50 / 1.50 |
| 英文简报, 160 B | 0.34 µs | 0.35 µs | 0.37 µs | 0.82 µs | 1.50 / 1.50 / 1.51 |
| 未完成源码, 79 B | 0.11 µs | 0.53 µs | 1.64 µs | 1.53 µs | 1.50 / 1.50 / 1.50 |
| 最大模块, 1,819,677 B | 0.11 µs | 12.33 ms | 82.71 ms | 37.26 ms | 3.24 / 92.62 / 5.05 |

大样本重复使用原始省市和天气记录，各规模的首条内容相同。单从已有观测写出简报，中文 0.42 µs，英文 0.45 µs。最大模块归档后有 10,302,048 字节，编码用时 71.07 ms、峰值 13.09 MiB。带核对的恢复用时 165.68 ms、峰值 13.16 MiB。这两项分别计时。

137 个引擎模块共 2,180,075 字节。各文件的中位数相加，进程峰值取最大值。R0 物理片段读写为 43.61 ms / 5.05 MiB，转归档为 68.38 ms / 13.08 MiB，S0 解析和还原为 69.90 ms / 20.11 MiB。S0 还构建编辑器视图，两者工作量不同。早先五轮中两种源码读写分别为 43.29 ms 和 110.93 ms。环境波动明显，不宜据此推算固定的加速倍数。

## 复算

在本目录运行下列命令。原引擎快照放在 `../../../ontog`，锁定的依赖应已在本地。离线包根目录也提供 `verify.sh`。

~~~sh
cargo test --release --offline --locked
cargo build --release --offline --locked --lib --bins --example bench
r=target/release/ontog-r0
"$r" convert weather-csv brief-zh examples/weather.csv --limit 1
"$r" convert weather-csv weather-csv examples/variants.csv --canonical
"$r" convert places-csv places-rows examples/places.csv
"$r" convert source archive profile/io.ontog >target/io.bin
"$r" convert archive source target/io.bin | cmp - profile/io.ontog
cat profile/io.ontog profile/lexical.ontog >target/local.ontog
"$r" --schema target/local.ontog convert weather-csv en examples/weather.csv

(cd ../../lsp && cargo build --release --offline --locked --bins)
python3 -B tools/audit.py ../../../ontog --manifest target/check.tsv
cmp target/check.tsv results/roundtrip.tsv
sh tools/choice-check.sh ../../../ontog
python3 -B tools/bench.py ../../../ontog target/new.json --trials 9
~~~

## 能力边界

Rust 保留分帧、字段编解码、绑定、字典查找、带溢出检查的减法、集合约束和抽样算法。词法扫描器根据六项可配置规则识别片段。二进制变长字段用小端 u32 记录字节数，WD1 表只覆盖无需转义的普通字段。缺字段、类型冲突、无法分割的相邻变长字段在编译时拒绝。分隔符冲突、整数宽度等要检查具体值。任意递归结构、一般算术逆解、全部 CSV 方言和自由文本理解仍在范围外。

下一步值得试验带长度的嵌套集合。父记录说明子项数和总字节数，读入时用它们限制子项的读取，写出时由子项推导这两个量。这个例子可以检验同一关系能否同时约束内容和边界。
