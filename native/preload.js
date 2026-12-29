const {contextBridge,ipcRenderer}=require('electron')
contextBridge.exposeInMainWorld('action',(op,arg)=>ipcRenderer.invoke('action',op,arg))
contextBridge.exposeInMainWorld('packProgress',fn=>ipcRenderer.on('progress',(_,msg)=>fn(msg)))
