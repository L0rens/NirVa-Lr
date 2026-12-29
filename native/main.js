const {app,BrowserWindow,ipcMain,shell}=require('electron')
const fs=require('node:fs'), path=require('node:path'), {spawn}=require('node:child_process')
const config=require('./config.json'), root=config.root
const file=name=>path.join(__dirname,name)
const read=(p,otherwise)=>{try{return JSON.parse(fs.readFileSync(p,'utf8'))}catch{return otherwise}}
function folders(){
  let base=root
  try {base=fs.readFileSync(path.join(root,'root'),'utf8').trim()||root} catch{}
  const dir=path.join(base,'instances')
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
   if(op==='list')return {items:folders(),theme:config.theme}
   if(op==='close')w.close()
   if(op==='min')w.minimize()
   if(op==='max')w.isMaximized()?w.unmaximize():w.maximize()
   if(op==='manage')return xmcl([])
   if(op==='discover')return shell.openExternal('https://modrinth.com/modpacks')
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
