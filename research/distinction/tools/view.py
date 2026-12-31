#!/usr/bin/env python3
"""Turn the finite observation matrices into a self-contained Chinese page.

    python3 tools/view.py results/cases.json OntoG-Distinction.html
"""
import json
import sys
from functools import lru_cache
from pathlib import Path


CASES = [
    ('object', 'city-service', 'free', 'reading', '省市', '怎样分开两座 Suzhou？',
     '九座城市都用英文名作答。只看英文名时，苏州与宿州重合。再读一次所在省的省会，就能看出 Nanjing 和 Hefei 的差别。'),
    ('object', 'positive', 'free', 'divides', '360 的约数', '怎样认出一个正约数？',
     '从 360 的 24 个正约数中取一个数。每次只能问它能否被指定的数整除。观察的代价取决于允许问什么。'),
    ('transformation', 'valuations', 'free', 'reading', 'LoF · 自由调用', '怎样辨认一个变换？',
     '把四个变换分别放在同一个位置，执行前后的指定操作，最后读 b。读 b 和读 bb 始终同效，观察到最后仍会留在一类。'),
    ('protocol', 'sign-pair', '-', 'admission', '取负 · 协议', '两种操作能辨认多少种协议？',
     '只允许保留原数和取负。一次调用已能分开这两个变换，所以各协议给出的变换替代表完全相同。改问一整段程序能否执行，协议之间的差别就显现了。'),
    ('protocol', 'city-service', '-', 'admission', '省市 · 协议', '怎样减少询问协议的次数？',
     '仍用九座城市和四种变换。这次要辨认的是控制调用的协议。每次给它一整段程序，得到允许或拒绝的答复。试着根据一次答复再选下一问。'),
    ('transformation', 'valuations', 'reuse-name', 'reading', 'LoF · 同名复用', '四个变换为什么需要三问？',
     '在前一个 LoF 例子中，加上必须连续使用同一名字的规则。一旦换名就会被拒绝。每次有效观察最多能单独认出一个名字，余下三项仍在一组。'),
]


def decision_tree(rows):
    """Collapse identical answer vectors and minimize worst-case reset queries."""
    vectors = [tuple(p['values'][i] for p in rows['probes']) for i in range(len(rows['items']))]
    classes = list(dict.fromkeys(vectors))
    assert len(classes) == rows['classes']
    all_mask = (1 << len(classes)) - 1
    partitions = []
    for col in zip(*classes):
        partitions.append({value: sum(1 << k for k, y in enumerate(col) if y == value)
                           for value in dict.fromkeys(col)})

    @lru_cache(None)
    def solve(mask):
        if mask & (mask - 1) == 0:
            return 0, -1
        split = ((i, [part & mask for part in frame.values() if part & mask])
                 for i, frame in enumerate(partitions))
        return min((1 + max(solve(x)[0] for x in cuts), i)
                   for i, cuts in split if len(cuts) > 1)

    def build(mask, original):
        depth, test = solve(mask)
        current = [k for k, vector in enumerate(vectors) if mask & (1 << classes.index(vector))]
        node = dict(items=current, depth=depth, probe=test)
        if depth:
            if original is not None:
                test = node['probe'] = original['probe']
                assert set(original['answers']) == {v for v,t in partitions[test].items() if t & mask}
            node['answers'] = [[value, build(t & mask, original['answers'][value] if original else None)]
                               for value, t in partitions[test].items() if t & mask]
            assert 1 + max(n['depth'] for _, n in node['answers']) == depth
        elif original is not None:
            assert all(rows['quotient'][k] == original['class'] for k in current)
        return node

    root = build(all_mask, rows.get('tree'))
    assert root['depth'] == rows['depth'], rows['id']
    assert len({tuple(v[i] for i in rows['basis']) for v in classes}) == len(classes)
    return root


def records(items):
    result = []
    for level, scope, under, sensor, name, title, intro in CASES:
        one, = [row for row in items if row['scope'] == scope and row['level'] == level
                and row['sensor'] == sensor and row['under'] == under
                and row.get('source','initial') == 'initial']
        case = {k: one[k] for k in ('id', 'level', 'sensor', 'scope', 'items', 'probes', 'basis',
                                      'classes', 'depth')}
        case.update(name=name, title=title, intro=intro, tree=decision_tree(one))
        display = {'allow':'允许','reject':'拒绝','yes':'是','no':'否'}
        for probe in case['probes']:
            probe['values'] = [display.get(x,x) for x in probe['values']]
        if scope == 'city-service' and level == 'object':
            for p in case['probes']:
                p['label'] = {'ε':'读英文名 · ε', 'capital':'查省会 · capital'}.get(p['label'], p['label'])
        def localize(tree):
            for answer in tree.get('answers', []):
                answer[0] = display.get(answer[0], answer[0])
                localize(answer[1])
        localize(case['tree'])
        result.append(case)
    return result


