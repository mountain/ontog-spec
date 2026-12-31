#!/usr/bin/env python3
"""Generate the offline reviewer from a local copy of research/vocabulary."""
import json
from pathlib import Path
from sys import argv
import re

PAGE = r'''<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'">
<title>OntoG · 九组词汇</title>
<style>
:root{--paper:#f8f7f2;--ink:#1f302e;--teal:#115c50;--muted:#596761;--line:#d8ded7;--accent:#a04924;--serif:Georgia,'Songti SC','Noto Serif CJK SC',serif;--code:ui-monospace,Consolas,monospace}
*{box-sizing:border-box}body{max-width:1160px;margin:auto;padding:0 28px 38px;background:var(--paper);color:var(--ink);line-height:1.62;font:16px/1.62 system-ui,'PingFang SC','Microsoft YaHei',sans-serif}
header,footer,.bar,.actions{display:flex;justify-content:space-between;align-items:center;gap:10px;flex-wrap:wrap}
header{border-bottom:1px solid var(--line);padding:15px 0;color:var(--muted);font-size:14px}
header b{font:700 25px/1 var(--serif);color:var(--teal)}
h1,h2,h3{font-family:var(--serif);margin:0;line-height:1.3}h1{font-size:clamp(26px,3vw,35px)}
input,button,a{font:inherit;color:var(--teal)}
button,a,input{border:1px solid var(--line);background:white;border-radius:5px;padding:6px 11px;text-decoration:none}
button,a{cursor:pointer;font-size:14px}button:hover,a:hover{border-color:var(--teal)}button:focus-visible,input:focus-visible,a:focus-visible{outline:2px solid var(--accent);outline-offset:2px}
input{font-size:16px;width:320px;max-width:100%;padding:10px 12px;color:var(--ink)}
.bar{margin:24px 0 18px}.grid{display:grid;grid-template-columns:210px minmax(0,1fr);gap:25px;align-items:start}
nav{display:grid;gap:5px;position:sticky;top:10px}
nav button{display:flex;gap:10px;align-items:center;padding:9px 8px;text-align:left;border:0;background:transparent;font-size:15px}
nav span{font:13px var(--code);color:var(--accent)}nav small{font:12px var(--code);margin-left:auto}
nav button[aria-pressed=true]{background:#e3eee8;font-weight:600}nav button:hover{background:#eef1eb}
main{border:1px solid var(--line);background:#fffefa;border-radius:8px;overflow:hidden}
.head,article,.sample{padding:18px 22px}.head{background:#eef3ed}
h2{font-size:23px}p{margin:4px 0}.note,footer{font-size:14px;color:var(--muted)}
.actions{justify-content:start;margin-top:10px}a{color:white;background:var(--teal);border-color:var(--teal)}
article,.sample{border-top:1px solid var(--line)}h3{font-size:18px}h3 code,.filename{font:15px var(--code);color:var(--teal);overflow-wrap:anywhere}
article p[lang=en]{color:var(--muted);font:16px/1.45 Georgia,serif}
.term{display:flex;align-items:baseline;gap:6px 15px;flex-wrap:wrap}.jump{margin-left:auto;padding:2px 7px;font-size:13px;background:transparent}
pre{margin:12px 0 0;padding:15px;border-radius:6px;overflow:auto;color:var(--teal);background:#f0f3ee;font:14px/1.6 var(--code);tab-size:4}
footer{padding-top:17px}.end{padding:18px 20px}#searching{padding:15px 22px}
@media(max-width:800px){body{padding:0 12px 30px}.grid{display:block}nav{position:static;display:flex;flex-wrap:wrap;margin-bottom:14px;gap:3px}nav button{font-size:14px;padding:5px 7px;gap:5px}nav small{display:none}.head,article,.sample{padding:14px}.bar{margin:17px 0 14px}.jump{margin-left:0}input{width:100%}}
</style>
</head>
<body>
<header><b>OntoG</b><span>词汇审阅稿　·　9 组　108 词</span></header>
<div class="bar"><h1>九组词汇</h1><input id="search" type="search" placeholder="搜索全部中英文词名和释义" aria-label="搜索全部中英文词名和释义"></div>
<div class="grid">
<nav id="nav" aria-label="选择词汇组"></nav>
<main>
<section class="head" id="head">
<h2 id="heading"></h2>
<p id="lead"></p>
<div class="actions"><a id="save" download>保存源文件</a><button id="go">查看示例 ↓</button><button id="raw">完整源码</button></div>
</section>
<div id="searching" class="note" role="status" hidden></div>
<div id="cards"></div>
<section id="sample" class="sample"><h3 id="caption">关系示例</h3><pre id="code"></pre><button id="top">返回组首 ↑</button></section>
</main>
</div>
<footer><span>每个词用一条 .concept 定义。示例中同名的 .schema 与 .relation 可以对照阅读。</span><span>离线阅读 · 不执行源码</span></footer>
<script>
'use strict';
const files=__FILES__;
const $=id=>document.getElementById(id);
const esc=s=>String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;');
let current=1,raw=false;
$('nav').innerHTML=files.map((f,i)=>'<button id="group'+i+'"><span>'+String(i+1).padStart(2,'0')+'</span>'+esc(f.title)+'<small>'+f.terms.length+'</small></button>').join('');
function draw(){
 const q=$('search').value.trim().toLowerCase(), seeking=q.length>0, f=files[current];
 $('head').hidden=$('sample').hidden=seeking;
 $('searching').hidden=!seeking;
 $('heading').textContent=f.title+'　'+f.group;
 $('lead').textContent=f.lead;
 $('save').textContent='保存 '+f.file;
 $('save').download=f.file;
 $('save').href='data:application/octet-stream;charset=utf-8,'+encodeURIComponent(f.src);
 $('raw').textContent=raw?'返回词条':'完整源码';
 $('go').hidden=raw;
 $('caption').textContent=raw?f.file:'关系示例';
 $('code').textContent=raw?f.src:f.sample;
 let count=0,html='',jumps=[];
 files.forEach((b,i)=>{
  $('group'+i).setAttribute('aria-pressed',String(!seeking&&i===current));
  if(!seeking&&(i!==current||raw))return;
  b.terms.forEach(([name,zh,en,cn],k)=>{
   if(seeking&&![name,zh,en,cn].some(x=>x.toLowerCase().includes(q)))return;
   count++;
   let link='';
   if(seeking){jumps.push([i,k]);link='<button class="jump" id="view'+count+'">'+esc(b.title)+' ↗</button>'}
   html+='<article id="entry'+i+'-'+k+'"><div class="term"><h3>'+esc(zh)+'</h3><code>'+esc(name)+'</code>'+link+'</div><p lang="en">'+esc(en)+'</p><p>'+esc(cn)+'</p></article>';
  });
 });
 $('cards').innerHTML=html;
 $('searching').textContent=count?'匹配 '+count+' 个词条，点组名可查看上下文。':'未找到匹配的词条。可改用一个中文词或英文词。';
 jumps.forEach(([i,k],j)=>{$('view'+(j+1)).onclick=()=>{openGroup(i,false);$('entry'+i+'-'+k).scrollIntoView({block:'center'})}});
}
function openGroup(i,move=true){
 current=i;raw=false;$('search').value='';draw();
 if(move)$('head').scrollIntoView({block:'nearest'});
}
files.forEach((f,i)=>{$('group'+i).onclick=()=>openGroup(i)});
$('search').oninput=draw;
$('go').onclick=()=>$('sample').scrollIntoView({block:'start'});
$('top').onclick=()=>$('head').scrollIntoView({block:'start'});
$('raw').onclick=()=>{raw=!raw;draw()};
draw();
</script>
</body>
</html>
'''


