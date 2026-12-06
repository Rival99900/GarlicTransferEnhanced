"""Host tests for the opt-in tree validation and same-size write path."""
import ctypes
from pathlib import Path
import subprocess
import tempfile
import unittest

class Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp=tempfile.TemporaryDirectory()
        cls.addClassCleanup(cls.tmp.cleanup)
        path=Path(cls.tmp.name)
        c=path/"probe.c"
        c.write_text('#include "OriginalCowTree.h"\nint run(const char *a,const char *b,int p){return cow_tree(a,b,p);}\n')
        so=path/"probe.so"
        subprocess.run(["cc","-shared","-fPIC","-std=c11","-D_DEFAULT_SOURCE","-Wall","-Wextra","-Werror","-I",str(Path(__file__).parent),str(c),"-o",str(so)],check=True)
        cls.run_tree=ctypes.CDLL(str(so)).run
        cls.run_tree.argtypes=[ctypes.c_char_p,ctypes.c_char_p,ctypes.c_int]
        cls.run_tree.restype=ctypes.c_int
    def setUp(self):
        self.work=tempfile.TemporaryDirectory()
        self.addCleanup(self.work.cleanup)
        self.a,self.b=(Path(self.work.name)/n for n in ("input","mount"))
        for root in (self.a,self.b):
            (root/"sce_sys").mkdir(parents=True)
            (root/"sce_sys/keystone").write_bytes(b"key")
            (root/"sce_sys/param.sfo").write_bytes(b"virtual")
            (root/"slot").write_bytes(b"abc")
        (self.a/"chives.json").write_text("{}")
        (self.a/"PS5IMAGE").write_bytes(b"original")
    def check(self,phase):
        return self.run_tree(str(self.a).encode(),str(self.b).encode(),phase)
    def test_same_size_edit_and_readback(self):
        (self.a/"slot").write_bytes(b"xyz")
        self.assertEqual(self.check(0),0)
        self.assertEqual(self.check(2),-1)
        self.assertEqual(self.check(1),0)
        self.assertEqual(self.check(2),0)
        self.assertEqual((self.b/"slot").read_bytes(),b"xyz")
    def test_reject_resize_add_remove_and_system_change(self):
        (self.a/"slot").write_bytes(b"longer")
        self.assertEqual(self.check(0),-1)
        (self.a/"slot").write_bytes(b"abc")
        (self.b/"extra").touch()
        self.assertEqual(self.check(0),-1)
        (self.b/"extra").unlink()
        (self.a/"extra").touch()
        self.assertEqual(self.check(0),-1)
        (self.a/"extra").unlink()
        (self.a/"sce_sys/keystone").write_bytes(b"bad")
        self.assertEqual(self.check(0),-1)
    def test_reject_symlink(self):
        (self.a/"slot").unlink()
        (self.a/"slot").symlink_to(self.b/"slot")
        self.assertEqual(self.check(0),-1)
if __name__=="__main__":
    unittest.main()
