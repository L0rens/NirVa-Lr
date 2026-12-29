const {contextBridge,ipcRenderer}=require('electron')
contextBridge.exposeInMainWorld('action',(op,arg)=>ipcRenderer.invoke('action',op,arg))
