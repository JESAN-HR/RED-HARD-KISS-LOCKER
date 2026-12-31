"""Build a local attribution file from pinned, prefetched Cargo sources."""
from pathlib import Path
import json
import subprocess
import sys

def cargo(*args):
    return subprocess.check_output(['cargo', *args, '--locked','--offline'],text=True)

def packages(android=False):
    selected=set()
    targets=('aarch64-linux-android','x86_64-linux-android') if android else ('x86_64-unknown-linux-gnu','x86_64-pc-windows-gnu')
    app=['-p','locker-android'] if android else ['-p','locker','-p','red-hard-kiss-locker','-p','rhk-guard']
    for t in targets:
        tree=cargo('tree','--target',t,'--prefix','none','-e','normal,build','--format','{p}',*app)
        selected.update(tuple(row.split()[:2]) for row in tree.splitlines() if row.strip())
    metadata=json.loads(cargo('metadata','--format-version','1'))
    return [p for p in metadata['packages'] if p['source'] and (p['name'],'v'+p['version']) in selected]

def build(dest,android=False):
    pkgs=packages(android)
    text=['RED-HARD-KISS-LOCKER • Third-party software and notices',
          'The project is GPL-3.0-only. Third-party components retain their own licenses.',
          'This list includes build dependencies and target-specific alternatives. Where a crate offers Apache-2.0 or MIT, Apache-2.0 is available below. The Boost license for error-code also applies to clipboard-win.',
          'The unmodified option-ext sources are supplied with the release under MPL-2.0.',
          Path('docs/APACHE-2.0.txt').read_text()]
    if not android:
        text += [Path('crates/desktop/assets/LATO-LICENSE.txt').read_text(),
                 'egui default fonts include unmodified Ubuntu Light (Canonical Ltd), Hack, Noto Emoji and the emoji icon font. Font licenses follow with epaint_default_fonts.']
    for p in sorted(pkgs,key=lambda p:(p['name'],p['version'])):
        root=Path(p['manifest_path']).parent
        name=p['name']+' '+p['version']
        assert p['license'],name
        text.append('==== '+name+' | '+p['license']+' ====\n' + (p.get('repository') or 'https://crates.io/crates/'+p['name']))
        files=[f for f in root.iterdir() if f.is_file() and f.name.upper().startswith(('LICENSE','LICENCE','COPYING','NOTICE','UNLICENSE'))]
        if p['name']=='epaint_default_fonts':
            files.extend((root/'fonts').glob('*.txt'))
        if not files and 'Apache-2.0' not in p['license'] and p['name']!='clipboard-win':
            raise ValueError('Check missing license for '+name)
        for f in sorted(files):
            text.append(str(f.relative_to(root))+'\n'+f.read_text())
    dest.parent.mkdir(parents=True,exist_ok=True)
    dest.write_text('\n\n'.join(text)+'\n')
    print(len(pkgs),'packages in',dest)

if __name__=='__main__':
    build(Path(sys.argv[1]),'--android' in sys.argv[2:])
