"""Move a spec's items to the context format: run once, with python3 -I, on a spec directory.

The `rationale` list of an item and the `context` list of a decision become the overview of the
item's context, in that order, joined by blank lines; the summary is left empty for `check` to
flag. A decision's options move out of `chosen` and `rejected` into `options`, keeping each
summary, so `chosen` keeps its key and reason and `rejected` keeps each reason. What an item means
is untouched, so no revision changes.
"""

import json
import sys
from pathlib import Path


def migrate(item):
    """Migrate one item in place; return whether it changed."""
    parts = item.pop("rationale", [])
    decision = "ruling" in item and "chosen" in item
    if decision and isinstance(item.get("context"), list):
        parts += item.pop("context")
    changed = bool(parts)
    if parts:
        context = item.setdefault("context", {})
        text = "\n\n".join(p.strip() for p in parts if p.strip())
        if context.get("overview"):
            text = context["overview"] + "\n\n" + text
        context["overview"] = text
    if decision and "summary" in item["chosen"]:
        chosen = item["chosen"]
        options = item.setdefault("options", {})
        options.setdefault(chosen["key"], {"summary": chosen.pop("summary")})
        reasons = {}
        for key, r in item.get("rejected", {}).items():
            options.setdefault(key, {"summary": r["summary"]})
            reasons[key] = r["because"]
        if reasons:
            item["rejected"] = reasons
        else:
            item.pop("rejected", None)
        changed = True
    return changed


def main(spec_dir):
    changed = 0
    for path in sorted(Path(spec_dir).rglob("*.json")):
        if "generated" in path.parts:
            continue
        data = json.loads(path.read_text())
        if not isinstance(data, dict):
            continue
        if path.parent.name == ".retired":
            items = list(data.get("items", {}).values())
        else:
            items = [data]
        if sum(migrate(i) for i in items if isinstance(i, dict)):
            path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n")
            changed += 1
    print(f"migrated {changed} files")


if __name__ == "__main__":
    main(sys.argv[1])
