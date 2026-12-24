#!/usr/bin/env python3
# Builds REPORT.md from report-parts/. usage: assemble-report.py [--check]
# Placeholders look like ⟦NAME⟧ and are filled from report-parts/values.txt (lines "NAME: text", continuation lines
# indented by two spaces). Fails if a placeholder or a TODO is left.
import re, sys, pathlib
root = pathlib.Path(__file__).resolve().parent.parent
parts = root / "report-parts"
values, name = {}, None
for line in (parts / "values.txt").read_text().splitlines():
    m = re.match(r"^([A-Z0-9]+): ?(.*)$", line)
    if m:
        name = m.group(1); values[name] = m.group(2)
    elif name is not None and (line.startswith("  ") or line == ""):
        values[name] += "\n" + line[2:] if line else "\n"
order = ["top.md", "never-attacked.md", "numbers.md", "decisions-intro.md", "decisions-shortlist.md", "for-you.md", "where.md"]
text = "\n".join((parts / f).read_text().rstrip("\n") + "\n" for f in order)
def fill(m):
    v = values.get(m.group(2))
    if v is None:
        return m.group(0)
    v = v.rstrip("\n")
    # inside a list item the continuation lines keep the item's indent
    pad = "  " if m.group(1).startswith(("- ", "  ")) else ""
    return m.group(1) + v.replace("\n", "\n" + pad)
text = re.sub(r"(?m)^(.*?)⟦([A-Z0-9]+)⟧", fill, text)
text = re.sub(r"(?m)^(.*?)⟦([A-Z0-9]+)⟧", fill, text)
left = sorted(set(re.findall(r"⟦[A-Z0-9]+⟧", text))) + (["TODO"] if "TODO" in text else [])
if left:
    print("left:", left)
    if "--preview" in sys.argv:
        (root / "REPORT.preview.md").write_text(text)
    sys.exit(1 if "--check" not in sys.argv and "--preview" not in sys.argv else 0)
(root / "REPORT.md").write_text(text)
print("REPORT.md written,", text.count("\n"), "lines")
