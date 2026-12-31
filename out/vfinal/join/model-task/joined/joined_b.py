"""Model B of rules versions 1 to 7 and of a changed year, joined of the authors' B models.

A card of version 7 is version 6's card (../stand-in/standin_b.py) around version 7's (../approval-parts/parts_b.py): in settlement
the network's approval is shown to the inner card as an approval of the issuer when it is advised and as one without its record leg
when it is not, and the inner card says what the slot is after the step. Both cards translate records on their way in, and one
translation must not meet the other: a REVERSAL travels as an AUTH_RECORD, whose bytes 80 to 83 version 6 would cut out as an
answer time (LIFE-047). A changed year is ../year-change/change_b.py with these cards."""
import os
import sys
from dataclasses import dataclass, replace
sys.path[:0] = [os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', d) for d in ('approval-parts', 'year-change', 'stand-in')]
import change_b
import parts_b
import standin_b
from standin_b import Refused  # noqa: F401


@dataclass
class Params(change_b.Params):
    rules_version: int = 7
    run_tag: int = 1


class Card(standin_b.Card, parts_b.Card):
    def __init__(self, p):
        if p.rules_version == 7:
            standin_b.Card(replace(p, rules_version=6))     # LIFE-040: refuses what version 6 refuses
        super().__init__(p)

    def app_ok(self, rec, ts, dom_id, cat, val, sec, flags):
        if self.R >= 7 and self.held and self.held[2] == 8:
            self.advice = False
            return super(standin_b.Card, self).app_ok(rec, ts, dom_id, cat, val, sec, flags)
        return super().app_ok(rec, ts, dom_id, cat, val, sec, flags)


class Year(change_b.Year):
    card = Card

    def __init__(self, p):
        if p.rules_version != 7:
            super().__init__(p)                             # judges the pair, the tags and the epoch
        elif p.prior_version:
            raise Refused('no change to version 7 is defined')
        self.p, self.books = p, False
        self.now = self.new = self.card(replace(p, prior_version=0))
        if p.prior_version:
            self.now = self.card(replace(p, prior_version=0, rules_version=p.prior_version, run_tag=p.prior_tag))
        self.egress, self.dlq = [], []
