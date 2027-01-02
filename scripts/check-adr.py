"""Check portable proposal structure and report literal evidence without accepting proposals."""
import json
from pathlib import Path

root = Path(__file__).resolve().parents[1]
folder = root / "docs" / "adr"
index = (folder / "README.md").read_text(encoding="utf-8")
files = sorted(folder.glob("*.json"))
if not files:
    raise ValueError("Missing ADR proposals")
matched = total = 0
for file in files:
    data = json.loads(file.read_text(encoding="utf-8"))
    proposal = data["proposal"]
    if data != {"format": "wrongstack-adr", "version": 1, "proposal": proposal}:
        raise ValueError(f"Unexpected envelope in {file.name}")
    if set(proposal) != {"title", "context", "decision", "alternatives", "consequences",
                         "constraints", "scope", "revisitWhen", "checks"}:
        raise ValueError(f"Unexpected proposal fields in {file.name}")
    if f"({file.name})" not in index or proposal["title"] not in index:
        raise ValueError(f"Missing index entry for {file.name}")
    ids = set()
    for check in proposal["checks"]:
        target = (root / check["path"]).resolve()
        name = target.relative_to(root).as_posix()
        if name != check["path"] or not any(name == p or name.startswith(p + "/") for p in proposal["scope"]):
            raise ValueError(f"Check outside proposal scope in {file.name}")
        if check["id"] in ids or check["kind"] != "contains_text" or not check["text"]:
            raise ValueError(f"Invalid literal check in {file.name}")
        ids.add(check["id"])
        total += 1
        if target.is_file() and check["text"] in target.read_text(encoding="utf-8"):
            matched += 1
        else:
            print(f"Review {file.name} / {check['id']} against {name}")
print(f"{len(files)} proposals, {matched}/{total} literals matched. Review status remains local.")
