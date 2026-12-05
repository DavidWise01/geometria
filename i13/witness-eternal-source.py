import hashlib,json,pathlib,subprocess
pins=json.loads(pathlib.Path('i13/witness-eternal-source.json').read_text())
historical=json.loads(pathlib.Path('i13/witness-frozen-source.json').read_text())
assert len(pins)==len(historical)==2
for p,h in zip(pins,historical):
    assert all(p[k]==h[k] for k in ('phase','size','sha256','artifact','run','commit'))
    phase=p['phase']
    source=pathlib.Path(f'archives/soa-i13-0{phase}/original.zip')
    assert source.as_posix()==p['path'] and source.is_file() and not source.is_symlink()
    with source.open('rb') as f: raw=f.read(p['size']+1)
    assert len(raw)==p['size'] and hashlib.sha256(raw).hexdigest()==p['sha256']
    blob=hashlib.sha1(f'blob {len(raw)}\0'.encode()+raw).hexdigest()
    assert blob==p['gitBlob']
    retained=subprocess.check_output(['git','rev-parse',f'HEAD:{source.as_posix()}'],text=True).strip()
    assert retained==blob
    with pathlib.Path(f'soa-witness-{phase}-original.zip').open('xb') as f:f.write(raw)
    print(f'ETERNAL WITNESS {phase}: Git object and original SHA256 PASS')
report={'domain':'STRING-11M-036','sources':pins,'bytes':sum(p['size'] for p in pins),'artifactDownloadRequired':False,'independentCustody':'HOLD','authority':'NONE'}
with pathlib.Path('soa-eternal-witness-report.json').open('x') as f:json.dump(report,f,indent=2)
