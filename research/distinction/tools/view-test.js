// Node 18+. Check all fixed choices individually and every adaptive leaf.
'use strict';
const fs=require('node:fs'), vm=require('node:vm'), assert=require('node:assert/strict');
const html=fs.readFileSync(process.argv[2], 'utf8');
assert(!/\s(src|href)\s*=|fetch\s*\(/i.test(html));
const [head,script]=html.split('<script>');
const elements=new Map();
function add(id) {
  elements.set(id,{setAttribute(k,v){this[k]=v},
    set innerHTML(s){this.html=s;for(const [,child] of s.matchAll(/ id="([^"]+)"/g))add(child)},
    get innerHTML(){return this.html}});
}
for(const [,id] of head.matchAll(/ id="([^"]+)"/g)) {assert(!elements.has(id));add(id)}
const document={getElementById(id){assert(elements.has(id),id);return elements.get(id)}};
vm.runInNewContext(script.split('</script>')[0]+`
assert.equal(cases.length,6);
let toggles=0, people=0, paths=0;
for(let c=0;c<cases.length;c++) {
  $('examples'+c).onclick();assert(model===cases[c]);
  const q=model.probes.length;
  assert.equal($('add').hidden,false);
  $('clear').onclick();
  assert.equal(partitions([]).length,1);
  for(let i=0;i<q;i++){
    $('questions'+i).onclick();assert.equal(selected.size,1);
    assert.equal($('current').textContent,'已分成 '+new Set(model.probes[i].values).size+' 类');
    $('questions'+i).onclick();assert.equal(selected.size,0);
    toggles++;
  }
  let steps=0;
  while(!$('add').hidden){
    const old=partitions([...selected]).length;
    $('add').onclick();
    assert(partitions([...selected]).length>old);
    assert(++steps<=q);
  }
  $('all').onclick();assert.equal(selected.size,q);assert.equal($('add').hidden,true);
  $('optimal').onclick();assert.equal(selected.size,model.basis.length);assert.equal($('add').hidden,true);
  for(const i of model.basis){
    $('questions'+i).onclick();assert.equal($('add').hidden,false);$('questions'+i).onclick();
  }
  $('adapt').onclick();assert.equal($('adaptive').hidden,false);
  const leaves=new Set();
  let longest=0;
  for(let i=0;i<model.items.length;i++) {
    $('restart').onclick();assert.equal(stack.length,1);
    while(stack.at(-1).depth){
      const now=stack.at(-1), k=now.answers.findIndex(([v,node])=>node.items.includes(i));
      assert.equal(now.answers[k][0],model.probes[now.probe].values[i]);
      $('answers'+k).onclick();assert(stack.length<=1+model.depth);
      $('undo').onclick();assert(stack.at(-1)===now);$('answers'+k).onclick();
    }
    leaves.add(stack.at(-1));longest=Math.max(longest,stack.length-1);
    const expected=model.items.map((x,j)=>j).filter(j=>model.probes.every(p=>p.values[j]===p.values[i]));
    assert.deepEqual(stack.at(-1).items,expected);
    assert(!/undefined|null/.test($('matrix').innerHTML + $('groups').innerHTML));
    people++;
  }
  assert.equal(longest,model.depth);assert.equal(leaves.size,model.classes);
  paths+=leaves.size;
  $('fix').onclick();assert.equal($('adaptive').hidden,true);
}
console.log('Simulated DOM. '+cases.length+' studies, '+toggles+' toggles, '+people+' candidates, '+paths+' decision leaves.');
`,{document,assert,console});
