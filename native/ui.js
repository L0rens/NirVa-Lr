const $=s=>document.querySelector(s), modal=$('dialog'), panel=$('article')
const paths={
 home:'M3 10 12 3 21 10V21H3Z',
 library:'M2 7 12 2 22 7 12 12Z M2 12 12 17 22 12 M2 17 12 22 22 17',
 discover:'M22 12A10 10 0 1 1 2 12A10 10 0 1 1 22 12 M16 8 13 13 8 16 11 11Z',
 folder:'M2 5H9L11 8H22V20H2Z',
 settings:'M9 3 10 1H14L15 4 18 5 21 5 23 9 20 11V13L23 15 21 19 18 19 15 20 14 23H10L9 20 6 19 3 19 1 15 4 13V11L1 9 3 5 6 5Z M16 12A4 4 0 1 1 8 12A4 4 0 1 1 16 12',
 options:'M2 5H6 M10 5H22 M2 12H14 M18 12H22 M2 19H8 M12 19H22 M10 5A2 2 0 1 1 6 5A2 2 0 1 1 10 5 M18 12A2 2 0 1 1 14 12A2 2 0 1 1 18 12 M12 19A2 2 0 1 1 8 19A2 2 0 1 1 12 19'}
for(const [op,d] of Object.entries(paths)) $('[data-op='+op+']').innerHTML='<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round" stroke-linecap="round"><path d="'+d+'"/></svg>'
let items=[],current,timer
function toast(text){
 const o=$('output');o.textContent=text;o.hidden=false;clearTimeout(timer);timer=setTimeout(()=>o.hidden=true,4500)
}
function btn(label,fn,parent=panel){
 const el=document.createElement('button');el.textContent=label;el.onclick=fn;parent.append(el);return el
}
function choose(item){
 current=item
 if(item)localStorage.folder=item.folder
 $('h1').textContent=item?.name||'Nirva'
 $('h1').style.fontSize=item?.name.length>16 ?'clamp(30px,3.3vw,60px)':''
 $('p').textContent=item?'Minecraft '+item.version+'　/　'+item.loader:'Создай свою первую сборку'
 $('#play').textContent=item?'▶　Играть':'＋ Создать'
 for(const [i,b] of [...$('#strip').children].entries())b.classList.toggle('selected',items[i]===item)
 modal.close()
 if(!matchMedia('(prefers-reduced-motion: reduce)').matches)$('main').animate([{opacity:0,transform:'translateX(-12px)'},{opacity:1,transform:'none'}],{duration:380,easing:'ease-out'})
}
async function load(){
 const state=await action('list')
 document.body.setAttribute('theme',localStorage.theme||state.theme)
 items=state.items
 $('#strip').replaceChildren()
 for(const [i,item] of items.entries()){
  const b=btn('',()=>choose(item),$('#strip'));b.className='pick'
  const img=document.createElement(item.art?'img':'div')
  if(item.art)img.src=item.art
  else {img.className='thumb';img.style.backgroundPosition=['9% 76%','52% 50%','88% 55%'][i%3]}
  const text=document.createElement('div'),detail=document.createElement('em')
  text.textContent=item.name;detail.textContent=item.loader+' '+item.version;text.append(detail);b.append(img,text)
 }
 choose(items.find(i=>i.folder===localStorage.folder)||items[0])
 $('#strip .selected')?.scrollIntoView({block:'nearest'})
}
function openPanel(label){
 modal.classList.remove("catalog")
 panel.replaceChildren();$('h2').textContent=label;modal.showModal()
}
async function run(op){
 if(op==="discover")return catalog()
 if(op==='dismiss'||op==='home')return modal.close()
 if(op==='library'){
  openPanel('Мои сборки')
  btn('Скачать сборки',catalog);btn('Импорт .mrpack или .zip',()=>transfer({op:'import'}))
  for(const item of items)btn(item.name+' · '+item.version,()=>choose(item))
  btn('＋ Новая сборка',()=>run('new'));return
 }
 if(op==='settings'){
  openPanel('Настройки')
  btn('О Nirva',()=>{openPanel('О Nirva');note('Nirva Launcher · 1.1');note('Разработчик — emptyroom из Украины 🇺🇦');note('Лаунчер для Minecraft с поддержкой сборок Modrinth и CurseForge.');btn('Назад',()=>run('settings'))})
  btn('Каталоги и ключ CurseForge',packSettings)
  for(const theme of ['Asa','Sakura','Momiji','Sumire','Momo','Fireside'])btn(theme,()=>{document.body.setAttribute('theme',theme);localStorage.theme=theme;modal.close()})
  btn('Как в системе',()=>{localStorage.removeItem('theme');load()});return
 }
 if(op==='new'||(!current&&['play','options','folder'].includes(op))){
  openPanel('Новая сборка')
  panel.innerHTML='<label>Название <input maxlength="48" placeholder="Sakura"></label><label>Версия <input placeholder="1.21.4"></label>'
  btn('Создать Vanilla',async()=>{
   const [name,version]=[...panel.querySelectorAll('input')].map(e=>e.value.trim())
   try{
    if(!await action('create',{name,version}))return $('h2').textContent='Проверь название и версию'
    modal.close();toast('Запрос передан XMCL');setTimeout(load,3000)
   }catch{ $('h2').textContent='Ошибка запуска XMCL' }
  })
  btn('Скачать сборку',catalog);btn('Импорт из файла',()=>transfer({op:'import'}));return
 }
 if(op==='options'){
  openPanel(current.name)
  btn('Открыть папку',()=>run('folder'));btn('Управление сборками в XMCL',()=>run('manage'));return
 }
 const result=await action(op,current?.folder)
 if(op==='play')toast('Запрос на запуск передан XMCL')
 if(op==='folder'){modal.close();if(result)toast(result)}
}
document.onclick=e=>{
 const b=e.target.closest('[data-op]')
 if(b)run(b.dataset.op).catch(()=>toast('Проверь установку XMCL и папку сборки'))
 if(e.target===modal)modal.close()
}
document.onpointermove=e=>$('#sky').style.transform='translate('+(0.5-e.clientX/innerWidth)*1.6+'%, '+(0.5-e.clientY/innerHeight)*1.6+'%)'
$('#strip').onwheel=e=>$('#strip').scrollLeft+=e.deltaY
window.onfocus=()=>{if(!modal.open)load()}
load().catch(()=>toast('Не удалось прочитать список сборок'))
