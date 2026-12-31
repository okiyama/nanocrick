"""Card-year rules, versions 1 to 5, written from rules-design.md, rules-specs.md, approval-life-*.md and mid-year-rule-{design,specs}.md alone.
Works on real 128-byte records and 64-byte slots.  See README."""
from .model import resume, Params, Refused, Model, replay, statement_line, minimum_due, dom, civil, epoch_day
from . import records
from . import v11
from . import v23
from .v11 import Book, D_
from .invariants import Checker
