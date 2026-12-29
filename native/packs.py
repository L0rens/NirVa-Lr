"""One request per process. Secrets only cross stdin."""
import hashlib, json, os, re, shutil, sys, tempfile, zipfile
from pathlib import Path
from urllib.parse import urlencode, urlsplit
from urllib.request import build_opener, HTTPRedirectHandler, Request
from urllib.error import HTTPError

class Direct(HTTPRedirectHandler):
    def redirect_request(self,*args):
        return None

def request(url,key=None):
    headers={'User-Agent':'L0rens/Nirva-Launcher/1.1 (github.com/L0rens/NirVa-Lr)'}
    if key:
        headers['x-api-key']=key
    return build_opener(Direct).open(Request(url,headers=headers),timeout=45)

def api(cf,path,**query):
    if cf and not key:
        raise ValueError('Укажи ключ CurseForge в настройках Nirva')
    base='https://api.curseforge.com/v1/' if cf else 'https://api.modrinth.com/v2/'
    with request(base+path+('?' + urlencode(query) if query else ''),key if cf else None) as r:
        obj=json.load(r)
    return obj['data'] if cf else obj

def ident(x,cf):
    if not re.fullmatch(r'[0-9]{1,14}' if cf else r'[a-zA-Z0-9]{1,32}',str(x)):
        raise ValueError('Некорректный ID')
    return str(x)

def search(cf,q,offset,game,loader):
    if cf:
        args=dict(gameId=432,classId=4471,searchFilter=q,index=offset,pageSize=12,sortField=2,sortOrder='desc')
        if game: args['gameVersion']=game
        if loader: args['modLoaderType']={'forge':1,'fabric':4,'quilt':5,'neoforge':6}[loader]
        return [dict(id=p['id'],title=p['name'],desc=p['summary'],img=(p.get('logo') or {}).get('thumbnailUrl'),count=p['downloadCount']) for p in api(True,'mods/search',**args)]
    facets=[['project_type:modpack']]
    if game: facets.append(['versions:'+game])
    if loader: facets.append(['categories:'+loader])
    data=api(False,'search',query=q,limit=12,offset=offset,facets=json.dumps(facets,separators=(',',':')))
    return [dict(id=p['project_id'],title=p['title'],desc=p['description'],img=p['icon_url'],count=p['downloads']) for p in data['hits']]

def info(cf,v):
    if cf:
        return dict(id=v['id'],label=v['displayName']+' · '+', '.join(v['gameVersions'][:5]),url=v.get('downloadUrl'),sha1=next((h['value'] for h in v['hashes'] if h['algo']==1),None))
    files=[f for f in v['files'] if f['filename'].endswith('.mrpack')]
    if files:
        f=next((x for x in files if x['primary']),files[0])
        return dict(id=v['id'],label=v['version_number']+' · '+', '.join(v['game_versions'][:4])+' · '+', '.join(v['loaders']),url=f['url'],sha512=f['hashes']['sha512'])

def download(meta,path,redirects=3):
    url=meta.get('url') or ''
    u=urlsplit(url)
    if u.scheme!='https' or u.netloc not in ('cdn.modrinth.com','edge.forgecdn.net','mediafilez.forgecdn.net','media.forgecdn.net'):
        raise ValueError('Нет прямой загрузки с разрешённого CDN')
    alg='sha512' if meta.get('sha512') else 'sha1'
    h=hashlib.new(alg)
    path.parent.mkdir(parents=True,exist_ok=True)
    try:
        stream=request(url)
    except HTTPError as err:
        if redirects and err.code in (301,302,303,307,308) and err.headers.get('Location'):
            return download(dict(meta,url=err.headers['Location']),path,redirects-1)
        raise
    with stream as r,path.open('wb') as out:
        while chunk:=r.read(262144):
            if out.tell()+len(chunk)>2**31: raise ValueError('Файл больше 2 ГБ')
            h.update(chunk)
            out.write(chunk)
    if h.hexdigest()!=(meta.get(alg) or '').lower(): raise ValueError('Ошибка проверки '+path.name)

def safe(base,name):
    parts=name.split('/')
    if any(p in ('','..','.') or '\\' in p or ':' in p for p in parts) or parts[0].lower() in ('instance.json','instance.json.bak'):
        raise ValueError('Недопустимый путь в архиве')
    return base/name

def progress(done,total):
    print(json.dumps(dict(done=done,total=total)),flush=True)

