"""The templates call the version `PV`; the documents say 15. `fifteen` turns one into the other when a document is written."""
import re
WHOLE = (  # sentences that explained the placeholder, or that would read badly with a number put in
    ("**The number of this version is 15.** It is written in the title and in this paragraph and nowhere else. Every other text calls it `PV`, and every line that holds from it on says \"`PV` or higher\".",
     "**This is rules version 15.** It stands on version 8, and every line that holds from it on says \"15 or higher\"."),
    (', whose §1 has the number of the version, `PV`.', '.'),
    (', and payments that come back; its §1 has the number of the version, which every other text calls `PV`)', ', and payments that come back)'),
    ('`payments-design.md` (a place for each payment', '`payments-design.md` (rules version 15, a place for each payment'),
    ('Payments are completed by the version that every text calls `PV`:', 'Payments are completed by rules version 15 (`rules/payments-design.md`):'),
    (' (`../rules/payments-design.md`, whose §1 has the number `PV`)', ' (`../rules/payments-design.md`)'),
    ('**`PV`**, the version of `../rules/payments-design.md` (its §1 has the number), has', '**Version 15** (`../rules/payments-design.md`) has'),
    ('`PV` is the number of the version of `../rules/payments-design.md`, which stands in its §1, and `PLACES` its run parameter.', 'Rules version 15 is that of `../rules/payments-design.md`, and `PLACES` is its run parameter.'),
    ('`PV` is the number of the version of `../rules/payments-design.md`, which stands in its §1, and a *payment-place stream*', 'Version 15 is that of `../rules/payments-design.md`, and a *payment-place stream*'),
    ('`PV` is the number of the rules version of `../rules/payments-design.md` §1, and `PLACES` its run parameter.', 'Rules version 15 is that of `../rules/payments-design.md`, and `PLACES` is its run parameter.'),
    ('`PV` is the number of the version of `../rules/payments-design.md` §1.', 'Rules version 15 is that of `../rules/payments-design.md`.'),
    ('`PV` is the number of the rules version of `../rules/payments-design.md` §1.', 'Rules version 15 is that of `../rules/payments-design.md`.'),
    ('`PV` is the number of the version of `payments-design.md` §1.', 'Rules version 15 is that of `payments-design.md`.'),
    ('`PV` is the number that `payments-design.md` §1 gives.', 'It is rules version 15 (`payments-design.md`).'),
    ('pub const RULES_VERSION_PLACES: u32; // PV: the number of ../rules/payments-design.md §1, in this one place', 'pub const RULES_VERSION_PLACES: u32 = 15;'),
    ('8, RULES_VERSION_PLACES]; // the last: §13.3', '8, RULES_VERSION_PLACES]; // the last is 15: §13.3'),
    ('`--rules-version` with the number `PV` makes', '`--rules-version 15` makes'),
    ('A manifest of `PV` has that number as its `rules_version`,', 'A manifest of version 15 has `rules_version = 15`,'),
    ('a kind of the version before `PV`', 'a kind of a version before 15'),
    ('and "`PV`" every run with `R >= PV`', 'and "version 15" every run with `R >= 15`'),
    ('at versions 2 up to the one before `PV`', 'at versions 2 to 14'),
    ('At versions 3 to the one before `PV`', 'At versions 3 to 14'),
    ('up to the version before `PV`', 'up to version 14'), ('Up to the version before `PV`', 'Up to version 14'),
    ('8 or `PV`; `PV`, the number of the version with a place for each payment', '8 or 15; 15, the version with a place for each payment'),
    ('with `PV` also 20', 'with 15 also 20'),
    ('| `PV` | version 8 and `payments-design.md`', '| 15 | version 8 and `payments-design.md`'),
    ('8, with these and interest; `PV`, with these', '8, with these and interest; 15, with these'),
    ('- `PV` is a version for', '- Version 15 is a version for'),
    ('and `--apply-rules` `PV` on a stream', 'and `--apply-rules 15` on a stream'), ('A manifest names `PV` in', 'A manifest names 15 in'),
    ('version 8 stream, stream of `PV`', 'version 8 stream, version 15 stream'),
    ('that holds at the version before holds at `PV`', 'that holds at version 14 holds at version 15'),
    ('payment numbers up to the version before, has', 'payment numbers up to version 14, has'),
    ('brought a dead letter up to the version before)', 'brought a dead letter up to version 14)'),
    ('ends before `PV`, and each', 'ends before version 15, and each'),
)
NUMBER = re.compile(r"((?:\bversions?(?: to)?|\bis|\bis not|=|<|>=|\bthan|\bbelow|`R`|\bnor|\bvalue|\bnumber|\b[78],? and|\b[78],? or|\|8\||set_rules_version\(|Rules::of\(|version`? is(?: not)?|return for) ?)(?:`PV`|\bPV\b)")


def fifteen(s):
    for a, b in WHOLE:
        s = s.replace(a, b)
    s = NUMBER.sub(r'\g<1>15', s)
    s = re.sub(r'(^|[.:] |\| |\*\*)`PV`', r'\1Version 15', s, flags=re.M)
    s = re.sub(r'`?\bPV\b`?', 'version 15', s)
    return s
