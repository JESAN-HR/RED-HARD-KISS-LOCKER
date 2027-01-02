"""Seal a local candidate. No uploads, tag changes, credentials or automatic discovery of assets."""
import io
import json
import os
import shutil
import stat
import sys
import subprocess
import tarfile
import tempfile
import tomllib
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

import audit
from manifest import (ASSETS, BUNDLE, DOWNLOAD, GUIDE, HELD, NAME, NOTES, NOTICES, PACKAGES,
                      PREFIX, PRIVATE, PUBLIC, REPO, ROOT, SOURCE, STAGE, SUMS, TAG,
                      check_origin, git, require)
from notices import packages
sys.path.insert(0, str(ROOT/'scripts'))
import source

WORK = ROOT/'.tools/public-alpha'
UPSTREAM = {
    'runtime/runtime.tar.gz':'21b78d2be9c81347880f0c8cb85cda890dc3d05c148e606f174acebb68aa364c',
    'upstream/fuse-3.15.0.tar.xz':'70589cfd5e1cff7ccd6ac91c86c01be340b227285c5e200baa284e401eea2ca0',
    'upstream/squashfuse-0.5.2.tar.gz':'db0238c5981dabbd80ee09ae15387f390091668ca060a7bc38047912491443d3'
}
SKIP = {'libloading-0.8.9/tests/nagisa32.dll','libloading-0.8.9/tests/nagisa64.dll',
        'rpassword-7.5.5/.envrc','rtoolbox-0.0.8/.envrc'}
CHECKS = {
    'deb':'Metadata, APT simulation, isolated dpkg install/demo/remove/reinstall, sentinel and virtual GUI',
    'appimage':'Pinned runtime, SquashFS, extraction CLI and GUI. Direct FUSE untested',
    'tar':'Full extraction, ELF checks, CLI, v1 recovery, JNI and virtual GUI',
    'winexe':'PE32+ x64, import allowlist, version, icon and embedded notices. No native run',
    'winzip':'ZIP CRC and 8 files, PE checks on both programs. No native run',
    'setup':'Native CRC and 7-Zip extraction, manifest, script and payload comparison',
    'debug':'V2 development certificate, lint, JVM, manifest, zipalign, 16 KiB ELF and both JNI libraries',
    'apk':'Non-debuggable, unsigned, lint, JVM, manifest, zipalign, 16 KiB ELF and both JNI libraries',
    'aab':'Unsigned, bundletool validation, manifest, both JNI libraries and 16 KiB configuration'
}

def digest(path):
    return sha256(path.read_bytes()).hexdigest()

def checksums(files):
    return ''.join(sha256(files[k]).hexdigest()+'  '+k+'\n' for k in sorted(files)).encode()

def put(z, name, data, mode=0o644):
    item=ZipInfo(name)
    item.create_system=3
    item.external_attr=(stat.S_IFREG | mode)<<16
    z.writestr(item,data,compress_type=ZIP_DEFLATED,compresslevel=6)

def clean_name(name):
    p=Path(name)
    require(name and not p.is_absolute() and '..' not in p.parts and '\\' not in name and p.as_posix()==name,name)

def add_dependency(z, path, expected, name):
    require(digest(path)==expected,"Dependency digest: "+name)
    filtered=name.removesuffix('.crate') in {x.split('/')[0] for x in SKIP}
    seen=set()
    with tarfile.open(path) as tar:
        for member in tar:
            clean_name(member.name)
            require(member.name not in seen and (member.isdir() or member.isfile()),member.name)
            seen.add(member.name)
            if member.isdir() or member.name in SKIP:
                continue
            data=tar.extractfile(member).read()
            # Locked WHATWG URL parser examples exercise userinfo syntax.
            if member.name in {'url-2.5.9/src/lib.rs','url-2.5.9/tests/setters_tests.json',
                               'url-2.5.9/tests/unit.rs','url-2.5.9/tests/urltestdata.json'}:
                audit.inspect(member.name,data.replace(b'://',b'___'))
            else:
                audit.inspect(member.name,data)
            if filtered:
                put(z,'corresponding-source/rust/'+member.name,data,member.mode & 0o777)
    if not filtered:
        put(z,'corresponding-source/'+('rust/' if name.endswith('.crate') else '')+name,path.read_bytes())

