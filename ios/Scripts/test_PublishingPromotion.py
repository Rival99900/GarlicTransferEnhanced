import copy
import hashlib
import unittest
from PublishingPromotion import Promotion, exact_file, sha
from PublishingRehearsal import file_record

VERSION = "0.4.23"
NAME = "GarlicTransfer-iOS-0.4.23.ipa"
OLD = "GarlicTransfer-iOS-0.4.23-b381.ipa"
REF = {"type": "commit", "sha": "a"*40}
FILES = {NAME: (b"new IPA",None), NAME+".sha256": (b"checksum","SHA-256 checksum (build 385, run 300)"),
         "sideload-source.json": (b"new source",None),"altstore-source.json": (b"new source",None)}
DESC = "## v0.4.23\nLatest build: 385\n\n### Build 385\n- Updated\n\n<!-- garlic-source:"+"b"*40+" -->\n"
README = "# App\n\nNew release history\n"

class FakeGitHub:
    def __init__(self, existing=True):
        self.release = {"id": 1,"tag_name":"v0.4.23","name":"Old","body":"Old body","draft":False,
                        "prerelease":False,"immutable":False,"target_commitish":"a"*40} if existing else None
        self.tag = copy.deepcopy(REF) if existing else None
        self.inventory = {}
        self.next_id = 10
        self.text = "# App\n"
        self.readme_sha = "c"*40
        self.events = []
        self.fail = None
        if existing:
            for name, data, label in ((OLD,b"old IPA",None),(OLD+".sha256",b"old checksum","SHA-256 checksum (build 381, run 294)"),
                                      ("sideload-source.json",b"old source",None),("altstore-source.json",b"old source",None),("unrelated.txt",b"keep",None)):
                self.add(name,(data,label))
    def add(self,n,f):
        self.next_id+=1
        self.inventory[n] = dict(file_record(*f),id=self.next_id)
    def event(self,name):
        self.events.append(name)
        if self.fail == name:
            raise RuntimeError("Simulated lost response after write: "+name)
    def releases(self): return [copy.deepcopy(self.release)] if self.release else []
    def find(self,tag): return copy.deepcopy(self.release)
    def assets(self): return copy.deepcopy(self.inventory)
    def ref(self,tag): return copy.deepcopy(self.tag)
    def readme(self): return self.readme_sha,self.text
    def create_tag(self,tag,commit):
        assert self.tag is None
        self.tag={"type":"commit","sha":commit}
        self.event("create tag")
    def create_release(self,tag,commit,name,body,pre):
        assert self.release is None
        self.release={"id":2,"tag_name":tag,"name":name,"body":body,"draft":True,"prerelease":pre,
                      "immutable":False,"target_commitish":commit}
        self.event("create draft")
    def upload(self,name,file):
        assert name not in self.inventory
        self.add(name,file)
        self.event("upload "+name)
    def rename(self,asset,name):
        old=next(k for k,v in self.inventory.items() if v["id"]==asset["id"])
        assert name not in self.inventory
        self.inventory[name]=self.inventory.pop(old)
        self.event("rename "+name)
    def describe(self,name,body):
        self.release.update(name=name,body=body)
        self.event("description")
    def write_readme(self,old_sha,text):
        assert old_sha==self.readme_sha
        self.text=text
        self.readme_sha="d"*40
        self.event("README")
    def publish(self,pre):
        self.release["draft"]=False
        self.event("publish")
    def delete(self,asset):
        key=next(k for k,v in self.inventory.items() if v["id"]==asset["id"])
        # Every destructive operation must have a complete new release.
        assert all(exact_file(self.inventory.get(n),f) for n,f in FILES.items())
        assert self.text==README and not self.release["draft"]
        del self.inventory[key]
        self.event("delete "+key)

def fixture(existing=True):
    transport=FakeGitHub(existing)
    manifest={"tag":"v0.4.23","ipa":NAME,"source_run_id":"300","kind":"stable","source_sha":"b"*40,
              "version":VERSION,"build":"385","update_readme":True,"readme_sha":"c"*40,
              "release_snapshot":{"release":transport.find(""),"tag_ref":transport.ref(""),"assets":transport.assets()}}
    return transport,manifest

class PromotionTests(unittest.TestCase):
    def test_release_title_omits_build_number(self):
        for kind, expected in (("stable", "GarlicTransfer iOS 0.4.23"),
                               ("prerelease", "GarlicTransfer iOS 0.4.23 - Prerelease")):
            t,m=fixture(False)
            m["kind"]=kind
            tx=Promotion(t,m,FILES,DESC,README)
            self.assertEqual(tx.title,expected)
            self.assertIn("Latest build: 385",tx.body)
            self.assertEqual(tx.m["build"],"385")

    def test_new_and_replacement(self):
        for existing in (True,False):
            t,m=fixture(existing)
            tx=Promotion(t,m,FILES,DESC,README)
            tx.state()
            self.assertEqual(t.events,[])
            tx.promote()
            self.assertEqual(set(t.inventory),set(FILES)|({"unrelated.txt"} if existing else set()))
            self.assertFalse(t.release["draft"])
            self.assertEqual(t.tag,REF if existing else {"type":"commit","sha":"b"*40})
            events=len(t.events)
            tx.promote()
            self.assertEqual(len(t.events),events)

    def test_resume_after_every_committed_write(self):
        for existing in (True,False):
            base,m=fixture(existing)
            Promotion(base,m,FILES,DESC,README).promote()
            for action in base.events:
                with self.subTest(existing=existing,action=action):
                    t,m=fixture(existing)
                    t.fail=action
                    with self.assertRaises(RuntimeError):
                        Promotion(t,m,FILES,DESC,README).promote()
                    if existing and not action.startswith("delete "):
                        self.assertIn(OLD,t.inventory)
                        self.assertIn(OLD+".sha256",t.inventory)
                    t.fail=None
                    Promotion(t,m,FILES,DESC,README).promote()
                    self.assertEqual(set(t.inventory),set(FILES)|({"unrelated.txt"} if existing else set()))

    def test_concurrent_change_stops_without_writes(self):
        for change in ("readme","asset","tag","description"):
            t,m=fixture()
            if change=="readme": t.text="External edit";t.readme_sha="e"*40
            elif change=="asset": t.add("external.txt",(b"external",None))
            elif change=="tag": t.tag={"type":"commit","sha":"f"*40}
            else: t.release["body"]="External edit"
            with self.assertRaises(ValueError):
                Promotion(t,m,FILES,DESC,README).promote()
            self.assertEqual(t.events,[])

    def test_unconfirmed_new_pair_never_prunes(self):
        t,m=fixture()
        t.fail="upload "+NAME
        with self.assertRaises(RuntimeError):
            Promotion(t,m,FILES,DESC,README).promote()
        t.inventory[NAME]["digest"]="sha256:"+"0"*64
        t.fail=None
        with self.assertRaises(ValueError):
            Promotion(t,m,FILES,DESC,README).promote()
        self.assertIn(OLD,t.inventory)

    def test_read_only_transport_cannot_mutate(self):
        from PublishingPromotion import GitHubRelease
        with self.assertRaises(ValueError):
            GitHubRelease(writable=False).create_tag("v0.4.23","b"*40)
