"""Build portable archives without settings, local paths, recovery files or caches."""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile
import zipfile

name = 'RED-HARD-KISS-LOCKER'
dist = Path('dist')
dist.mkdir(exist_ok=True)
platforms = sys.argv[1:] or ['linux','windows','android']
metadata = json.loads(subprocess.check_output(['cargo','metadata','--locked','--offline','--format-version','1']))
packages = sorted((p for p in metadata['packages'] if p['source']),key=lambda p:p['name'])
with open('docs/DEPENDENCIES.md','w') as inventory:
    inventory.write('# Dependency inventory\n\nAll Cargo.lock registry entries, including target-specific and development dependencies. SPDX expressions come from Cargo metadata. The portable archives include available license and notice texts. Review redistribution terms before publishing.\n\n')
    inventory.write('The Android application also uses AndroidX Activity and Compose (Apache-2.0), Kotlin (Apache-2.0), Gradle (Apache-2.0) and JUnit 4 (EPL-1.0, tests). See android/app/build.gradle and the Gradle debugRuntimeClasspath dependency report. System SDKs, the Android runtime and operating system libraries are external prerequisites.\n\n')
    inventory.write('Desktop builds embed Lato Regular and Bold by Łukasz Dziedzic under SIL OFL 1.1. See LATO-LICENSE.txt in the package or crates/desktop/assets in the source.\n\n')
    inventory.write('| Crate | Version | License |\n|---|---|---|\n')
    for p in packages:
        inventory.write(f"| {p['name']} | {p['version']} | {p['license'] or 'See upstream license file'} |\n")
with tempfile.TemporaryDirectory() as tmp:
    root=Path(tmp)/name
    root.mkdir()
    for file in ['LICENSE','crates/desktop/assets/LATO-LICENSE.txt','docs/DEPENDENCIES.md','README.md']:
        shutil.copyfile(file,root/Path(file).name)
    for p in packages:
        src=Path(p['manifest_path']).parent
        for file in src.iterdir():
            if file.name.upper().startswith(('LICENSE','COPYING','NOTICE','UNLICENSE')) and file.is_file() and not file.is_symlink():
                target=root/'licenses'/(p['name']+'-'+p['version'])/file.name
                target.parent.mkdir(exist_ok=True,parents=True)
                shutil.copyfile(file,target)
    if 'windows' in platforms:
        with zipfile.ZipFile(dist/(name+'-windows-x86_64.zip'),'w',zipfile.ZIP_DEFLATED) as archive:
            for file in sorted(root.rglob('*')):
                if file.is_file():archive.write(file,file.relative_to(tmp))
            for exe in ('rhk.exe','red-hard-kiss-locker.exe'):
                archive.write(Path('target/cross/x86_64-pc-windows-gnu/release')/exe,name+'/'+exe)
    if 'linux' in platforms:
        for exe in ('rhk','red-hard-kiss-locker'):
            shutil.copy(Path('target/release')/exe,root/exe)
        def scrub(info):
            info.uid=info.gid=0
            info.uname=info.gname=''
            return info
        with tarfile.open(dist/(name+'-linux-x86_64.tar.gz'),'w:gz') as archive:
            archive.add(root,arcname=name,filter=scrub)
    if 'android' in platforms:
        shutil.copyfile('android/app/build/outputs/apk/debug/app-debug.apk',dist/(name+'-android-debug.apk'))
with open(dist/'SHA256SUMS','w') as sums:
    for file in sorted(dist.glob(name+'-*')):
        if file.is_file():
            sums.write(hashlib.sha256(file.read_bytes()).hexdigest()+'  '+file.name+'\n')
