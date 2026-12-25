# sk-front-of-path

Commit `463002b` on `claude/sk-front-of-path` (from `origin/cc/card-year` 71529fc). One file:
`docs/intent/gym/card-year/decisions/front-of-path.md`. Draft only; nothing built, no cargo run, no inspector run.

## Recommendation

Model outcomes, not protocols: the generator plays each presentation and puts a keyed evidence value into the request,
and `card.edge` checks it in the pipeline. A wrong or contradictory presentation is declined; one without proof is judged
on credit and recorded as "claimed".

## The three questions that matter most

1. Is an outcome model with evidence deep enough for "swipe, tap or dip", with no card commands, kernel or
   authentication messages? Recommended: yes.
2. May the pipeline check a house-made keyed hash in the hot path, labelled neither EMV nor secure, instead of reading a
   flag set before it? Recommended: yes, cost measured. This departs from proposed house rule H9.
3. May a request without proof be approved on credit alone, recorded as "claimed"? Recommended: yes.

The draft has three more: landing order, a failed online authentication, and the bytes taken from other areas.

## Choices to know about

- H9 (check at the ingress boundary, hot path sees a flag) is not followed: a flag in the file cannot be wrong under attack.
- H8 lists "wallet token" as an entry mode. The draft does not: how a card was read and what was read are two facts.
- H9's 8-byte truncation is kept, and the draft says it is shorter than RFC 2104 section 5 recommends.
- H7 and H10 are reduced: no track data, and every swipe is the fallback because every card has a chip.
- Proposed place: after stand-in and the life of an approval, before disputes and tokens. The parent has it in area 10.

## Bytes, for whoever reconciles the drafts

Payload `20..32` of the authorization legs (held for stand-in, whose draft uses `16..20`), APPROVAL byte `1` (held for the
life of an approval, whose draft leaves it free), scratch byte 0, one response code. sk-tokens-vcn and sk-wire-edge had
written no file when this was committed, so they were not checked for collisions. Existing collision, not from this
draft: the stand-in and mid-year-rule drafts both name response code 5.

## Sources tried on 25 December 2026

| Source | Result | SHA-256 of what was served |
|---|---|---|
| Secure Payment Confirmation | opened, section 9.1 read | 1b13e6f2e324e06e24f7cd5ee4d9dbbc65701ab98196745eb06b00b07673e22c |
| Payment Request API | opened, scope read | 38b1e0c5cfc243ac5c2384b48bde65583589a5340fceef1a00486bde57551e8b |
| RFC 2104 | opened, section 5 read | 64d5245a9101929025336e470e3737f118704001249d503c85a86e19fe9fbb01 |
| RFC 4231 | fetched; only searched for truncation | 72178527ce93500e730bc8eb182b857e583096d652b64ece0879c52ba1df973b |
| moov-io/ftdc-from-tap-to-auth | cloned at ba03058; READMEs and parts of terminal and issuer read | - |
| ISO 20022 cain.001 schema | not opened: 403, "site off-line" page | - |
| Mastercard Transaction Processing Rules | not opened: 403, access denied | - |
| EMV Books, EMV 3-D Secure | not attempted (terms click-through); Julian would have to download them | - |

The parent's registry (section 8) still grades Payment Request "not opened" and lacks the other opened sources. It was
not edited.

## Breaks

None found; nothing was run.