def build(folder):
    entries = []
    for p in sorted(folder.glob('*.ontog')):
        src = p.read_bytes().decode('utf8')
        lines = src.splitlines()
        idx, group, title = lines[0][2:].split(' · ')
        lead = re.search(r'[一-鿿].*',lines[1])[0]
        pattern = r'(?m)^([a-z0-9-]+[.]concept) \{\n    \{name:zh\}｜\{description:english\}｜\{description:chinese\}\n\n    ([^\n]+)\n    ([^\n]+)\n    ([^\n]+)\n\}'
        matches = list(re.finditer(pattern, src.replace('\r\n','\n')))
        terms = [list(m.groups()) for m in matches]
        sample = src.replace('\r\n','\n')[matches[-1].end():].strip()
        assert sample and terms and len(terms)==src.count('.concept {')
        entries.append(dict(file=p.name,number=idx,group=group,title=title,lead=lead,
                            terms=terms,sample=sample,src=src))
    assert len(entries)==9 and sum(len(f['terms']) for f in entries)==108
    entries.sort(key=lambda x:x['number'])
    payload = json.dumps(entries,ensure_ascii=False,separators=(',',':')).replace('<',r'\u003c')
    return PAGE.replace('__FILES__',payload)


if __name__=='__main__':
    Path(argv[2]).write_text(build(Path(argv[1])), encoding='utf8')
