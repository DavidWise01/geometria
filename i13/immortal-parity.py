import hashlib,json,pathlib
pin=json.loads(pathlib.Path('i13/frozen-source.json').read_text())
p=pathlib.Path('archives/soa-i13-021/original.zip')
raw=p.read_bytes()
assert len(raw)==pin['size'] and hashlib.sha256(raw).hexdigest()==pin['sha256']
assert raw==pathlib.Path('soa-frozen-original.zip').read_bytes()
with pathlib.Path('soa-immortal.zip').open('xb') as f:f.write(raw)
print('IMMORTAL: retained Git copy exact byte parity PASS')
