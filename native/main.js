const {app,BrowserWindow,ipcMain,shell}=require('electron')
const fs=require('node:fs'), path=require('node:path'), {spawn}=require('node:child_process')
const config=require('./config.json'), root=config.root
const file=name=>path.join(__dirname,name)
const read=(p,otherwise)=>{try{return JSON.parse(fs.readFileSync(p,'utf8'))}catch{return otherwise}}
function desktopTheme(){
  try {
    const preset=fs.readFileSync(path.join(__dirname,"..","preset"),"utf8").trim().toLowerCase()
    return ["Asa","Sakura","Momiji","Sumire","Momo","Fireside"].find(t=>t.toLowerCase()===preset)||config.theme
  } catch {return config.theme}
}
function instanceRoot(){
  let base=root
  try {base=fs.readFileSync(path.join(root,'root'),'utf8').trim()||root} catch{}
  return base
}
function folders(){
  const base=instanceRoot(),dir=path.join(base,"instances")
  const index=read(path.join(root,'instances.json'),null)||read(path.join(base,'instances.json'),{})
  const paths=new Set()
  for(const name of index.instances||[]) if(typeof name==='string') paths.add(path.resolve(dir,name))
  if(fs.existsSync(dir)) for(const name of fs.readdirSync(dir)) paths.add(path.join(dir,name))
  const out=[]
  for(const folder of paths){
    const data=read(path.join(folder,'instance.json'),null)
    if(!data)continue
    const rt=data.runtime||{}
    const loader=Object.entries({fabricLoader:'Fabric',forge:'Forge',neoForged:'NeoForge',quiltLoader:'Quilt'}).find(([key])=>rt[key])
    const icon=path.join(folder,'icon.png')
    let art=''
    try {const stat=fs.lstatSync(icon);if(stat.isFile()&&stat.size<2000000)art='data:image/png;base64,'+fs.readFileSync(icon).toString('base64')}catch{}
    out.push({folder,name:data.name||path.basename(folder),version:rt.minecraft||data.version||'Minecraft',loader:loader?.[1]||'Vanilla',art})
  }
  return out
}
async function openFolder(folder){
  // Electron's default directory handler can be a terminal on Hyprland.
  for(const manager of ['dolphin','thunar','nautilus','nemo','pcmanfm-qt','pcmanfm','caja']){
    try {
      await new Promise((resolve,reject)=>{
        const child=spawn(manager,[folder],{stdio:'ignore',detached:true})
        child.once('error',reject)
        child.once('spawn',()=>{child.unref();resolve()})
      })
      return ''
    } catch (error) {
      if(error.code!=='ENOENT') return 'Не удалось запустить '+manager
    }
  }
  return 'Установи файловый менеджер командой sudo pacman -S thunar'
}
function xmcl(args){
  const [cmd,...prefix]=config.command
  return new Promise((resolve,reject)=>{
    const child=spawn(cmd,[...prefix,...args],{stdio:'ignore',detached:true})
    child.once('error',reject)
    child.once('spawn',()=>{child.unref();resolve(true)})
  })
}
app.setName('Nirva Launcher')
if(!app.requestSingleInstanceLock())app.quit()
else app.whenReady().then(()=>{
 const w=new BrowserWindow({width:1330,height:755,minWidth:770,minHeight:480,frame:false,icon:file('icon.png'),
   backgroundColor:'#f6e4dc',webPreferences:{sandbox:true,contextIsolation:true,preload:file('preload.js')}})
 app.on('second-instance',()=>{w.restore();w.focus()})
 w.webContents.setWindowOpenHandler(()=>({action:'deny'}))
 w.webContents.on('will-navigate',e=>e.preventDefault())
 ipcMain.handle('action',async(e,op,arg)=>{
   if(e.sender!==w.webContents)return
   if(op==='list')return {items:folders(),theme:desktopTheme()}
   if(op==='close')w.close()
   if(op==='min')w.minimize()
   if(op==='max')w.isMaximized()?w.unmaximize():w.maximize()
   if(op==='manage')return xmcl([])
   if(op==="packs")return packs(w,arg)
   if(op==='create'&&/^[\p{L}\p{N}][\p{L}\p{N} _.-]{0,47}$/u.test(arg.name)&&/^\d+\.\d+(\.\d+)?$/.test(arg.version))
     return xmcl(['instance','create',arg.name,'--minecraft',arg.version])
   if(op==='folder'||op==='play'){
     const item=folders().find(i=>i.folder===arg)
     if(!item)throw Error('Missing instance')
     if(op==='folder')return openFolder(item.folder)
     return xmcl(['launch',item.folder])
   }
 })
 w.loadFile(file('index.html'))
})
app.on('window-all-closed',()=>app.quit())

const {dialog,safeStorage}=require('electron')
let activePack,sessionKey=''
function secret(){
  if(sessionKey)return sessionKey
  try{return safeStorage.decryptString(fs.readFileSync(path.join(app.getPath('userData'),'curse.key')))}catch{return ''}
}
async function packs(win,arg){
  const {op,source,id,version,query,game,loader,offset}=arg
  if(op==='keyStatus')return !!secret()
  if(op==='keySite')return shell.openExternal('https://console.curseforge.com/')
  if(op==='site'&&/^\d+$/.test(id))return shell.openExternal('https://www.curseforge.com/projects/'+id)
  if(op==='key'){
    const dest=path.join(app.getPath('userData'),'curse.key')
    sessionKey=arg.value.trim()
    fs.rmSync(dest,{force:true})
    if(!sessionKey)return 'Ключ удалён'
    if(!safeStorage.isEncryptionAvailable()||safeStorage.getSelectedStorageBackend()==='basic_text')return 'Ключ сохранён до закрытия Nirva'
    fs.writeFileSync(dest,safeStorage.encryptString(sessionKey),{mode:0o600})
    return 'Ключ сохранён в зашифрованном виде'
  }
  if(!['search','versions','save','install','import'].includes(op))return
  const transfer=!['search','versions'].includes(op)
  const data={op,source,id,version,query,game,loader,offset,dir:path.join(instanceRoot(),'instances')}
  if(op==='import'){
    const res=await dialog.showOpenDialog(win,{properties:['openFile'],filters:[{name:'Minecraft',extensions:['mrpack','zip']}]})
    if(res.canceled)return null
    data.archive=res.filePaths[0]
  }
  if(op==='save'){
    const res=await dialog.showSaveDialog(win,{defaultPath:path.join(app.getPath('downloads'),'Nirva-'+String(version).replace(/\W/g,'')+(source==='cf'?'.zip':'.mrpack'))})
    if(res.canceled)return null
    if(fs.existsSync(res.filePath))throw Error('Выбери новое имя файла')
    data.archive=res.filePath
  }
  if(transfer&&activePack)throw Error('Дождись завершения текущей загрузки')
  if(source==='cf'||op==='import')data.key=secret()
  return new Promise((resolve,reject)=>{
    const child=spawn('python3',['-I',file('packs.py')],{stdio:['pipe','pipe','ignore']})
    if(transfer)activePack=child
    child.once('error',reject)
    child.stdin.on('error',reject)
    child.stdin.end(JSON.stringify(data))
    const lines=require('node:readline').createInterface({input:child.stdout})
    lines.on('line',line=>{
      try{
        const msg=JSON.parse(line)
        if(msg.error)reject(Error(msg.error))
        else if('result' in msg)resolve(msg.result)
        else if(!win.isDestroyed())win.webContents.send('progress',msg)
      }catch(err){reject(err)}
    })
    child.once('close',()=>{if(child===activePack)activePack=null;reject(Error('Загрузка прервана'))})
  })
}
