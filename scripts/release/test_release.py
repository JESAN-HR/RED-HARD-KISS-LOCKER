"""Exercise offline gates using synthetic bytes only."""
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase, main
from unittest.mock import patch
from manifest import ASSETS, SUMS, TAG, TITLE
from publish import verify_files, check_draft

class ReleaseGate(TestCase):
    def setUp(self):
        tmp=TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.folder=Path(tmp.name).resolve()
        self.hashes={}
        for n in sorted(set(ASSETS)-{SUMS}):
            (self.folder/n).write_bytes(n.encode())
            self.hashes[n]=sha256(n.encode()).hexdigest()
        manifest=''.join(h+'  '+n+'\n' for n,h in self.hashes.items()).encode()
        (self.folder/SUMS).write_bytes(manifest)
        self.hashes[SUMS]=sha256(manifest).hexdigest()

    def test_tampered_unlisted_and_symlink(self):
        verify_files(self.folder,self.hashes)
        path=self.folder/'debug.apk'
        path.write_bytes(b'fixture')
        with self.assertRaises(SystemExit): verify_files(self.folder,self.hashes)
        path.unlink()
        asset=self.folder/ASSETS[0]
        asset.write_bytes(b'changed')
        with self.assertRaises(SystemExit): verify_files(self.folder,self.hashes)
        asset.unlink()
        asset.symlink_to(self.folder/SUMS)
        with self.assertRaises(SystemExit): verify_files(self.folder,self.hashes)

    def test_draft(self):
        from manifest import NOTES
        assets=[dict(name=n,digest='sha256:'+h,state='uploaded') for n,h in self.hashes.items()]
        draft=dict(draft=True,prerelease=True,tag_name=TAG,name=TITLE,body=NOTES,assets=assets,id=1)
        record={'assets':self.hashes,'commit':'checked'}
        with patch('publish.PUBLIC',self.folder), patch('publish.matches',return_value=[draft]), \
                patch('publish.api',return_value={'object':{'sha':'checked'}}):
            self.assertEqual(check_draft(record),1)
            for key in ('draft','prerelease'):
                draft[key]=False
                with self.assertRaises(SystemExit): check_draft(record)
                draft[key]=True
            assets[0]['digest']=None
            with self.assertRaises(SystemExit): check_draft(record)

if __name__=='__main__':
    main()
