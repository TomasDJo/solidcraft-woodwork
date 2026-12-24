"""The plugin manifest, kept as manifest/plugin.json plus one file per entry (#465).

`load()` returns the assembled manifest as one dict, in the key order the package has.
`dump()` writes a part file: indent 2, one property per line, and an object inside a list
(a `oneOf` option, a slot, a condition) on one line, so git merges changes to two options.
"""
import json
from pathlib import Path

DIR = Path(__file__).resolve().parent.parent / "manifest"


def parse(path):
    """A part file as JSON; a malformed one fails naming the file, line and column."""
    path = Path(path)
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as e:
        raise SystemExit(f"{path}:{e.lineno}:{e.colno}: {e.msg}") from None


def load():
    manifest = parse(DIR / "plugin.json")
    names = (DIR / "entries.txt").read_text(encoding="utf-8").split()
    # "entries" stays in manifest/plugin.json as [] so it keeps its place among runtime's keys.
    manifest["runtime"]["entries"] = [parse(DIR / "entries" / name) for name in names]
    return manifest


def dump(value, depth=0):
    """`value` as text: objects one property per line, except inside a list (one line), lists
    of plain values on one line (one per line past 100 characters), lists with objects one element per line."""
    pad = "  " * (depth + 1)
    if isinstance(value, dict) and value:
        rows = [f"{pad}{json.dumps(k, ensure_ascii=False)}: {dump(v, depth + 1)}" for k, v in value.items()]
        return "{\n" + ",\n".join(rows) + "\n" + "  " * depth + "}"
    if isinstance(value, list) and any(isinstance(v, (dict, list)) for v in value):
        rows = [pad + json.dumps(v, ensure_ascii=False) if isinstance(v, dict) else pad + dump(v, depth + 1)
                for v in value]
        return "[\n" + ",\n".join(rows) + "\n" + "  " * depth + "]"
    text = json.dumps(value, ensure_ascii=False)
    if isinstance(value, list) and len(text) + len(pad) > 100:  # a long list of plain values: one per line
        return "[\n" + ",\n".join(pad + json.dumps(v, ensure_ascii=False) for v in value) + "\n" + "  " * depth + "]"
    return text
