const packCall=args=>action('packs',args)
const sources={mr:'Modrinth',cf:'CurseForge'}
let source=localStorage.source||'mr',busy=false
function note(text,parent=panel){
 const el=document.createElement('div')
 el.className='note';el.textContent=text;parent.append(el);return el
}
function message(e){return String(e.message).split('Error: ').pop()}
async function packSettings(){
 openPanel('Каталоги сборок')
 note('Открывать по умолчанию')
 const dropdown=document.createElement('select')
 for(const [id,title] of Object.entries(sources))dropdown.add(new Option(title,id))
 dropdown.value=source;panel.append(dropdown)
 dropdown.onchange=()=>{localStorage.source=source=dropdown.value}
 note('API-ключ CurseForge')
 const input=document.createElement('input')
 input.type='password';input.autocomplete='off';input.placeholder='Вставь ключ';panel.append(input)
 const status=note('')
 btn('Сохранить ключ',async()=>{
   if(!input.value.trim())return
   try{status.textContent=await packCall({op:'key',value:input.value});input.value=''}catch(e){status.textContent=message(e)}
 })
 btn('Получить ключ на CurseForge',()=>packCall({op:'keySite'}))
 btn('Удалить ключ',async()=>{status.textContent=await packCall({op:'key',value:''})})
 btn('Открыть каталог',catalog)
 status.textContent=await packCall({op:'keyStatus'})?'Ключ добавлен':'Modrinth работает без ключа'
}
function catalog(){
 openPanel('Каталог сборок')
 modal.classList.add('catalog')
 panel.innerHTML='<div class="providers"></div><form><input type="search" placeholder="Поиск сборок" maxlength="100"><input placeholder="Версия игры" maxlength="14"><select><option value="">Все загрузчики</option><option value="fabric">Fabric</option><option value="forge">Forge</option><option value="neoforge">NeoForge</option><option value="quilt">Quilt</option></select><button>Найти</button></form><div class="packs"></div><div class="pages"></div>'
 const form=panel.querySelector('form'),results=$('.packs'),pages=$('.pages')
 let seq=0
 for(const [id,title] of Object.entries(sources)){
  btn(title,()=>{source=id;search(0)},$('.providers')).dataset.id=id
 }
 btn('Настройки',packSettings,$('.providers'))
 async function search(offset){
  const turn=++seq
  for(const b of panel.querySelectorAll('[data-id]'))b.classList.toggle('chosen',b.dataset.id===source)
  const [query,game,loader]=Array.from(form.elements,x=>x.value.trim())
  results.textContent='Поиск…';pages.replaceChildren()
  try{
   const rows=await packCall({op:'search',source,query,game,loader,offset})
   if(turn!==seq)return
   results.textContent=rows.length?'':'Ничего не найдено. Попробуй убрать фильтр.'
   for(const p of rows){
    const row=document.createElement('div');row.className='pack';results.append(row)
    const img=document.createElement('img');img.alt='';img.loading='lazy'
    if(p.img&&/^https:\/\/(cdn\.modrinth\.com|media(filez)?\.forgecdn\.net)\//.test(p.img))img.src=p.img
    row.append(img)
    const body=document.createElement('div');row.append(body)
    const title=document.createElement('strong');title.textContent=p.title;body.append(title)
    note(p.desc,body)
    note(new Intl.NumberFormat('ru').format(p.count)+' скачиваний',body)
    btn('Версии',()=>versions(p,source,game,loader),row)
   }
   if(offset)btn('← Назад',()=>search(offset-12),pages)
   note('Страница '+(offset/12+1),pages)
   if(rows.length===12)btn('Дальше →',()=>search(offset+12),pages)
  }catch(e){if(turn===seq)results.textContent=message(e)}
 }
 form.onsubmit=e=>{e.preventDefault();search(0)}
 search(0)
}
async function versions(p,src,game,loader){
 openPanel(p.title)
 const state=note('Загрузка версий…')
 btn('← Каталог',catalog)
 try{
  const args={id:p.id,source:src}
  const list=await packCall({...args,op:'versions'})
  if(!state.isConnected)return
  const select=document.createElement('select')
  for(const v of list)select.add(new Option(v.label,v.id))
  if(!list.length){state.textContent='Нет доступных файлов';return}
  const match=list.findIndex(v=>(!game||v.label.includes(game))&&(!loader||v.label.toLowerCase().includes(loader)))
  select.selectedIndex=Math.max(match,0);panel.append(select)
  state.textContent=sources[src]+' · Проверь версию игры и загрузчик'
  const warning=note('Устанавливай моды только от авторов, которым доверяешь.')
  const controls=['install','save'].map((op,i)=>btn(i?'Сохранить архив':'Установить в библиотеку',()=>transfer({...args,version:select.value,op})))
  const site=src==='cf'?btn('Открыть на CurseForge',()=>packCall({...args,op:'site'})):null
  select.onchange=()=>{
   const ok=list[select.selectedIndex].available
   controls.forEach(b=>b.disabled=!ok)
   warning.textContent=ok?'Устанавливай моды только от авторов, которым доверяешь.':'Автор ограничил сторонние загрузки.'
   if(site)site.hidden=ok
  }
  select.onchange()
 }catch(e){state.textContent=message(e)}
}
const progress=document.createElement('div')
progress.id='job';progress.hidden=true;document.body.append(progress)
window.packProgress?.(({done,total})=>{progress.textContent='Установка · '+done+' / '+total})
async function transfer(args){
 if(busy)return
 busy=true;modal.close();progress.hidden=false;progress.textContent='Подготовка…'
 try{
  const result=await packCall(args)
  if(!result)return
  modal.close()
  if(args.op==='save')return toast('Архив сохранён')
  localStorage.folder=result;await load();toast('Сборка добавлена в библиотеку')
 }catch(e){
  openPanel('Загрузка не завершена');note(message(e));btn('Вернуться в каталог',catalog)
  btn('Настройки',packSettings)
 }finally{busy=false;progress.hidden=true}
}
