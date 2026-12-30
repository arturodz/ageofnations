"""Writes THIRD_PARTY.txt, the licence texts of every library built into the game: python3 tools/licences.py"""
import collections, glob, json, os, subprocess
root = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
meta = json.loads(subprocess.check_output(['cargo', 'metadata', '--format-version', '1', '--locked'], cwd=root))
texts, bare = collections.defaultdict(list), []
for p in sorted(meta['packages'], key=lambda p: (p['name'], p['version'])):
    if not p['source']: continue
    name = f"{p['name']} {p['version']} ({p['license']})"
    here = os.path.dirname(p['manifest_path'])
    files = sorted(f for k in ('LICEN[CS]E*', 'COPYING*', 'NOTICE*', 'UNLICENSE*') for f in glob.glob(os.path.join(here, k)) if os.path.isfile(f))
    if not files: bare.append(f"{name} {p['repository'] or ''}")
    for f in files: texts[open(f, encoding='utf-8', errors='replace').read().strip()].append(name)
with open(os.path.join(root, 'THIRD_PARTY.txt'), 'w') as out:
    out.write('Age of Nations is built with these libraries. Fonts: see assets/fonts/OFL.txt.\n\n')
    if bare: out.write('No licence text in the package; the licence it names is given in brackets:\n  ' + '\n  '.join(bare) + '\n\n')
    for text, names in texts.items(): out.write('=' * 80 + '\n' + '\n'.join(dict.fromkeys(names)) + '\n' + '-' * 80 + '\n' + text + '\n\n')
print(len(texts), 'texts,', len(bare), 'libraries without one')
