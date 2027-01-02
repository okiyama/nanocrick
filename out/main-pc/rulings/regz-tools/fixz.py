#!/usr/bin/env python3
"""The record of every change made to the brief's parts after Regulation Z was read.
Run once: python3 fixz.py PARTS_DIR. Each entry replaces one whole line, found by its beginning,
or one exact piece of text. It stops if a piece is not found exactly once."""
import sys, os, io
P = sys.argv[1]
LINES = []   # (file, beginning of the line, new line)
TEXT = []    # (file, old piece, new piece)
def line(f, start, new): LINES.append((f, start, new))
def text(f, old, new): TEXT.append((f, old, new))
MARK = "*Read in the regulation's text*"

exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'fixz_data.py')).read())

files = {}
def get(f):
    if f not in files: files[f] = open(os.path.join(P, f), encoding='utf-8').read()
    return files[f]
for f, start, new in LINES:
    t = get(f).split('\n')
    hits = [i for i, l in enumerate(t) if l.startswith(start)]
    assert len(hits) == 1, (f, start, len(hits))
    t[hits[0]] = new
    files[f] = '\n'.join(t)
for f, old, new in TEXT:
    t = get(f)
    assert t.count(old) == 1, (f, old[:60], t.count(old))
    files[f] = t.replace(old, new)
for f, t in files.items():
    open(os.path.join(P, f), 'w', encoding='utf-8').write(t)
print('lines', len(LINES), 'pieces', len(TEXT), 'files', len(files))
