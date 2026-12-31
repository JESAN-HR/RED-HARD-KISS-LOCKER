"""Offline checks. Report file names only, never matching values."""
import hashlib
import re
import subprocess
from pathlib import Path
from manifest import ROOT, ASSETS, BLOB, RELEASE, DOWNLOAD, TITLE, require, git

PRIVATE = re.compile(rb"-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----|gh[pousr]_[a-zA-Z0-9]{30,}|github_pat_[A-Za-z0-9_]{40,}|(?:AKIA|ASIA)[A-Z0-9]{16}|https?://[^\s/@]+:[^\s/@]+@")
BAD_NAME = re.compile(r"(?i)(?:^|/)(?:\.env(?:$|[.])|\.tools/|\.git/|\.gradle/|local\.properties$)|\.(?:rhk|vault|jks|keystore|p12|pfx|pem|key|recovery|apk|aab|exe|dll|zip|deb|appimage)$|CODEX-PROMPT")
def inspect(name, data):
    require(not BAD_NAME.search(name), "Review file name "+name)
    require(not PRIVATE.search(data), "Review sensitive marker in "+name)
    home=str(Path.home()).encode()
    if len(home)>5:
        require(home+b'/' not in data, "Review local path in "+name)

def history():
    count=0
    for obj in git("rev-list","--objects","--all").splitlines():
        oid,_,name=obj.partition(' ')
        if not name or git('cat-file','-t',oid)!='blob':
            continue
        data=subprocess.check_output(['git','cat-file','blob',oid],cwd=ROOT)
        inspect(name,data)
        count+=1
    print("PASS", count,"historical blobs and paths")
    for path in git('ls-files','--cached','--others','--exclude-standard').splitlines():
        inspect(path,(ROOT/path).read_bytes())
    print("PASS proposed input markers")

def links():
    found=set()
    for filename in ['README.md','docs/RELEASE_NOTES.md']:
        text=(ROOT/filename).read_text()
        if filename.startswith("docs/"):
            require(text.splitlines()[0]=='# '+TITLE,"Release title")
        require(text.index('[!WARNING]') < text.index('## Downloads'), "Warning order")
        for url in re.findall(r'\]\(([^)]+)\)',text):
            if url.startswith(DOWNLOAD):
                require(url[len(DOWNLOAD):] in ASSETS,"Unapproved download "+url)
                found.add(url[len(DOWNLOAD):])
                continue
            if url in (RELEASE,"https://jesan-hr.github.io/PORTFOLIO/"):
                continue
            path,_,anchor=url.partition('#')
            if path.startswith(BLOB):
                file=ROOT/path[len(BLOB):]
            else:
                require('://' not in path,"Unpinned link "+url)
                file=(ROOT/filename).parent/path if path else ROOT/filename
            require(file.is_file() and file.resolve().is_relative_to(ROOT), "Invalid link "+url)
            if anchor:
                headers=re.findall(r'^#+ (.+)$',file.read_text(),re.M)
                require(anchor in [re.sub('[^a-z0-9 -]','',h.lower()).replace(' ','-') for h in headers], "Anchor "+url)
    require(found==set(ASSETS),"Missing download links "+str(set(ASSETS)-found))
    print("PASS exact release links,",len(found),"assets, local images and anchors")
if __name__=='__main__':
    history()
    links()
