import os
from pathlib import Path
import shutil
import xml.etree.ElementTree as ET
import gi
gi.require_version('GdkPixbuf','2.0')
from gi.repository import GdkPixbuf
from PIL import Image
a=Path(os.environ.get('RHK_RELEASE_WORK','.tools/public-alpha'))
n='RED-HARD-KISS-LOCKER'
name=n.lower()
v=ET.parse('android/app/src/main/res/drawable/lock.xml').getroot()
def attr(e,k,default='none'):return e.get('{http://schemas.android.com/apk/res/android}'+k,default)
assert attr(v,'viewportWidth')==attr(v,'viewportHeight')=='48'
svg=ET.Element('svg',{'xmlns':'http://www.w3.org/2000/svg','viewBox':'0 0 48 48','width':'256','height':'256'})
for p in v:
 ET.SubElement(svg,'path',{'d':attr(p,'pathData'),'fill':attr(p,'fillColor'),'stroke':attr(p,'strokeColor'),'stroke-width':attr(p,'strokeWidth','1')})
data=ET.tostring(svg,encoding='utf-8')
(a/(name+'.svg')).write_bytes(data)
gi.require_version('Rsvg','2.0')
from gi.repository import Rsvg
pix=Rsvg.Handle.new_from_data(data).get_pixbuf()
Image.frombytes('RGBA',(pix.get_width(),pix.get_height()),pix.get_pixels(),'raw','RGBA',pix.get_rowstride()).save(a/(name+'.png'))
im=Image.open(a/(name+'.png'))
ico=a/(name+'.ico')
sizes=[(s,s) for s in (16,24,32,48,64,128,256)]
im.save(ico,format='ICO',sizes=sizes)
assert Image.open(ico).ico.sizes()==set(sizes)
for exe,desc,orig in [('red-hard-kiss-locker','Encrypted vault and application launcher',n+'-PORTABLE.exe'),('rhk','Offline vault command line','rhk.exe')]:
 (a/(exe+'.rc')).write_text(f'''1 ICON "{ico.absolute()}"
101 RCDATA "{Path('DISCLAIMER.md').absolute()}"
102 RCDATA "{Path('LICENSE').absolute()}"
103 RCDATA "{(a/'RUST-NOTICES.txt').absolute()}"
1 VERSIONINFO
FILEVERSION 0,1,0,0
PRODUCTVERSION 0,1,0,0
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x2L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
  BLOCK "040904B0"
  BEGIN
   VALUE "CompanyName", "MD. Habibur Rahman Jesan\\0"
   VALUE "FileDescription", "{desc}\\0"
   VALUE "FileVersion", "0.1.0-alpha\\0"
   VALUE "InternalName", "{exe}\\0"
   VALUE "OriginalFilename", "{orig}\\0"
   VALUE "ProductName", "{n}\\0"
   VALUE "ProductVersion", "0.1.0-alpha\\0"
   VALUE "LegalCopyright", "RED-HARD-KISS-LOCKER contributors, GPLv3\\0"
  END
 END
 BLOCK "VarFileInfo"
 BEGIN
  VALUE "Translation", 0x0409, 1200
 END
END
''')
docs=a/'docs'
docs.mkdir(exist_ok=True)

for p in [Path('LICENSE'), Path('DISCLAIMER.md'), Path('crates/desktop/assets/LATO-LICENSE.txt'), Path('docs/DEPENDENCIES.md')]:
    shutil.copyfile(p,docs/p.name)
shutil.copyfile(a/'RUST-NOTICES.txt',docs/'THIRD-PARTY-NOTICES.txt')
