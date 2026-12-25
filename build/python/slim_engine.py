"""Makes the GTA VI engine of the packages smaller: no comments, no docstrings.

    python slim_engine.py <folder>

The code stays the same, line by line of what runs: it is compared with the
original, and a file that would differ is left alone. The license and credit
lines at the top of each file stay. The full sources are in poc/gta6/.
"""
import ast
import io
from pathlib import Path
import sys
import tokenize


def docstrings(tree):
    for node in ast.walk(tree):
        if isinstance(node, (ast.Module, ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef)) and node.body:
            first = node.body[0]
            if isinstance(first, ast.Expr) and isinstance(first.value, ast.Constant) and isinstance(first.value.value, str):
                yield node, first


def meaning(source):
    tree = ast.parse(source)
    for node, first in list(docstrings(tree)):
        first.value.value = ""
    return ast.dump(tree)


def slim(source):
    lines = source.splitlines(keepends=True)
    top = 0
    while top < len(lines) and lines[top].startswith("#"):
        top += 1
    cuts = [(first.lineno, first.col_offset, first.end_lineno, first.end_col_offset, '""') for _, first in docstrings(ast.parse(source))]
    strings = set()  # the lines inside a text of several lines: nothing is removed there
    for token in tokenize.generate_tokens(io.StringIO(source).readline):
        if token.type == tokenize.COMMENT and token.start[0] > top:
            cuts.append((*token.start, *token.end, ""))
        elif token.start[0] != token.end[0] and token.type not in (tokenize.NEWLINE, tokenize.NL):
            strings.update(range(token.start[0], token.end[0] + 1))
    raw = [line.encode("utf-8") for line in lines]
    for row, column, last, end, text in sorted(cuts, reverse=True):
        # ast counts bytes, tokenize counts characters.
        head, tail = lines[row - 1], lines[last - 1]
        start = head.encode("utf-8")[:column] if text else head[:column].encode("utf-8")
        rest = tail.encode("utf-8")[end:] if text else raw[last - 1][len(tail[:end].encode("utf-8")):]
        raw[row - 1] = (start if text else start.rstrip()) + text.encode() + rest
        for index in range(row, last):
            raw[index] = b""
        strings -= set(range(row, last + 1))
    kept = [line for index, line in enumerate(raw, 1) if index <= top or index in strings or line.strip()]
    return b"".join(kept).decode("utf-8")


def main(folder):
    before = after = 0
    for path in sorted(Path(folder).rglob("*.py")):
        source = path.read_text("utf-8")
        smaller = slim(source)
        same = meaning(source) == meaning(smaller)
        if not same:
            print(f"{path.name}: left as it is")
        before += len(source)
        after += len(smaller if same else source)
        if same:
            path.write_bytes(smaller.encode("utf-8"))
    print(f"GTA VI engine: {before / 1e6:.1f} -> {after / 1e6:.1f} MB before compression")


if __name__ == "__main__":
    main(sys.argv[1])
