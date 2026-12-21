"""Command line of the GarlicTransfer Enhanced save editors.

    python save-editors/run.py list
    python save-editors/run.py inspect <editor> <save folder or file>
    python save-editors/run.py apply <editor> <save folder or file>   (JSON changes on standard input)
    python save-editors/run.py catalog <editor>

Every answer is one JSON document on standard output:
{"ok": true, "result": ...} or {"ok": false, "error": "..."}.
"""
import importlib.util
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT))

from common import SaveError  # noqa: E402


def editors():
    with open(ROOT / "editors.json", encoding="utf-8") as handle:
        return json.load(handle)


def module(editor_id):
    for group in editors()["groups"]:
        for editor in group["editors"]:
            if editor["id"] == editor_id and editor.get("folder"):
                folder = ROOT / editor["folder"]
                sys.path.insert(0, str(folder))  # its own helpers (params.py...)
                spec = importlib.util.spec_from_file_location(f"save_editor_{editor_id.replace('-', '_')}", folder / "core.py")
                loaded = importlib.util.module_from_spec(spec)
                spec.loader.exec_module(loaded)
                loaded.FOLDER = folder
                return loaded
    raise SaveError(f"Unknown save editor: {editor_id}")


def main(argv):
    for stream in (sys.stdin, sys.stdout):
        if hasattr(stream, "reconfigure"):
            stream.reconfigure(encoding="utf-8")
    if not argv:
        raise SaveError(__doc__.strip())
    command = argv[0]
    if command == "list":
        return editors()
    if command == "inspect" and len(argv) == 3:
        return module(argv[1]).inspect(argv[2])
    if command == "apply" and len(argv) == 3:
        changes = json.loads(sys.stdin.read() or "{}")
        return module(argv[1]).apply(argv[2], changes)
    if command == "catalog" and len(argv) == 2:
        return module(argv[1]).catalog()
    raise SaveError(__doc__.strip())


if __name__ == "__main__":
    try:
        print(json.dumps({"ok": True, "result": main(sys.argv[1:])}, ensure_ascii=False))
    except SaveError as error:
        print(json.dumps({"ok": False, "error": str(error)}, ensure_ascii=False))
        sys.exit(2)
    except Exception as error:  # an unexpected format: say it plainly instead of a traceback
        print(json.dumps({"ok": False, "error": f"{type(error).__name__}: {error}"}, ensure_ascii=False))
        sys.exit(3)
