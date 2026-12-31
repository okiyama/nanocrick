"""Every row and console line that 9a6985a7...068c789d adds to RESULTS.md and README.md, looked up in the closing lane's logs."""
import re, subprocess, glob, sys
clone, L = sys.argv[1], sys.argv[2]
diff = lambda f: [l[1:] for l in subprocess.run(["git", "-C", clone, "diff", "9a6985a7...068c789d", "--", "gym/card-year/" + f], capture_output=True, text=True).stdout.splitlines() if l.startswith("+") and not l.startswith("+++")]
ok = bad = 0
def say(good, what):
    global ok, bad
    ok += good; bad += not good
    if not good: print("NOT FOUND:", what)
recorded = open(L + "/final/RESULTS-as-recorded.md").read()
for row in diff("RESULTS.md"):
    if not row.startswith("| 2026"): continue
    c = [x.strip() for x in row.strip("|").split("|")]
    m = re.match(r"`card-year attack (\S+) --scale (\S+)`", c[3])
    if m:
        t = open(f"{L}/final/{m[1]}-{m[2]}.txt").read(); nums = [x for x in c[4:9]]
        print(m[1], m[2], nums, "| log tail:", " / ".join(t.strip().splitlines()[-3:])[:230]); say(row in recorded, row)
    else:
        f = {"`card-year run --rules-version 3`": "jan3", "`card-year run --world year`": "year2", "`card-year run --world year --rules-version 3`": "year3"}.get(c[3], "year3k")
        t = open(f"{L}/final/{f}.txt").read()
        for x in [c[7].strip("`"), c[4] + " records", c[5] + " epochs"] + ([] if c[6] == "-" else [c[6] + " charged"]): say(x in t, (c[3], x, f))
logs = "\n".join(open(p, errors="replace").read() for p in sorted(glob.glob(L + "/reader/*.txt")))
flat = re.sub(r" +", " ", logs); block = False
for l in diff("README.md"):
    if l.startswith("```"): block = not block; continue
    if block and l != "…":
        q = re.sub(r" +", " ", l[2:] if l.startswith("$ ") else l).strip()
        if l.startswith("$ "): q = q.split(" -- ", 1)[1]
        say(q in flat, l)
print(ok, "found,", bad, "not found")
