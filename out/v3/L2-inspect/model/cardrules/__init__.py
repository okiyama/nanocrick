"""Card-year rules, versions 1 to 3, written from rules-design.md and rules-specs.md alone.
Works on real 128-byte records and 64-byte slots.  See README."""
from .model import Params, Refused, Model, replay, statement_line, minimum_due, dom, civil, epoch_day
from . import records
from .invariants import Checker
