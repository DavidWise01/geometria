import hashlib, struct, pathlib
ticks=[0,1,9,360,1000000,2**64-1]
p=bytes(32)
rows=[]
for i,t in enumerate(ticks,1):
    p=hashlib.sha256(b'GA018'+p+struct.pack('>QQ',i,t)).digest()
    rows.append(f'{i} {t} {p.hex()}')
expected=pathlib.Path('witness-fixtures.txt').read_text()
assert expected == '\n'.join(rows)+'\n'
print('Python fixture parity PASS')