PAGE = """<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'">
<title>最小充分观察 · OntoG</title>
<style>
:root{--text:#152e2e;--soft:#516663;--line:#d1d9cf;--paper:#f7f6ef;--plain:#fffefa;--pine:#115849;--mint:#def0e7;--clay:#944120;--wheat:#fbecdb;--type:ui-monospace,Consolas,monospace;--serif:Georgia,'Songti SC','Noto Serif CJK SC',serif}
*{box-sizing:border-box}
body{margin:0 auto;padding:0 18px 24px;max-width:1076px;font:16px/1.65 system-ui,'PingFang SC',sans-serif;background:var(--paper);color:var(--text)}
header,footer,.bar,.row,.choices,.metrics,nav,.groups,.modes{display:flex;align-items:center;flex-wrap:wrap;gap:8px}
header,footer,.row,.bar{justify-content:space-between}
header,footer{font-size:13px;color:var(--soft);padding:15px 0;border-bottom:1px solid var(--line)}
footer{border-top:1px solid var(--line);border-bottom:none;margin-top:24px}
header b{font:600 19px var(--serif);letter-spacing:.8px;color:var(--pine)}
h1,h2,h3{font-family:var(--serif);margin:0;line-height:1.35}
h1{margin-top:22px;font-size:clamp(26px,4.8vw,39px)}
h2{font-size:23px}h3{font-size:18px}
p{margin:.4em 0}
.note,small{font-size:14px;color:var(--soft)}
button{appearance:none;font:inherit;font-size:14px;color:inherit;background:var(--plain);border:1px solid #b8c7bb;border-radius:5px;cursor:pointer;padding:7px 12px;min-height:38px;overflow-wrap:anywhere}
button[aria-pressed=true],button.primary{color:white;background:var(--pine);border-color:var(--pine)}
button:not(:disabled):hover{box-shadow:0 0 0 1px var(--pine)}
button:focus-visible{outline:3px solid #d38348;outline-offset:3px}
button:disabled{cursor:auto;opacity:.48}
nav{margin:16px 0 14px}
article{background:var(--plain);border:1px solid var(--line);border-radius:9px}
.top,.col{padding:18px 20px;min-width:0}
.top p{font-size:15px;max-width:880px}
.top .bar{align-items:flex-start}
.metrics{gap:6px 18px;font-size:14px;color:var(--soft)}
.metrics b{color:var(--pine);font:600 24px/1 var(--serif);margin:0 4px}
.section{display:grid;grid-template-columns:minmax(0,.97fr) minmax(0,1.15fr);border-top:1px solid var(--line)}
.section[hidden]{display:none}
.col+.col{border-left:1px solid var(--line)}
#questions{display:flex;flex-wrap:wrap;align-content:flex-start;gap:6px;max-height:344px;overflow:auto;padding:4px;margin:8px -4px 2px}
#questions.long{display:grid;grid-template-columns:1fr}
#questions button{padding:6px 9px;text-align:left;font-size:14px}
#questions button[aria-pressed=true]{color:var(--pine);background:var(--mint)}
#questions button:before{content:'＋';color:var(--soft);margin-right:6px}
#questions button[aria-pressed=true]:before{content:'✓';color:var(--pine)}
.experiment,.mono{font:14px/1.5 var(--type);overflow-wrap:anywhere}
.result{padding:12px 14px;margin:10px 0;border-radius:6px;background:var(--mint);color:var(--pine)}
.result.partial{background:var(--wheat);color:var(--clay)}
.result p{font-size:14px;margin:3px 0;overflow-wrap:anywhere}
.result button{margin-top:5px;border-color:currentColor}
.groups{align-items:stretch;gap:5px;margin:12px 0 8px}
.group{color:var(--text);background:#f1f3ef;border:1px solid #d7dfd6;border-radius:5px;padding:5px 9px;overflow-wrap:anywhere;font-size:14px}
.group.mixed{color:var(--clay);background:var(--wheat);border-color:#dfbaa8}
details{border-top:1px solid var(--line);padding:12px 20px}
summary{cursor:pointer;color:var(--pine);font-weight:600}
.scroll{max-width:100%;overflow:auto;max-height:345px}
table{border-collapse:collapse;font-size:14px;width:100%;margin:8px 0}
td,th{text-align:left;padding:4px 9px;border-bottom:1px solid var(--line);min-width:78px;white-space:nowrap}
th{background:#ebefe8;font-weight:500}
tr:first-child th{position:sticky;top:0;white-space:normal;min-width:110px}
td:first-child{font-weight:600}
#question{font-size:18px;color:var(--pine);margin:16px 0 10px;overflow-wrap:anywhere}
#answers{display:grid;gap:6px}
#answers button{text-align:left;padding:9px 11px;font-size:15px}
#answers small{display:block;font-size:13px}
#path{padding-left:20px;margin:8px 0;overflow-wrap:anywhere;font-size:14px}
#path li{margin:4px 0}
.explain{font-size:15px;line-height:1.7;margin:19px 0}
@media(max-width:740px){body{padding:0 11px 18px}.section{grid-template-columns:minmax(0,1fr)}.col+.col{border-left:0;border-top:1px solid var(--line)}.top,.col,details{padding:14px}.metrics{gap:7px 14px}button{padding:6px 9px}#questions{max-height:230px}h1{margin-top:16px}.top h2{font-size:20px}nav{gap:5px}.result{padding:10px}header,footer{padding:12px 0}}
</style>
</head>
<body>
<header><b>OntoG</b><span>对象　／　变换　／　协议</span></header>
<h1>要看几次，才分得清？</h1>
<p>先用全部观察确定哪些项可以分开。再试着删去一些观察，看看原有的区别还能保留多少。</p>
<nav id="examples" aria-label="选择实验"></nav>
<article>
<div class="top">
<div class="bar"><h2 id="title"></h2><div class="metrics"><span>固定最少<b id="size"></b>问</span><span>按回答选题，最坏<b id="depth"></b>问</span></div></div>
<p id="intro"></p>
<div class="modes">
<button id="fix">固定一组观察</button>
<button id="adapt">根据回答再问</button>
</div></div>
<div class="section" id="fixed">
<section class="col">
<div class="row"><h3 id="choose"></h3><div class="choices"><button id="clear">清空</button><button id="all">全选</button><button class="primary" id="optimal">选一组最少的</button></div></div>
<p class="note" id="instruction"></p>
<div id="questions"></div>
</section>
<section class="col" aria-live="polite">
<div class="row"><h3 id="current"></h3><small id="coverage"></small></div>
<div id="verdict" class="result"><b id="status"></b><p id="missing"></p><button id="add"></button></div>
<div class="groups" id="groups"></div>
<p id="caption" class="note"></p>
</section></div>
<div class="section" id="adaptive" hidden>
<section class="col">
<div class="row"><h3>下一问</h3><div class="choices"><button id="undo">退一步</button><button id="restart">重新开始</button></div></div>
<p class="note">在心里选一项。每次按这项的读数作答，答案下方列出了对应的候选项。</p>
<div id="question"></div>
<div id="answers"></div>
</section>
<section class="col" aria-live="polite">
<h3 id="progress"></h3>
<ol id="path"></ol>
<div id="remaining" class="groups"></div>
<p class="note" id="hint"></p>
</section></div>
<details id="table"><summary>查看每一项的观察结果</summary>
<p class="note" id="columns"></p><div id="matrix" class="scroll"></div></details>
</article>
<section class="explain">
<h3>怎样数一次观察？</h3>
<p>一次观察从相同的起点独立进行，返回一次完整读数。程序可以有多步，仍只计一问。读出一个名字和回答一个是非问题，携带的信息量可能不同。</p>
<p>每个实验只列有区分力的问题。若两个问题对候选项给出同样的分组，只列其中一个。ε 表示不做任何变换便读取。每次可重置到指定起点，协议实验只观察整段调用是否被允许。</p>
<p>只要保留了所有原本可以发现的区别，观察就已充分。固定方案预先选好所有问题。按回答选题时，后面的问题可以随读数改变，目标是让最长的一条路径尽可能短。</p>
</section>
<details><summary>为什么 360 的约数要固定六问，追问只需五问？</summary>
<p>比较 4 和 8。要使“能否被 d 整除”得到不同答案，只能问 8。沿 1、2、4、8 逐对比较，再对 1、3、9 和 1、5 做同样的事，就知道 2、4、8、3、9、5 这六个问题缺一不可。每组中答“是”的次数正好给出相应素因子的指数。</p>
<p>若允许追问，先问 4。回答“是”，就只需再问 8。回答“否”，就只需再问 2。加上 3、9、5，至多五问。四个是非问题最多产生 16 个结局，无法认出 24 个数。</p>
</details>
<details><summary>省市例子里，为什么固定观察不能少于七问？</summary>
<p>把相邻调用记作“同名”或“异名”。同时包含两种关系的程序有三种情况。先同后异，先异后同，或切换至少两次。要分别看出“允许两种顺序”和“只允许一种顺序”的两个区别，再看出“允许任意程序”和“允许两种顺序”的区别，这三类程序必须各试一次。</p>
<p>其余问题要辨别五份许可范围严格递增的协议。至多一步、每步改变初始读数类别、改变自由组合下的可替代类别、换一个名字、以及整段保持同名或整段相邻异名。这五份都拒绝上述混合程序。它们按包含关系排成一列，一次许可测试最多能切开一道相邻边界。所以还需要四问。按上面的“选一组最少的”可以检验七问已经足够。</p>
</details>
<details><summary>为什么协议仍然可能没有有限问法？</summary>
<p>这里的候选固定为 O4 的 17 份协议。若允许任意多次组合，就能写出一份协议，只接受长度不超过 n 的程序。任何有限测试都有最长的一段。把 n 取为这个长度，就无法凭这些测试把它和完全自由的协议分开。只需再多一步，答案便不同。</p>
</details>
<footer><span>OntoG · 有限确定性实验</span><span>离线运行　／　读数与拒绝可见</span></footer>
<script>
'use strict';
const cases=__DATA__;
const $=id=>document.getElementById(id);
const esc=x=>String(x).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;');
let model,selected,adaptive,stack;
const group=(v,mixed=false)=>'<div class="group'+(mixed?' mixed':'')+'">'+v.map(esc).join(' · ')+'</div>';
function press(id,v){$(id).setAttribute('aria-pressed',String(v))}
function buttons(id,labels,callback){
  $(id).innerHTML=labels.map((x,k)=>'<button id="'+id+k+'">'+x+'</button>').join('');
  labels.forEach((x,k)=>{$(id+k).onclick=()=>callback(k)});
}
function choose(k){
  model=cases[k];
  cases.forEach((v,t)=>press('examples'+t,t===k));
  $('title').textContent=model.title;
  $('intro').textContent=model.intro;
  $('size').textContent=model.basis.length;
  $('depth').textContent=model.depth;
  $('questions').className=model.level==='object'?'':'long';
  $('instruction').textContent=model.help;
  buttons('questions',model.probes.map(p=>esc(p.label)),i=>{
    if(selected.has(i))selected.delete(i);else selected.add(i);fixed();
  });
  selected=new Set(model.basis.slice(0,-1));
  stack=[model.tree];
  $('table').open=false;
  display(false);
}
function display(v){
  adaptive=v;
  $('fixed').hidden=v;$('adaptive').hidden=!v;
  press('fix',!v);press('adapt',v);
  if(v)next();else fixed();
}
function partitions(indices){
  const sets=new Map();
  model.items.forEach((x,i)=>{
    const key=JSON.stringify(indices.map(j=>model.probes[j].values[i]));
    if(!sets.has(key))sets.set(key,[]);
    sets.get(key).push(i);
  });
  return Array.from(sets.values());
}
function readings(indices){
  $('columns').textContent=indices.length?'列出当前使用的观察。':'尚未选择观察。';
  $('matrix').innerHTML=indices.length?'<table><tr><th>候选项</th>'+indices.map(j=>'<th>'+esc(model.probes[j].label)+'</th>').join('')+'</tr>'+
    model.items.map((x,i)=>'<tr><td>'+esc(x)+'</td>'+indices.map(j=>'<td>'+esc(model.probes[j].values[i])+'</td>').join('')+'</tr>').join('')+'</table>':'';
}
function fixed(){
  const tests=Array.from(selected).sort((x,y)=>x-y);
  const groups=partitions(tests);
  $('choose').textContent='已选 '+tests.length+' 问';
  $('current').textContent='已分成 '+groups.length+' 类';
  $('coverage').textContent='全部观察可分 '+model.classes+' 类';
  model.probes.forEach((p,i)=>press('questions'+i,selected.has(i)));
  const full=groups.length===model.classes;
  $('verdict').className=full?'result':'result partial';
  $('status').textContent=!full?'仍有遗漏':tests.length===model.basis.length?'充分，已达最少问数':'充分，还能换用更少的问题';
  $('caption').textContent=full?'每格一类。同格中的项，用这里允许的全部观察也无法再分。':'浅橙色标出的组中，还有可以分开的项。';
  let missed=null;
  $('groups').innerHTML=groups.map(g=>{
    let mixed=false;
    for(let k=1;k<g.length;k++){
      const j=model.probes.findIndex(p=>p.values[g[0]]!==p.values[g[k]]);
      if(j>=0){
        mixed=true;
        if(!missed)missed=[g[0],g[k],j];
        break;
      }
    }
    return group(g.map(i=>model.items[i]),mixed);
  }).join('');
  $('add').hidden=full;
  if(missed){
    const [a,b,k]=missed,p=model.probes[k];
    $('missing').textContent=model.items[a]+' 和 '+model.items[b]+' 还在同一组。加问「'+p.label+'」，两项的读数分别为 '+p.values[a]+' 和 '+p.values[b]+'。';
    $('add').textContent='补上这一问';
    $('add').onclick=()=>{selected.add(k);fixed()};
  }else{
    $('missing').textContent=tests.length===model.basis.length?'试着撤掉任意一问，观察哪两项重新落进同一组。':'已保留全部区别。点“选一组最少的”查看一个最优方案。';
  }
  readings(tests);
}
function next(){
  const current=stack[stack.length-1],done=current.depth===0;
  $('undo').disabled=stack.length===1;
  $('progress').textContent='已问 '+(stack.length-1)+' 次，还剩 '+current.items.length+' 项';
  $('path').innerHTML=stack.slice(1).map((n,i)=>{
    const parent=stack[i],p=model.probes[parent.probe];
    return '<li>'+esc(p.label)+'　<b>'+esc(p.values[n.items[0]])+'</b></li>';
  }).join('');
  $('remaining').innerHTML=group(current.items.map(i=>model.items[i]));
  $('question').textContent=done?'已确定所属的类':model.probes[current.probe].label;
  $('hint').textContent=done?(current.items.length>1?'剩下的名字虽有不同，允许的观察已经不能把它们分开。':'已锁定唯一候选项。'):'从这里继续，最多再问 '+current.depth+' 次。';
  buttons('answers',(current.answers||[]).map(([answer,n])=>esc(answer)+'<small>'+n.items.map(i=>esc(model.items[i])).join(' · ')+'</small>'),i=>{stack.push(current.answers[i][1]);next()});
  readings(stack.slice(0,-1).map(n=>n.probe));
}
$('fix').onclick=()=>display(false);$('adapt').onclick=()=>display(true);
$('clear').onclick=()=>{selected.clear();fixed()};
$('all').onclick=()=>{selected=new Set(model.probes.map((p,i)=>i));fixed()};
$('optimal').onclick=()=>{selected=new Set(model.basis);fixed()};
$('undo').onclick=()=>{if(stack.length>1)stack.pop();next()};
$('restart').onclick=()=>{stack=[model.tree];next()};
buttons('examples',cases.map(m=>esc(m.name)),choose);choose(0);
</script>
</body>
</html>
"""

if __name__ == '__main__':
    rows = records(json.loads(Path(sys.argv[1]).read_text(encoding='utf8')))
    for row in rows:
        row['help'] = dict(object='点选观察。再点一次可以撤销。', transformation='10 表示初始值 b=1、c=0。□ 是待辨认的变换。按从左到右的顺序执行。', protocol='点选一段程序，询问它在各份协议下能否执行。')[row['level']]
    rows[1]['help'] = '例如，4 ∣ x 表示 x 可以被 4 整除。'
    rows[3]['help'] = 'keep-sign 保留原数，negate 取负。每一行是一段完整的程序。'
    rows[4]['help'] = '可用操作有保序、同名逆序、逆序两次和查省会。每一行是一段完整的程序。'
    payload = json.dumps(rows, ensure_ascii=False, separators=(',', ':')).replace('<', r'\u003c')
    Path(sys.argv[2]).write_text(PAGE.replace('__DATA__',payload),encoding='utf8')
