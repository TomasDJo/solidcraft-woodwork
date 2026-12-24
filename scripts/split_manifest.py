"""One-off (#465): split a single plugin.json into manifest/plugin.json, manifest/entries/<name>.json
and manifest/entries.txt. Deterministic; rerun it on the latest plugin.json before merging.

    python scripts/split_manifest.py [path/to/plugin.json]   (default: plugin.json at the root)
"""
import json
import shutil
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import manifest  # noqa: E402


def main():
    source = Path(sys.argv[1]) if len(sys.argv) > 1 else manifest.DIR.parent / "plugin.json"
    whole = json.loads(source.read_text(encoding="utf-8"))
    entries = whole["runtime"]["entries"]
    names = [e["name"] for e in entries]
    assert len(set(names)) == len(names), "two entries share a name"
    shutil.rmtree(manifest.DIR / "entries", ignore_errors=True)
    (manifest.DIR / "entries").mkdir(parents=True)
    for entry in entries:
        (manifest.DIR / "entries" / f"{entry['name']}.json").write_text(
            manifest.dump(entry) + "\n", encoding="utf-8", newline="\n")
    (manifest.DIR / "entries.txt").write_text("".join(f"{n}.json\n" for n in names), encoding="utf-8", newline="\n")
    whole["runtime"]["entries"] = []
    (manifest.DIR / "plugin.json").write_text(manifest.dump(whole) + "\n", encoding="utf-8", newline="\n")
    assert manifest.load() == json.loads(source.read_text(encoding="utf-8")), "the split changed the manifest"
    print(f"{len(entries)} entries written to {manifest.DIR}")


main()