def source_zip(dest,files,head):
    handoff=PRIVATE/(NAME+'-SOURCE.zip')
    source.verify(handoff,files)
    locked={(p['name'],p['version']):p['checksum'] for p in tomllib.loads(Path('Cargo.lock').read_text())['package'] if 'checksum' in p}
    deps=packages()
    with ZipFile(dest,'w') as z, ZipFile(handoff) as src:
        for i in src.infolist():
            put(z,i.filename,src.read(i),stat.S_IMODE(i.external_attr>>16))
        put(z,'corresponding-source/REVISION.txt',(REPO+' '+head+'\nSee '+NAME+'/docs/RELEASE.md for rebuilding and relinking.\n').encode())
        for p in sorted(deps,key=lambda p:p['manifest_path']):
            root=Path(p['manifest_path']).parent
            f=root.parents[2]/'cache'/root.parent.name/(root.name+'.crate')
            add_dependency(z,f,locked[p['name'],p['version']],f.name)
        for name,value in UPSTREAM.items():
            add_dependency(z,WORK/name,value,name)
    with ZipFile(dest) as z:
        require(z.testzip() is None and len(z.infolist())==len(set(z.namelist())),"Source CRC or duplicates")
        for name,data,mode in files:
            require(z.read(NAME+'/'+name)==data and stat.S_IMODE(z.getinfo(NAME+'/'+name).external_attr>>16)==mode,name)
        print('PASS source ZIP,',len(files),'project files,',len(deps),'locked desktop dependencies, runtime and FUSE sources')

def bundle(dest):
    data={name:(dest/name).read_bytes() for _,name in PACKAGES.values()}
    for n in (NOTICES,NOTES,GUIDE):
        data[n]=(dest/n).read_bytes()
    for n in ('DISCLAIMER.md','LICENSE','KNOWN_ISSUES.md'):
        data[n]=Path(n).read_bytes()
    for doc in ('APP-LOCKS.md','RECOVERY.md','UNINSTALL.md','ARCHITECTURE.md','PLATFORMS.md','RELEASE.md',
                'ANDROID-SIGNING.md','ANDROID-NOTICES.md','RELEASE_NOTES.md','evidence/ubuntu.txt'):
        data['docs/'+doc]=Path('docs',doc).read_bytes()
    for n in ('APACHE-2.0.txt','APPIMAGE-NOTICES.txt'):
        data['docs/'+n]=Path('docs',n).read_bytes()
    data[SUMS]=checksums(data)
    with ZipFile(dest/BUNDLE,'w') as z:
        for n,b in sorted(data.items()):
            put(z,PREFIX+'/'+n,b,0o755 if n.endswith('.AppImage') else 0o644)
    with ZipFile(dest/BUNDLE) as z:
        require(z.testzip() is None and z.namelist()==[PREFIX+'/'+n for n in sorted(data)],'Bundle inventory or CRC')
        for n,b in data.items():
            require(z.read(PREFIX+'/'+n)==b,n)
    print('PASS public bundle,',len(data),'files, exact bytes and inner manifest')

def inventory(head,revision):
    records=json.loads((PRIVATE/'baseline.json').read_text())
    baseline={Path(x['original']).name:x for x in records}
    require(len(records)==len(baseline)==9,"Baseline inventory")
    fingerprint=(PRIVATE/'debug-fingerprint.txt').read_text().strip().split()[-1]
    require(len(fingerprint)==64 and bytes.fromhex(fingerprint),'Certificate fingerprint')
    rows=[]
    for key,(folder,name,*hold) in {**PACKAGES,**HELD}.items():
        old=baseline[name]
        path=PRIVATE/folder/name
        require(path.resolve()==path and path.is_file(),name)
        original=ROOT/'dist'/(NAME+'-v0.1.0-ALPHA')/folder/name
        require(old['original']==str(original.relative_to(ROOT)) and digest(original)==old['sha256'],'Baseline changed '+name)
        require(old['sha256']!=digest(path),'Stale artifact '+name)
        status,reason=hold or ['public','']
        rows.append(dict(name=name,original=old['original'],original_sha256=old['sha256'],
                         original_status='superseded',candidate=str(path.relative_to(ROOT)),
                         public_path=None if hold else str((PUBLIC/name).relative_to(ROOT)),
                         version='0.1.1 (Android code 2)' if folder=='ANDROID' else (subprocess.check_output(['dpkg-deb','-f',path,'Version'],text=True).strip() if key=='deb' else '0.1.0'),
                         architecture='arm64-v8a, x86_64' if folder=='ANDROID' else 'x86_64',
                         signing='development v2 SHA-256 '+fingerprint if key=='debug' else 'unsigned',
                         sha256=digest(path),size=path.stat().st_size,status=status,reason=reason,
                         verification=CHECKS[key],commit=head,implementation=revision))
    return rows

