"""python -m poc.gta6 inspect|apply|catalog|keys ...: one JSON line on the standard output."""
import json
import sys

from .editor import Problem, apply, catalog, inspect, keep_keys


def main(arguments):
    if arguments[0] == "catalog":
        return catalog()
    if arguments[0] == "inspect":
        return inspect(arguments[1], arguments[2])
    if arguments[0] == "apply":
        return apply(arguments[1], arguments[2], json.loads(sys.stdin.read() or "{}"))
    if arguments[0] == "keys":
        return keep_keys(arguments[1], arguments[2])
    raise Problem("poc.gta6 catalog | inspect <save> <keys> | apply <save> <keys> | keys <file> <keys>")


if __name__ == "__main__":
    try:
        answer = {"ok": True, "result": main(sys.argv[1:])}
    except Problem as problem:
        answer = {"ok": False, "error": str(problem)}
    sys.stdout.buffer.write(json.dumps(answer, separators=(",", ":"), ensure_ascii=True).encode() + b"\n")
