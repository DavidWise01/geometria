import hashlib,json,pathlib,subprocess,sys
pins=json.loads(pathlib.Path('i13/witness-frozen-source.json').read_text())
assert [p['phase'] for p in pins]==[32,33]
def verify(raw,p):
    assert len(raw)==p['size']
    assert hashlib.sha256(raw).hexdigest()==p['sha256']
for p in pins:
    phase=p['phase']
    source=pathlib.Path(f'soa-witness-{phase}-original.zip')
    with source.open('rb') as f: raw=f.read(p['size']+1)
    verify(raw,p)
    dest=pathlib.Path(f'archives/soa-i13-0{phase}/original.zip')
    if '--remote' in sys.argv:
        retained=subprocess.check_output(['git','show',f'origin/main:{dest.as_posix()}'])
        verify(retained,p)
        assert retained==raw==dest.read_bytes()
        print(f'IMMORTAL WITNESS {phase}: exact remote Git bytes PASS')
    else:
        dest.parent.mkdir(parents=True,exist_ok=True)
        if dest.exists():
            assert dest.read_bytes()==raw
        else:
            with dest.open('xb') as f: f.write(raw)
        verify(dest.read_bytes(),p)
        print(f'IMMORTAL WITNESS {phase}: local retention PASS')
