// DOM event logic only. Run browser.py for actual layout and input tests.
const vm=require('node:vm'),fs=require('node:fs'),assert=require('node:assert/strict');
const html=fs.readFileSync(__dirname+'/../preview.html','utf8');
class Element {
  constructor(){this.attrs={};this.children=[];this.lastChild={};this.fragments=[]}
  getAttribute(k){return this.attrs[k]}
  setAttribute(k,v){this.attrs[k]=v}
  append(child){this.children.push(child)}
  insertAdjacentHTML(where,value){this.fragments.push(value)}
  showModal(){this.shown=true}
}
const nodes={};
const get=k=>nodes[k]??=new Element();
vm.runInNewContext(html.split('<script>')[1].split('</script>')[0],{
 document:{querySelector:get,createElement:()=>new Element()}
});
assert.equal(get('nav').children.length,8);
assert.equal(get('#quick').children.length,3);
assert.equal(get('section').fragments.length,3);
for(const b of [...get('nav').children,...get('#quick').children,get('#boost')]){
  get('dialog').shown=false;
  b.onclick();
  assert(get('dialog').shown && get('dialog p').textContent.length>20);
}
for(const key of ['#gaming','#record','#gaming'])get(key).onclick();
assert.equal(get('#record').attrs['aria-pressed'],'true');
assert.equal(get('#gaming').attrs['aria-pressed'],'false');
get('#record').onclick();
assert.equal(get('dialog h2').textContent,'Session summary');
assert.equal(get('#record').attrs['aria-pressed'],'false');
console.log('12 action handlers, 3 sample metrics, independent gaming and timer controls passed');
