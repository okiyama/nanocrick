"""Card-year rules, versions 1 to 5, written from rules-design.md, rules-specs.md, approval-life-*.md and mid-year-rule-{design,specs}.md alone.
Works on real 128-byte records and 64-byte slots.  See README."""
from .model import resume, Params, Refused, replay
from .v22b import Model22b as Model
from .model import statement_line, minimum_due, dom, civil, epoch_day
from . import records
from .invariants import Checker
