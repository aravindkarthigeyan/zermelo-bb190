"""Download the published tables this repository compares against (they are not redistributed here)."""
import hashlib, urllib.request
BASE = 'https://raw.githubusercontent.com/elliotglazer/busy-beaver/78402c5a4662a36d6918b419610a24eda355a6c2/research-notes/'
FILES = {
    'Z191.tm': ('joint-routing-20261221/Z191.tm',
        'de20ddb7a3e20158d333336b5a184c5cdbcfd8aab775762e3da559f1da5916f8'),
    'Z191.word': ('joint-routing-20261221/Z191.word',
        '35cd9c22ace2bf55cd915eec8595de3b92c3bc91ed7f7539794a56d9653505c2'),
    'Z191.layout': ('joint-routing-20261221/Z191.layout',
        'af8f88f7816e73e1bef00b40943859ac734ad5f94b879801065569dbb861be93'),
    'PRA144.tm': ('pra144-20261221/machine.tm',
        '32bf762fc88e2088ad805bd6cadede9bca9be5af09c725e164116938d77d495e'),
    'PRA145.tm': ('pra145-20261221/machine.tm',
        'c8576df4e9f3b83f3e6270d54605b1b6dcf455468f9a0c36cbe2b615524ea165'),
}
for name, (path, want) in FILES.items():
    data = urllib.request.urlopen(BASE + path, timeout=60).read().replace(b'\r\n', b'\n')
    assert hashlib.sha256(data).hexdigest() == want, name + ': unexpected contents'
    with open('input/' + name, 'wb') as f: f.write(data)
    print('ok', name)
