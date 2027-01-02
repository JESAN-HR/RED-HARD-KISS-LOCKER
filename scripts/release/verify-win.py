from pathlib import Path
import pefile,hashlib,sys,zipfile,zlib,struct,re,subprocess
import os
a=Path(os.environ.get('RHK_RELEASE_WORK','.tools/public-alpha'))
n='RED-HARD-KISS-LOCKER'
out=Path(os.environ.get('RHK_STAGE_DIR','dist/github-alpha'))/'private'/'WINDOWS'
exe=out/(n+'-PORTABLE.exe')
setup=out/(n+'-SETUP.exe')
zipf=out/(n+'-windows-x86_64.zip')
unpacked=a/'setup-contents'
allowed=set('advapi32.dll bcryptprimitives.dll combase.dll comctl32.dll dwmapi.dll gdi32.dll imm32.dll kernel32.dll msvcrt.dll ntdll.dll ole32.dll oleaut32.dll opengl32.dll propsys.dll shell32.dll shlwapi.dll uiautomationcore.dll user32.dll userenv.dll uxtheme.dll ws2_32.dll'.split())
assert set(out.iterdir())=={exe,setup,zipf}
with zipfile.ZipFile(zipf) as z:
 assert z.testzip() is None
 assert len(z.namelist())==len(set(z.namelist()))==8
 for f in (a/'portable-win'/n).iterdir():
  assert z.read(n+'/'+f.name)==f.read_bytes()
  if f.name!='README.txt':assert (unpacked/f.name).read_bytes()==f.read_bytes()
 assert z.read(n+'/'+exe.name)==exe.read_bytes()
 print('PASS portable ZIP CRC, 8 members, 7 common setup payload files identical')
assert (a/'win/red-hard-kiss-locker.exe').read_bytes()==exe.read_bytes()
assert b'https://jesan-hr.github.io/PORTFOLIO/' in exe.read_bytes()
assert 'BadCmd=' not in (a/'setup-list.txt').read_text()
ico=(a/'red-hard-kiss-locker.ico').read_bytes()
def ih(data):return hashlib.sha256(data).hexdigest()
original=set()
for i in range(7):
 length,off=struct.unpack_from('<II',ico,6+i*16+8)
 original.add(ih(ico[off:off+length]))
for f in (exe,unpacked/'rhk.exe',setup):
 pe=pefile.PE(str(f),fast_load=True)
 pe.parse_data_directories(directories=[pefile.DIRECTORY_ENTRY[x] for x in ['IMAGE_DIRECTORY_ENTRY_IMPORT','IMAGE_DIRECTORY_ENTRY_RESOURCE','IMAGE_DIRECTORY_ENTRY_DELAY_IMPORT']])
 assert pe.FILE_HEADER.Machine==0x8664 and pe.OPTIONAL_HEADER.Subsystem==(3 if f.name=='rhk.exe' else 2)
 assert pe.OPTIONAL_HEADER.DATA_DIRECTORY[4].Size==0
 imports={e.dll.decode().lower() for d in ('DIRECTORY_ENTRY_IMPORT','DIRECTORY_ENTRY_DELAY_IMPORT') for e in getattr(pe,d,[])}
 assert all(x in allowed or x.startswith('api-ms-win-') for x in imports),imports-allowed
 res={t.id:t for t in pe.DIRECTORY_ENTRY_RESOURCE.entries}
 assert {3,14,16}<=res.keys()
 bits=set()
 for t in res[3].directory.entries:
  e=t.directory.entries[0].data.struct
  bits.add(ih(pe.get_data(e.OffsetToData,e.Size)))
 assert bits==original
 data=next(s.entries for item in pe.FileInfo for e in item if e.Key==b'StringFileInfo' for s in e.StringTable)
 assert data[b'CompanyName']==b'MD. Habibur Rahman Jesan'
 assert data[b'FileVersion']==data[b'ProductVersion']==b'0.1.0-alpha'
 assert data[b'OriginalFilename'].decode()==f.name
 print('PASS',f.name,'PE x64, version, 7 project icons, unsigned, system imports',len(imports))
 assert b'/home/' not in f.read_bytes()
 if f!=setup:
  payloads={r.id:r.directory.entries[0].data.struct for r in res[10].directory.entries}
  for index,expected in [(101,Path('DISCLAIMER.md')),(102,Path('LICENSE')),(103,a/'RUST-NOTICES.txt')]:
   r=payloads[index]
   assert pe.get_data(r.OffsetToData,r.Size)==expected.read_bytes()
 if f==setup:
  r=res[24].directory.entries[0].directory.entries[0].data.struct
  assert b'asInvoker' in pe.get_data(r.OffsetToData,r.Size)
  data=f.read_bytes()
  assert zlib.crc32(data[512:-4])==struct.unpack('<I',data[-4:])[0]
  print('PASS setup asInvoker and native NSIS CRC32')
script=(a/'setup.nsi').read_text()
assert 'Section /o "Desktop shortcut"' in script and 'WriteUninstaller' in script
assert 'SetRegView 64' in script and 'WriteRegStr HKCU' in script
assert 'RMDir /r' not in script and '*' not in script and all(s not in script.lower() for s in ['.rhk','.vault','appdata\\roaming','hklm'])
assert 'Section /o "Start KISS at sign-in' in script and '--guard-at-sign-in' in script
assert 'Delete "$SMSTARTUP' in script and 'GuardShortcut' in script
assert 'DeleteRegKey HKCU' in script
print('PASS NSIS script checks, per-user uninstall registration, optional shortcut and no recursive removal')

assert (unpacked/'NSIS-NOTICES.txt').read_bytes()==(a/'NSIS-NOTICES.txt').read_bytes()
