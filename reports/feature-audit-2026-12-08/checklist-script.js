
const key='vietslide-manual-20-2026-12-08';
let saved={};try{saved=JSON.parse(localStorage.getItem(key)||'{}')}catch(e){}
const selects=[...document.querySelectorAll('[data-id]')];
const notes=[...document.querySelectorAll('[data-note]')];
for(const el of selects)el.value=saved[el.dataset.id]?.result||'Chưa test';
for(const el of notes)el.value=saved[el.dataset.note]?.note||'';
function collect(){return Object.fromEntries(selects.map(el=>[el.dataset.id,{result:el.value,note:notes.find(n=>n.dataset.note===el.dataset.id).value}]))}
function update(){const data=collect();try{localStorage.setItem(key,JSON.stringify(data))}catch(e){}document.getElementById('progress').textContent=selects.filter(e=>e.value!=='Chưa test').length+'/20 đã ghi kết quả'}
for(const el of [...selects,...notes])el.addEventListener('input',update);
document.getElementById('download').onclick=()=>{const blob=new Blob([JSON.stringify({date:'2026-12-08',build:'VietSlide 0.20.0',tests:collect()},null,2)],{type:'application/json'});const url=URL.createObjectURL(blob);const a=document.createElement('a');a.href=url;a.download='VietSlide-test-tay-20.json';a.click();setTimeout(()=>URL.revokeObjectURL(url),1000)};
update();