def main():
    os.chdir(ROOT)
    check_origin()
    require(git('branch','--show-current')=='main' and not git('status','--porcelain'),'Review and commit on clean local main first')
    head=git('rev-parse','HEAD')
    files=list(source.inputs())
    source.check(files)
    revision=source.snapshot(files)
    tracked={row.split('\t')[1]:row.split()[0] for row in git('ls-tree','-r',head).splitlines()}
    require(set(tracked)=={n for n,_,_ in files},'Git and allowlist differ')
    for n,data,mode in files:
        require(git('rev-parse',head+':'+n)==git('hash-object','--no-filters',n) and
                tracked[n]==('100755' if mode&0o111 else '100644'),n)
    require(revision in Path('docs/evidence/alpha.txt').read_text() and revision in Path('CODEX_REPORT.md').read_text(),'Implementation ID')
    audit.history()
    audit.links()
    rows=inventory(head,revision)
    PUBLIC.mkdir(exist_ok=True)
    require(PUBLIC.resolve()==PUBLIC and all(p.name in ASSETS and p.is_file() and not p.is_symlink() for p in PUBLIC.iterdir()),'Unexpected file in public')
    with tempfile.TemporaryDirectory(dir=STAGE) as temp:
        dest=Path(temp)
        for r in rows:
            if r['status']=='public':
                shutil.copy2(r['candidate'],dest/r['name'])
                require(digest(dest/r['name'])==r['sha256'],r['name'])
        shutil.copyfile(GUIDE,dest/GUIDE)
        shutil.copyfile('docs/'+NOTES,dest/NOTES)
        (dest/NOTICES).write_bytes((Path(os.environ.get('RHK_RELEASE_WORK',WORK))/'RUST-NOTICES.txt').read_bytes()+b'\n\n'+Path('docs/APPIMAGE-NOTICES.txt').read_bytes())
        source_zip(dest/SOURCE,files,head)
        bundle(dest)
        require({p.name for p in dest.iterdir()}==set(ASSETS)-{SUMS},'Asset inventory')
        (dest/SUMS).write_bytes(checksums({n:(dest/n).read_bytes() for n in ASSETS if n!=SUMS}))
        hashes={n:digest(dest/n) for n in ASSETS}
        for n in ASSETS:
            (dest/n).replace(PUBLIC/n)
    review=dict(repo=REPO,tag=TAG,commit=head,tree=git('rev-parse','HEAD^{tree}'),implementation=revision,assets=hashes)
    for name,obj in [('reviewed-inputs',review),('inventory',rows)]:
        (PRIVATE/(name+'.json')).write_text(json.dumps(obj,indent=2)+'\n')
    report=['# Local candidate inventory',TAG+' · '+head,'Superseded inputs remain in the original distribution. Remote publication and downloads are pending.']
    for r in rows:
        report += ['## '+r['name']+' · '+r['status'],r['version']+' · '+r['architecture']+' · '+r['signing'],
                   r['verification']+'. '+r['reason'],'Original `'+r['original']+'`  \n`'+r['original_sha256']+'`',
                   'Rebuild `'+r['candidate']+'`  \n`'+r['sha256']+'`']
        if r['public_path']:report.append('Public candidate `'+r['public_path']+'`')
    report+=['## Proposed asset links']+['- ['+n+']('+DOWNLOAD+n+')' for n in ASSETS]
    (PRIVATE/'inventory.md').write_text('\n\n'.join(report)+'\n')
    print('PASS verified nine updated candidates,',len(hashes),'public files at',head)

if __name__=='__main__':
    main()