def install(archive,root):
    root.mkdir(exist_ok=True,parents=True)
    with zipfile.ZipFile(archive) as z,tempfile.TemporaryDirectory(dir=root,prefix='.nirva-') as tmp:
        base=Path(tmp)/'pack'
        base.mkdir()
        if len(z.filelist)>50000 or sum(i.file_size for i in z.filelist)>4*1024**3: raise ValueError('Слишком большой архив')
        cf='modrinth.index.json' not in z.namelist()
        manifest='manifest.json' if cf else 'modrinth.index.json'
        if manifest not in z.namelist() or z.getinfo(manifest).file_size>16000000: raise ValueError('Не найден манифест сборки')
        m=json.loads(z.read(manifest))
        name=re.sub(r'[^\w .()+-]','_',m['name'])[:80].strip(' .') or 'Modpack'
        if cf:
            deps={'minecraft':m['minecraft']['version']}
            for mod in m['minecraft'].get('modLoaders',[]):
                loader,ver=mod['id'].split('-',1)
                deps[loader]=ver
            prefixes=[m.get('overrides','overrides')+'/']
        else:
            deps=m['dependencies']
            prefixes=['overrides/','client-overrides/']
        runtime={}
        for k,v in deps.items():
            field={'fabric-loader':'fabricLoader','fabric':'fabricLoader','forge':'forge','minecraft':'minecraft','neoforge':'neoForged','quilt':'quiltLoader','quilt-loader':'quiltLoader'}.get(k)
            if not field or not re.fullmatch(r'[\w.+-]+',v): raise ValueError('Неизвестный загрузчик или версия')
            runtime[field]=v
        if 'minecraft' not in runtime: raise ValueError('Нет версии Minecraft')
        files=m['files']
        for i,f in enumerate(files):
            progress(i,len(files))
            if cf:
                if not f.get('required',True):continue
                pid,fid=ident(f['projectID'],True),ident(f['fileID'],True)
                data=api(True,f'mods/{pid}/files/{fid}')
                if not data.get('downloadUrl'):
                    raise ValueError(f'Автор ограничил загрузку {data["fileName"]} · CurseForge {pid}/{fid}')
                dest='mods/' if data['fileName'].lower().endswith('.jar') else 'resourcepacks/'
                download(info(True,data),safe(base,dest+data['fileName']))
            else:
                if f.get('env',{}).get('client') in ('unsupported','optional'):continue
                url=next((x for x in f['downloads'] if x.startswith('https://cdn.modrinth.com/')),None)
                download(dict(url=url,sha512=f['hashes']['sha512']),safe(base,f['path']))
        for prefix in prefixes:
            for entry in z.infolist():
                if entry.is_dir() or not entry.filename.startswith(prefix):continue
                target=safe(base,entry.filename[len(prefix):])
                target.parent.mkdir(parents=True,exist_ok=True)
                with z.open(entry) as src,target.open('wb') as out:shutil.copyfileobj(src,out)
        original=name
        n=1
        while (root/name).exists():
            n+=1
            name=f'{original} ({n})'
        (base/'instance.json').write_text(json.dumps(dict(name=name,runtime=runtime)))
        base.rename(root/name)
        return str(root/name)

def handle(a):
    op=a['op']
    cf=a.get('source')=='cf'
    if op=='import':return install(a['archive'],Path(a['dir']))
    if op=='search':return search(cf,a['query'],a['offset'],a['game'],a['loader'])
    pid=ident(a['id'],cf)
    if op=='versions':
        rows=api(True,'mods/'+pid+'/files',pageSize=50) if cf else api(False,'project/'+pid+'/version')
        return [dict(id=x['id'],label=x['label'],available=bool(x['url'])) for v in rows if (x:=info(cf,v))]
    fid=ident(a['version'],cf)
    v=api(True,f'mods/{pid}/files/{fid}') if cf else api(False,'version/'+fid)
    if str(v['modId' if cf else 'project_id'])!=pid:raise ValueError('Неверная версия')
    with tempfile.TemporaryDirectory() as tmp:
        file=Path(tmp)/'archive'
        download(info(cf,v),file)
        if op=='save':
            with open(a['archive'],'xb') as out,file.open('rb') as src:shutil.copyfileobj(src,out)
            return True
        return install(file,Path(a['dir']))

if __name__=='__main__':
    args=json.load(sys.stdin)
    key=args.pop('key','')
    try: print(json.dumps({'result':handle(args)}))
    except HTTPError as e: print(json.dumps({'error':f'HTTP {e.code} · Проверь доступ к каталогу и ключ API'}))
    except Exception as e: print(json.dumps({'error':str(e).replace(key,'***') if key else str(e)}))
