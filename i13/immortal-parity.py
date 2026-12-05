import hashlib,json,pathlib,subprocess,urllib.request
pin=json.loads(pathlib.Path('i13/frozen-source.json').read_text())
# Read the already-published SOA-022 copy, not the expiring Actions artifact.
url='https://davidwise01.github.io/geometria/soa-frozen-original.zip'
with urllib.request.urlopen(url,timeout=30) as r:
    raw=r.read(pin['size']+1)
assert len(raw)==pin['size']
assert hashlib.sha256(raw).hexdigest()==pin['sha256']
with pathlib.Path('soa-immortal.zip').open('xb') as f:
    f.write(raw)
assert raw==pathlib.Path('soa-frozen-original.zip').read_bytes()
print('IMMORTAL: published copy exact byte parity PASS')
