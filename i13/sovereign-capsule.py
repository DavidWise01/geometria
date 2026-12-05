import hashlib,json,pathlib,zipfile,tempfile,subprocess,sys,os,stat
from pathlib import Path
names=['soa-witness-32-original.zip','soa-witness-33-original.zip','i13/witness-frozen-source.json','i13/witness-eternal-source.json','i13/witness-frozen-inventory.py','i13/sovereign-replay.mjs','soa-string11m-witness.mjs','soa-string11m-akasha.mjs','soa-string11m-relational.mjs','soa-string11m-temporal.mjs','soa-string11m.mjs']
LIMIT=2*1024*1024
def sha(b):return hashlib.sha256(b).hexdigest()
def pack():
    members={n:Path(n).read_bytes() for n in names}
    assert sum(map(len,members.values()))<=LIMIT
    manifest=[{'name':n,'size':len(members[n]),'sha256':sha(members[n])} for n in names]
    with zipfile.ZipFile('soa-sovereign-witness.zip','x',compression=zipfile.ZIP_DEFLATED) as z:
        for n,b in members.items():
            info=zipfile.ZipInfo(n,(1980,1,1,0,0,0))
            info.compress_type=zipfile.ZIP_DEFLATED
            z.writestr(info,b)
        z.writestr('manifest.json',json.dumps(manifest,separators=(',',':')))
    raw=Path('soa-sovereign-witness.zip').read_bytes()
    anchor={'domain':'STRING-11M-037','size':len(raw),'sha256':sha(raw),'manifest':manifest,'authority':'NONE'}
    with Path('soa-sovereign-witness-anchor.json').open('x') as f:json.dump(anchor,f,indent=2)
    return anchor
def verify(path,anchor,execute=False):
    with Path(path).open('rb') as f:raw=f.read(LIMIT+1)
    assert len(raw)==anchor['size'] and len(raw)<=LIMIT and sha(raw)==anchor['sha256']
    with tempfile.TemporaryDirectory(prefix='soa037-') as tmp:
        root=Path(tmp)
        with zipfile.ZipFile(path) as z:
            infos=z.infolist()
            assert sorted(i.filename for i in infos)==sorted(names+['manifest.json'])
            assert sum(i.file_size for i in infos)<=LIMIT
            assert all(not i.is_dir() and not stat.S_ISLNK(i.external_attr>>16) for i in infos)
            manifest=json.loads(z.read('manifest.json'))
            assert manifest==anchor['manifest'] and [p['name'] for p in manifest]==names
            for p in manifest:
                b=z.read(p['name'])
                assert len(b)==p['size'] and sha(b)==p['sha256']
                dest=root/p['name'];dest.parent.mkdir(parents=True,exist_ok=True)
                with dest.open('xb') as f:f.write(b)
        if execute:
            env={k:v for k,v in os.environ.items() if k in ('PATH','LANG','LC_ALL','SYSTEMROOT')}
            subprocess.run([sys.executable,'i13/witness-frozen-inventory.py'],cwd=root,env=env,check=True,timeout=90)
            subprocess.run(['node','i13/sovereign-replay.mjs'],cwd=root,env=env,check=True,timeout=90)
            return json.loads((root/'soa-sovereign-replay.json').read_text())
def qualify():
    anchor=pack()
    result=verify('soa-sovereign-witness.zip',anchor,True)
    assert result['cryptographicConsistency']=='PASS' and result['independentCustody']=='HOLD'
    raw=Path('soa-sovereign-witness.zip').read_bytes()
    rejected=0
    with tempfile.TemporaryDirectory() as tmp:
        p=Path(tmp)/'bad.zip'
        for bad in (raw[:-1],raw+b'x',bytes([raw[0]^1])+raw[1:]):
            p.write_bytes(bad)
            try:verify(p,anchor)
            except AssertionError:rejected+=1
            else:raise RuntimeError('bad capsule accepted')
    assert rejected==3
    report={'domain':'STRING-11M-037','members':len(names),'originalBytes':301703,'capsule':anchor['sha256'],'isolatedReplay':result,'rejected':rejected,'independentCustody':'HOLD','authority':'NONE'}
    with Path('soa-sovereign-witness-report.json').open('x') as f:json.dump(report,f,indent=2)
    print('SOVEREIGN WITNESS: isolated replay PASS; three corrupt capsules rejected')
if __name__=='__main__':
    if len(sys.argv)==3:
        print(json.dumps(verify(sys.argv[1],json.loads(Path(sys.argv[2]).read_text()),True)))
    elif len(sys.argv)==1:qualify()
    else:raise SystemExit('usage: capsule verifier [zip anchor]')
