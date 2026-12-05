# SOA-I13-022: exact original artifact acquisition qualification.
import hashlib,json,pathlib,stat,zipfile
pin=json.loads(pathlib.Path('i13/frozen-source.json').read_text())
p=pathlib.Path('soa-frozen-original.zip')
assert p.stat().st_size==pin['size']
assert hashlib.sha256(p.read_bytes()).hexdigest()==pin['sha256']
expected=["soa-i13.log","sun_of_anton.wasm","anton_cortex.wasm","anton_learn.wasm","soa-learn.log","anton_adapt.wasm","soa-adapt.log","anton_evolve.wasm","soa-evolve.log","soa-evolution-receipt.json","anton_sovereign.wasm","soa-sovereign.log","soa-sovereign-receipt.json","soa-eternal-state.json","soa-eternal-link.json","anton_generate.wasm","soa-generate.log","soa-generative-receipt.json","anton_cosmos.wasm","soa-cosmos.log","soa-cosmos-receipt.json","anton_universe.wasm","soa-universe.log","soa-universe-receipt.json","anton_temporal.wasm","soa-temporal.log","soa-temporal-receipt.json","anton_environment.wasm","soa-environment.log","soa-environment-receipt.json","anton_adaptive.wasm","soa-adaptive.log","soa-adaptive-receipt.json","anton_embassy.wasm","soa-embassy.log","soa-embassy-receipt.json","soa-continuum-state.json","soa-continuum-link.json","soa-archive-receipt.json","soa-external-checkpoint.json","soa-external-result.json","soa-portable-archive.json","soa-portable-anchor.json","soa-portable-result.json"]
dest=pathlib.Path('soa-frozen-members')
dest.mkdir()
with zipfile.ZipFile(p) as z:
    infos=z.infolist()
    assert len(infos)==len(expected)
    assert sorted(i.filename for i in infos)==sorted(expected)
    assert sum(i.file_size for i in infos)<=16*1024*1024
    for i in infos:
        assert not i.is_dir() and not stat.S_ISLNK(i.external_attr>>16)
        assert i.file_size<=9*1024*1024
        b=z.read(i)
        assert len(b)==i.file_size
        with (dest/i.filename).open('xb') as f:
            f.write(b)
print('FROZEN: exact source ZIP and member inventory PASS')
