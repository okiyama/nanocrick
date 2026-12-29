"""Card-year rules, versions 1 to 4, written from rules-design.md, rules-specs.md, approval-life-design.md and approval-life-specs.md alone.
Works on real 128-byte records and 64-byte slots.  See README."""
from .model import Params, Refused, Model, replay, statement_line, minimum_due, dom, civil, epoch_day
from . import records
from .invariants import Checker
