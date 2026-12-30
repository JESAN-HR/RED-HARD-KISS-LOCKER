"""Offline by default. Draft and publication each require a separate owner action."""
import argparse
import hashlib
import json
import os
import shutil
import subprocess
import urllib.request
from pathlib import Path

from manifest import (ASSETS, DOWNLOAD, NOTES, PRIVATE, PUBLIC, REPO, ROOT, SUMS, TAG,
                      TITLE, check_origin, git, require)

def hashed(stream):
    return hashlib.file_digest(stream,'sha256').hexdigest()

def verify_files(folder, hashes):
    require(folder.resolve()==folder and set(hashes)==set(ASSETS)=={p.name for p in folder.iterdir()},
            'Unexpected or missing release file')
    for name in ASSETS:
        p=folder/name
        require(p.is_file() and not p.is_symlink(),name)
        with p.open('rb') as stream:
            require(hashed(stream)==hashes[name],'Changed file '+name)
    expected=''.join(hashes[name]+'  '+name+'\n' for name in sorted(set(ASSETS)-{SUMS}))
    require((folder/SUMS).read_text()==expected,'Incorrect checksum coverage')

def local():
    check_origin()
    record=json.loads((PRIVATE/'reviewed-inputs.json').read_text())
    require(record['repo']==REPO and record['tag']==TAG,'Unexpected release identity')
    require(git('branch','--show-current')=='main' and not git('status','--porcelain'),'Expected clean main')
    require(record['commit']==git('rev-parse','HEAD') and record['tree']==git('rev-parse','HEAD^{tree}'),
            'Reviewed commit or tree changed')
    require(not git('tag','--list',TAG),'Local tag already exists. Inspect before continuing.')
    verify_files(PUBLIC,record['assets'])
    require((PUBLIC/NOTES).read_bytes()==(ROOT/'docs'/NOTES).read_bytes(),'Notes differ')
    return record

def gh(*args):
    return subprocess.check_output(['gh',*args],text=True)

def api(endpoint='',*args):
    return json.loads(gh('api','--hostname','github.com','repos/'+REPO+endpoint,*args))

def matches():
    pages=api('/releases?per_page=100','--paginate','--slurp')
    return [r for page in pages for r in page if r['tag_name']==TAG or r['name']==TITLE]

def check_draft(record):
    releases=matches()
    require(len(releases)==1,'Expected one matching draft')
    r=releases[0]
    require(r['draft'] and r['prerelease'] and r['tag_name']==TAG and r['name']==TITLE,
            'Expected the reviewed draft pre-release')
    require((r['body'] or '').strip().replace('\r\n','\n')==(PUBLIC/NOTES).read_text().strip(),'Draft notes changed')
    require(len(r['assets'])==len(ASSETS) and
            {a['name']:a.get('digest') for a in r['assets'] if a['state']=='uploaded'}==
            {n:'sha256:'+h for n,h in record['assets'].items()},'Remote asset names, state or digests differ')
    require(api('/git/ref/tags/'+TAG)['object']['sha']==record['commit'],'Tag target differs')
    return r['id']

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    actions=parser.add_mutually_exclusive_group()
    actions.add_argument('--draft',action='store_true',help='Owner-approved remote tag and draft creation')
    actions.add_argument('--publish',action='store_true',help='Separately approved final publication')
    args=parser.parse_args()
    os.chdir(ROOT)
    record=local()
    commit=record['commit']
    print(REPO,TAG,commit)
    for n,h in record['assets'].items():
        print(h, n)
    if not (args.draft or args.publish):
        print('PASS offline dry run. No remote state checked or changed.')
        print('After approval, push the exact commit to main and use --draft. Review the draft before --publish.')
        return
    require(shutil.which('gh'),'Install and authenticate GitHub CLI first')
    os.environ.update(GH_HOST='github.com',GH_PROMPT_DISABLED='1',GH_NO_UPDATE_NOTIFIER='1')
    os.environ.pop('GH_DEBUG',None)
    repo=api()
    require(repo['full_name']==REPO and repo['permissions'].get('push') and not repo['archived'],'Check repository and permissions')
    require(api('/git/ref/heads/main')['object']['sha']==commit,'Remote main must equal the reviewed commit')
    if args.draft:
        conflicts=matches()
        if conflicts:
            for r in conflicts:
                print('Existing release',r['id'],'draft',r['draft'],'prerelease',r['prerelease'])
            raise SystemExit('Refusing to overwrite a release')
        require(not git('ls-remote','--refs','origin','refs/tags/'+TAG),'Remote tag already exists')
        api('/git/refs','--method','POST','-f','ref=refs/tags/'+TAG,'-f','sha='+commit)
        require(api('/git/ref/tags/'+TAG)['object']['sha']==commit,'Unexpected tag')
        gh('release','create',TAG,'--repo',REPO,'--draft','--prerelease','--verify-tag',
           '--title',TITLE,'--notes-file',str(PUBLIC/NOTES),*[str(PUBLIC/n) for n in ASSETS])
        print('Verified draft',check_draft(record),'Publication requires separate owner approval.')
        return
    require(repo['visibility']=='public','Repository visibility must be reviewed separately')
    identifier=check_draft(record)
    released=api('/releases/'+str(identifier),'--method','PATCH','-F','draft=false','-F','prerelease=true','-f','make_latest=false')
    require(not released['draft'] and released['prerelease'] and released['tag_name']==TAG,'Unexpected published state')
    for name in ASSETS:
        with urllib.request.urlopen(DOWNLOAD+name,timeout=90) as stream:
            require(hashed(stream)==record['assets'][name],'Public digest mismatch '+name)
        print('PASS public download',name)

if __name__=='__main__':
    main()
