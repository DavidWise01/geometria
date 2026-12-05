import hashlib,json,pathlib,stat,zipfile
pins=json.loads(pathlib.Path('i13/witness-frozen-source.json').read_text())
for pin in pins:
    phase=pin['phase']
    p=pathlib.Path(f'soa-witness-{phase}-original.zip')
    assert p.stat().st_size==pin['size']
    assert hashlib.sha256(p.read_bytes()).hexdigest()==pin['sha256']
    dest=pathlib.Path(f'soa-witness-{phase}-members')
    dest.mkdir()
    with zipfile.ZipFile(p) as z:
        infos=z.infolist()
        assert sorted(i.filename for i in infos)==sorted(pin['members'])
        assert len(infos)==len(set(i.filename for i in infos))
        assert sum(i.file_size for i in infos)<=16*1024*1024
        for i in infos:
            assert not i.is_dir() and not stat.S_ISLNK(i.external_attr>>16)
            assert i.file_size<=9*1024*1024
            assert pathlib.Path(i.filename).name==i.filename
            raw=z.read(i)
            assert len(raw)==i.file_size
            with (dest/i.filename).open('xb') as f:f.write(raw)
    print(f'FROZEN WITNESS {phase}: exact ZIP and inventory PASS')
