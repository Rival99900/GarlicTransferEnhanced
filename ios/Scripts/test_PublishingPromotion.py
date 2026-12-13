import copy
import hashlib
import unittest
import subprocess
import tempfile
from pathlib import Path
from PublishingPromotion import Promotion, exact_file, sha, source_sync_plan, apply_source_sync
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
    def test_release_title_is_version_tag(self):
        for kind, expected in (("stable", "v0.4.23"),
                               ("prerelease", "v0.4.23-beta.1")):
            t,m=fixture(False)
            m["kind"]=kind
            m["tag"]=expected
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



class SourceSynchronizationTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        self.repo = self.root / "repo"
        self.repo.mkdir()
        self.git("init", "-b", "main")
        self.git("config", "user.name", "Fixture")
        self.git("config", "user.email", "fixture@example.invalid")
        self.git("config", "commit.gpgsign", "false")
        # Temporary repositories must not spawn background maintenance that
        # races TemporaryDirectory cleanup on macOS.
        self.git("config", "maintenance.auto", "false")
        self.git("config", "maintenance.autoDetach", "false")
        self.git("config", "gc.auto", "0")
        self.git("config", "gc.autoDetach", "false")
        (self.repo / "README.md").write_text("# App\n\nOriginal details\n\nKeep this section\n", encoding="utf-8")
        self.git("add", ".")
        self.git("commit", "-m", "base")
        self.git("checkout", "-b", "release-candidate")
        (self.repo / "README.md").write_text("# App\n\nUpdated details\n\nKeep this section\n", encoding="utf-8")
        (self.repo / "feature.txt").write_text("prepared feature", encoding="utf-8")
        self.git("add", ".")
        self.git("commit", "-m", "prepared")
        self.source = self.git("rev-parse", "HEAD").strip()
        self.git("checkout", "main")
        (self.repo / "README.md").write_text("# App\n\nOriginal details\n\nKeep this section\n\nMain-only notes\n", encoding="utf-8")
        (self.repo / "main-only.txt").write_text("preserve", encoding="utf-8")
        self.git("add", ".")
        self.git("commit", "-m", "main-only")
        self.head = self.git("rev-parse", "HEAD").strip()
        self.remote = self.root / "remote.git"
        self.git("clone", "--bare", str(self.repo), str(self.remote))
        self.git("--git-dir", str(self.remote), "config", "maintenance.auto", "false")
        self.git("--git-dir", str(self.remote), "config", "maintenance.autoDetach", "false")
        self.git("--git-dir", str(self.remote), "config", "gc.auto", "0")
        self.git("--git-dir", str(self.remote), "config", "gc.autoDetach", "false")
        self.git("remote", "add", "origin", str(self.remote))
        self.manifest = {"source_sha": self.source, "source_run_id": "300", "tag": "v0.4.23",
                         "readme_sha": self.git("rev-parse", "HEAD:README.md").strip(),
                         "update_readme": True}

    def git(self, *args):
        result = subprocess.run(["git", *args], cwd=self.repo, capture_output=True)
        if result.returncode != 0:
            raise ValueError("Git operation failed")
        return result.stdout.decode("utf-8")

    def plan(self, head=None, candidate=None):
        return source_sync_plan(self.manifest, DESC, README, head or self.head,
                                candidate or self.source, self.git)

    def test_clean_merge_preserves_both_branches_and_resumes(self):
        adjusted, readme, merge = self.plan()
        self.assertIsNotNone(merge)
        self.assertIn("Updated details", readme)
        self.assertIn("Main-only notes", readme)
        self.assertIn(DESC.strip(), readme)
        self.assertEqual(self.git("ls-remote", "origin", "refs/heads/main").split()[0], self.head)
        apply_source_sync(merge, self.git)
        actual = self.git("ls-remote", "origin", "refs/heads/main").split()[0]
        self.assertEqual(self.git("show", actual + ":main-only.txt"), "preserve")
        self.assertEqual(self.git("show", actual + ":feature.txt"), "prepared feature")
        self.assertEqual(self.git("show", "-s", "--format=%P", actual).split(), [self.head,self.source])
        self.assertEqual(self.plan(head=actual), (adjusted,readme,None))

    def test_unrelated_candidate_and_readme_change_fail_closed(self):
        with self.assertRaises(ValueError):
            self.plan(candidate=self.head)
        self.manifest["readme_sha"] = "0"*40
        with self.assertRaises(ValueError):
            self.plan()
        self.assertEqual(self.git("ls-remote", "origin", "refs/heads/main").split()[0], self.head)

    def test_merge_conflict_does_not_move_main(self):
        (self.repo / "README.md").write_text("# App\n\nConflicting details\n\nKeep this section\n", encoding="utf-8")
        self.git("add", "README.md")
        self.git("commit", "-m", "conflict")
        conflicting = self.git("rev-parse", "HEAD").strip()
        self.manifest["readme_sha"] = self.git("rev-parse", "HEAD:README.md").strip()
        with self.assertRaises(ValueError):
            self.plan(head=conflicting)
        self.assertEqual(self.git("ls-remote", "origin", "refs/heads/main").split()[0], self.head)

    def test_main_advance_rejects_stale_merge(self):
        _, _, merge = self.plan()
        (self.repo / "later.txt").write_text("later", encoding="utf-8")
        self.git("add", ".")
        self.git("commit", "-m", "later")
        self.git("push", "origin", "main")
        with self.assertRaises(ValueError):
            apply_source_sync(merge, self.git)
        self.assertEqual(self.git("ls-remote", "origin", "refs/heads/main").split()[0],
                         self.git("rev-parse", "HEAD").strip())
