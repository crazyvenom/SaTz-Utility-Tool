import pathlib, re, sqlite3, tomllib
p = pathlib.Path(__file__).resolve().parents[1]
assert tomllib.loads((p/'Cargo.toml').read_text())['package']['license']=='GPL-3.0-only'
ids = re.findall(r'^\| (\d+) \|', (p/'REQUIREMENTS.md').read_text(encoding='utf-8'), re.M)
assert list(map(int,ids)) == list(range(1,71))
for f in p.glob('*.md'):
    for link in re.findall(r'\]\(([^)]+)\)', f.read_text(encoding='utf-8')):
        if not link.startswith("https://"):
            assert (p/link).is_file(),link
for name in ('schema','journal'):
    db=sqlite3.connect(':memory:')
    for _ in range(2):
        db.executescript((p/(name+'.sql')).read_text())
    if name=='schema':
        assert db.execute('SELECT count(*) FROM retention').fetchone()==(6,)
        invalid='UPDATE retention SET days=0'
    else:
        invalid="INSERT INTO changes VALUES (1,'s','t','old','new','unknown',1,123)"
    try:
        db.execute(invalid)
    except sqlite3.IntegrityError:
        pass
    else:
        raise AssertionError(name)
print('70 decisions, links, manifest and two SQLite schemas validated')

# Navigation is bound to action strings. Catch accidental menu drift before CI.
actions=(p/'src/actions.rs').read_text(encoding='utf-8')
menu,handlers=actions.split('fn pick(',1)
handlers+=(p/'src/system.rs').read_text(encoding='utf-8')
labels=[t for row in re.findall(r'&\[([^\]\n]+)\]\)',menu) for t in re.findall('"([^"]+)"',row)]
assert len(labels)>55,len(labels)
for title in labels:
    assert f'"{title}"' in handlers or title in ('Recovery','NVIDIA sensors'),title
print(len(set(labels)), 'distinct panel commands checked for handler references')
for src in (p/'src').glob('*.rs'):
    modules=re.findall(r'^mod\s+(\w+)\s*\{',src.read_text(encoding='utf-8'),re.M)
    assert len(set(modules))==len(modules),src

# A missing axis implicitly centers independent Slint children in the window.
ui=(p/'src/ui.rs').read_text(encoding='utf-8')
for region in ('header','rail','content','profile-block'):
    assert re.search(rf'{region} := \w+ \{{\s*x: [^;]+;\s*y: [^;]+;',ui),f'{region} needs both anchors'
assert 'Boost\\nMy PC' not in ui, 'Do not elide a multiline button label'
