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
