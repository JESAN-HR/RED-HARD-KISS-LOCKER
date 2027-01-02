from pathlib import Path
import os,sys,hashlib,re,subprocess,zipfile,xml.etree.ElementTree as ET,struct,shutil,json
a=Path(os.environ.get('RHK_RELEASE_WORK','.tools/public-alpha'))
n='RED-HARD-KISS-LOCKER'
out=Path(os.environ.get('RHK_STAGE_DIR','dist/github-alpha'))/'private'/'ANDROID'
base=Path('android/app/build/outputs')
build=Path(os.environ['ANDROID_HOME'])/'build-tools/35.0.0'
abis=['arm64-v8a','x86_64']
def cmd(args):
 return subprocess.check_output(args,stderr=subprocess.STDOUT,text=True)
perm={'android.permission.USE_BIOMETRIC','org.rhk.locker.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION'}
for variant in ('Debug','Release'):
 suites=[ET.parse(p).getroot() for p in Path('android/app/build/test-results/test'+variant+'UnitTest').glob('TEST-*.xml')]
 assert sum(int(x.get('tests')) for x in suites)==23 and all(int(x.get(k))==0 for x in suites for k in ('failures','errors','skipped'))
 assert 'No issues found.' in Path('android/app/build/reports/lint-results-'+variant.lower()+'.txt').read_text()
 print('PASS',variant,23,'unit tests and lint')
for src,label in [('apk/debug/app-debug.apk','debug.apk'),('apk/release/app-release-unsigned.apk','release.apk'),('bundle/release/app-release.aab','release.aab')]:
 p=out/(n+'-'+label)
 shutil.copyfile(base/src,p)
 assert p.read_bytes()==(base/src).read_bytes()
 bundle=p.suffix=='.aab'
 debug=label.startswith('debug')

 pre='base/' if bundle else ''
 with zipfile.ZipFile(p) as z,p.open('rb') as raw:
  for doc in ['LICENSE','DISCLAIMER.md','docs/ANDROID-NOTICES.md','docs/APACHE-2.0.txt','RUST-NOTICES.txt']:
   local=Path('android/app/generated-notices')/doc if doc=='RUST-NOTICES.txt' else Path(doc)
   assert z.read(pre+'assets/'+doc)==local.read_bytes()
  assert any(b'https://jesan-hr.github.io/PORTFOLIO/' in z.read(f) for f in z.namelist() if f.endswith('.dex'))
  assert z.testzip() is None and len(set(z.namelist()))==len(z.namelist())
  assert not any(f.endswith(('.jks','.pem','.keystore','.p12','.rhk','.env')) for f in z.namelist())
  assert set(x for x in z.namelist() if x.endswith('.so'))=={pre+'lib/'+abi+'/liblocker_android.so' for abi in abis}
  assert ('base/dex/classes.dex' if bundle else 'classes.dex') in z.namelist()
  assert ('base/manifest/AndroidManifest.xml' if bundle else 'AndroidManifest.xml') in z.namelist()
  for abi in abis:
   so=Path('android/app/src/main/jniLibs')/abi/'liblocker_android.so'
   name=pre+'lib/'+abi+'/'+so.name
   assert z.read(name)==so.read_bytes() and b'/home/' not in z.read(name)
   hdr=cmd(['readelf','-lW',so])
   segments=[int(x.split()[-1],16) for x in hdr.splitlines() if x.strip().startswith('LOAD ')]
   assert segments and all(x==16384 for x in segments)
   assert 'Java_org_rhk_locker_Native_call' in cmd(['readelf','-Ws',so])
   assert ('AArch64' if abi=='arm64-v8a' else 'X86-64') in cmd(['readelf','-h',so])
   if not bundle:
    info=z.getinfo(name)
    raw.seek(info.header_offset+26)
    pos=info.header_offset+30+sum(struct.unpack('<HH',raw.read(4)))
    assert info.compress_type==0 and pos%16384==0
    print(label,abi,'uncompressed offset',pos)
 if bundle:
  assert 'jar is unsigned' in cmd(['jarsigner','-verify',p])
  b=['java','-jar',os.environ['BUNDLETOOL_JAR']] if 'BUNDLETOOL_JAR' in os.environ else ['bash','scripts/release/bundletool.sh']
  (a/'aab-validate.log').write_text(cmd([*b,'validate','--bundle='+str(p)]))
  root=ET.fromstring(cmd([*b,'dump','manifest','--module=base','--bundle='+str(p)]))
  assert 'PAGE_ALIGNMENT_16K' in cmd([*b,'dump','config','--bundle='+str(p)])
  ns='{http://schemas.android.com/apk/res/android}'
  assert root.attrib['package']=='org.rhk.locker'
  assert {x.get(ns+'name') for x in root.findall('uses-permission')}==perm
  assert root.find('application').get(ns+'allowBackup')=='false'
  assert root.find('application').get(ns+'debuggable','false')=='false'
  service=next(x for x in root.findall('application/service') if x.get(ns+'name')=='org.rhk.locker.GuardService')
  assert service.get(ns+'permission')=='android.permission.BIND_ACCESSIBILITY_SERVICE'
  assert any(x.get(ns+'name')=='org.rhk.locker.GuardActivity' and x.get(ns+'exported')=='false' for x in root.findall('application/activity'))
  print('PASS unsigned AAB, bundletool validation, 16K config, manifest, ABI, JNI, DEX and CRC')
 else:
  cmd([build/'zipalign','-c','-P','16','4',p])
  res=subprocess.run([build/'apksigner','verify','--verbose',p],capture_output=True,text=True)
  if debug:assert res.returncode==0 and 'APK Signature Scheme v2): true' in res.stdout
  else:assert res.returncode!=0 and 'DOES NOT VERIFY' in res.stderr and 'Missing META-INF/MANIFEST.MF' in res.stderr
  badging=cmd([build/'aapt','dump','badging',p])
  assert "package: name='org.rhk.locker' versionCode='2' versionName='0.1.1'" in badging
  assert ("application-debuggable" in badging)==debug
  assert "sdkVersion:'30'" in badging and "targetSdkVersion:'35'" in badging
  assert "launchable-activity: name='org.rhk.locker.MainActivity'" in badging
  assert set(re.findall("uses-permission: name='([^']+)'",badging))==perm
  print('PASS',label,'debug signed v2' if debug else 'unsigned','manifest, ABI, JNI, DEX, CRC and zipalign 16K')
 print(hashlib.sha256(p.read_bytes()).hexdigest(),p.name)
