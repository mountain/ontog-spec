'use strict';
const vm=require('node:vm'), assert=require('node:assert/strict'), fs=require('node:fs'), path=require('node:path');
const html=fs.readFileSync(process.argv[3],'utf8');
const [header,script]=html.split('<script>');
const dom=new Map();
function add(id){
 dom.set(id,{value:'',setAttribute(k,v){this[k]=v},scrollIntoView(){},set innerHTML(v){this.html=v;for(const [,key] of v.matchAll(/ id="([^"]+)"/g)) add(key)},get innerHTML(){return this.html}});
}
for(const [,id] of header.matchAll(/ id="([^"]+)"/g))add(id);
const document={getElementById(k){assert.ok(dom.has(k),k);return dom.get(k)}};
const data=name=>fs.readFileSync(path.join(process.argv[2],name),'utf8');
vm.runInNewContext(script.split('</script>')[0]+`
assert.equal(files.length,9);
assert.equal($('save').download,'ontology.ontog');
let n=0;
for(let i=0;i<files.length;i++){
 $('group'+i).onclick();
 const f=files[i];
 assert.equal(decodeURIComponent($('save').href.split(',')[1]),data(f.file));
 assert.equal($('save').download,f.file);
 assert($('code').textContent.includes('.schema {'));
 assert($('code').textContent.includes('.relation {'));
 assert.equal($('cards').innerHTML.split('<article ').length-1,f.terms.length);
 $('raw').onclick();assert.equal($('code').textContent,data(f.file));$('raw').onclick();
 for(let [name,zh,en,cn] of f.terms) {
   for(let query of [name.toUpperCase(),zh,en,cn]){
     $('search').value=query;$('search').oninput();
     assert($('cards').innerHTML.includes(name));assert($('sample').hidden);
   }
   $('search').value=name;$('search').oninput();
   const match=$('cards').innerHTML.split('<article ').slice(1).findIndex(x=>x.includes('<code>'+name+'</code>'));
   assert(match>=0);$('view'+(match+1)).onclick();
   assert.equal(current,i);n++;
 }
}
assert.equal(n,108);
$('search').value='NO-SUCH-TERM';$('search').oninput();assert.equal($('cards').innerHTML,'');
console.log('9 exact files, 108 terms, 432 query checks, full source and search navigation verified via DOM stub.');
`,{document,assert,data,console});
