# Existing requirement lines with another wording, against `ace46660`

Made by `changed_table.py` from the two trees. No marker changed.

### rules/rules-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| RULES-WIRE-124 | [x] | 6, 10 and ... and 12, then | 6, 10, 12 and ... and 20, then |
| RULES-WIRE-013 | [ ] | 6, 10 or ... or 12), in | 6, 10, 12 or ... or 20), in |
| RULES-AUTH-010 | [x] | addresses), the | addresses), and `NC-GYM-CARD-RULES-ENTRY-058` does not apply to it, the |
| RULES-INV-013 | [ ] | 6 or | 6 or higher, its byte 39 where it is 20 or |

### rules/stand-in-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| RULES-STANDIN-042 | [ ] | which `STANDIN-051` ... `STANDIN-051` does not apply is | which neither `STANDIN-051` ... `STANDIN-051` nor `NC-GYM-CARD-RULES-ENTRY-058` applies is |
| RULES-STANDIN-052 | [ ] | 6 or higher, when | 6 to 19, when |

### rules/mid-year-rule-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| RULES-LIMIT-020 | [ ] | `AUTH_DECIDE` record, with | `AUTH_DECIDE` record to which `NC-GYM-CARD-RULES-ENTRY-058` does not apply, with |
| RULES-LIMIT-047 | [ ] | account that | account to which `NC-GYM-CARD-RULES-ENTRY-058` does not apply that |

### rules/front-of-path-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| RULES-FRONT-040 | [ ] | 10 or higher, when | 10 to 19, when |
| RULES-FRONT-046 | [ ] | 10 or higher, when | 10 to 19, when |
| RULES-FRONT-048 | [ ] | 10 or higher, when | 10 to 19, when |

### engine/engine-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| ENGINE-OPS-011 | [x] | §2.4), then | §2.4), and `NC-GYM-CARD-ENGINE-OPS-149` does not drop it, then |
| ENGINE-OPS-013 | [x] | `card.network` | Where `R` is 19 or lower, `card.network` |
| ENGINE-OPS-087 | [ ] | below `network_next`, it | below `network_next` and that `NC-GYM-CARD-ENGINE-OPS-149` does not drop, it |
| ENGINE-TICK-042 | [ ] | 6 or higher, `Settlement` | 6 to 19, `Settlement` |
| ENGINE-RUN-144 | [x] | 6, 10 or ... or 12, `Options::apply_version` | 6, 10, 12 or ... or 20, `Options::apply_version` |
| ENGINE-RUN-145 | [x] | 6, 10 and ... and 12, then | 6, 10, 12 and ... and 20, then |
| ENGINE-RUN-146 | [x] | 6, 10 and ... and 12, then | 6, 10, 12 and ... and 20, then |
| ENGINE-RUN-148 | [x] | 6, 10 and ... and 12, then | 6, 10, 12 and ... and 20, then |
| ENGINE-RUN-036 | [x] | 6, 10 and ... and 12, then | 6, 10, 12 and ... and 20, then |
| ENGINE-OPS-109 | [ ] | 10 or higher, when | 10 to 19, when |
| ENGINE-OPS-112 | [ ] | 10 or higher, when | 10 to 19, when |
| ENGINE-OPS-129 | [ ] | 12 or higher, when | 12 to 19, when |
| ENGINE-OPS-130 | [ ] | 12 or higher, when | 12 to 19, when |
| ENGINE-OPS-131 | [ ] | 12 or higher, when | 12 to 19, when |
| ENGINE-TICK-047 | [ ] | 12 or higher, `Settlement` | 12 to 19, `Settlement` |

### rules/tokens-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| RULES-TOKEN-011 | [ ] | 12 or higher, when | 12 to 19, when |
| RULES-TOKEN-023 | [ ] | 12 or higher, the | 12 to 19, the |
| RULES-TOKEN-037 | [ ] | 12 or higher, when | 12 to 19, when |
| RULES-TOKEN-038 | [ ] | 12 or higher, when | 12 to 19, when |
| RULES-TOKEN-047 | [ ] | 12 or higher, when | 12 to 19, when |
| RULES-TOKEN-053 | [ ] | 12 or higher, the | 12 to 19, the |
| RULES-TOKEN-057 | [ ] | 12 or higher, when | 12 to 19, when |
| RULES-TOKEN-059 | [ ] | 12 or higher, when | 12 to 19, when |
| RULES-TOKEN-060 | [ ] | 12 or higher, the | 12 to 19, the |
| RULES-TOKEN-061 | [ ] | 12 or higher, when | 12 to 19, when |
| RULES-TOKEN-062 | [ ] | 12 or higher, when | 12 to 19, when |
| RULES-TOKEN-063 | [ ] | 12 or higher, when | 12 to 19, when |
| RULES-TOKEN-066 | [ ] | 12 or higher, when | 12 to 19, when |
| RULES-TOKEN-068 | [ ] | 12 or higher, when | 12 to 19, when |
| RULES-TOKEN-071 | [ ] | 12 or higher, when | 12 to 19, when |
| RULES-TOKEN-073 | [ ] | 12 or higher, when | 12 to 19, when |
| RULES-TOKEN-077 | [ ] | 12 or higher, when | 12 to 19, when |

### world/world-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| WORLD-005 | [x] | §2.8, §15.1 or ... or §16.1 the | §2.8, §15.1, §16.1 or ... or §17.1 the |
| WORLD-243 | [x] | 6, 10 and ... and 12, then | 6, 10, 12 and ... and 20, then |
| WORLD-244 | [x] | 6, 10 and ... and 12, an | 6, 10, 12 and ... and 20, an |
| WORLD-303 | [x] | 6, 10 or ... or 12, and ... 6, 10 or ... or 12, and ... 6, 10 or ... or 12, and | 6, 10, 12 or ... or 20, and ... 6, 10, 12 or ... or 20, and ... 6, 10, 12 or ... or 20, and |
| WORLD-304 | [x] | 6, 10 and ... and 12 an | 6, 10, 12 and ... and 20 an |
| WORLD-305 | [x] | 6, 10 and ... and 12, then | 6, 10, 12 and ... and 20, then |
| WORLD-344 | [x] | 6, 10 and ... and 12, an | 6, 10, 12 and ... and 20, an |
| WORLD-345 | [x] | 6, 10 or ... or 12 parameters | 6, 10, 12 or ... or 20 parameters |
| WORLD-346 | [x] | 6, 10 or ... or 12 parameters | 6, 10, 12 or ... or 20 parameters |
| WORLD-374 | [x] | 6, 10 and ... and 12, an | 6, 10, 12 and ... and 20, an |
| WORLD-375 | [x] | 6, 10 or ... or 12 parameters | 6, 10, 12 or ... or 20 parameters |
| WORLD-376 | [x] | 6, 10 or ... or 12 parameters | 6, 10, 12 or ... or 20 parameters |
| WORLD-377 | [x] | 6, 10 or ... or 12 parameters | 6, 10, 12 or ... or 20 parameters |
| WORLD-409 | [ ] | 6, 10 and ... and 12, an | 6, 10, 12 and ... and 20, an |
| WORLD-410 | [ ] | 6, 10 or ... or 12 have | 6, 10, 12 or ... or 20 have |
| WORLD-411 | [ ] | 6, 10 or ... or 12 have | 6, 10, 12 or ... or 20 have |
| WORLD-412 | [ ] | 6, 10 or ... or 12 whose | 6, 10, 12 or ... or 20 whose |
| WORLD-469 | [ ] | 6, 10 and ... and 12, an | 6, 10, 12 and ... and 20, an |
| WORLD-085 | [x] | 6, 10 or ... or 12), or | 6, 10, 12 or ... or 20), or |
| WORLD-088 | [x] | 6, 10 or ... or 12, and | 6, 10, 12 or ... or 20, and |
| WORLD-273 | [x] | 6, 10 or ... or 12, the | 6, 10, 12 or ... or 20, the |
| WORLD-276 | [x] | 6, 10 or ... or 12, the | 6, 10, 12 or ... or 20, the |
| WORLD-278 | [x] | 6, 10 and ... and 12 has | 6, 10, 12 and ... and 20 has |
| WORLD-279 | [x] | 6, 10 or ... or 12 lacks | 6, 10, 12 or ... or 20 lacks |
| WORLD-358 | [x] | 6, 10 or ... or 12, the | 6, 10, 12 or ... or 20, the |
| WORLD-359 | [x] | 6, 10 and ... and 12 has | 6, 10, 12 and ... and 20 has |
| WORLD-360 | [x] | 6, 10 or ... or 12 lacks | 6, 10, 12 or ... or 20 lacks |
| WORLD-361 | [x] | 6, 10 or ... or 12 manifest | 6, 10, 12 or ... or 20 manifest |
| WORLD-381 | [x] | 6, 10 or ... or 12, the | 6, 10, 12 or ... or 20, the |
| WORLD-382 | [x] | 6, 10 or ... or 12, the | 6, 10, 12 or ... or 20, the |
| WORLD-383 | [x] | 6, 10 and ... and 12 has | 6, 10, 12 and ... and 20 has |
| WORLD-384 | [x] | 6, 10 or ... or 12 lacks | 6, 10, 12 or ... or 20 lacks |
| WORLD-385 | [x] | 6, 10 or ... or 12 manifest | 6, 10, 12 or ... or 20 manifest |
| WORLD-423 | [ ] | 6, 10 or ... or 12, the | 6, 10, 12 or ... or 20, the |
| WORLD-424 | [ ] | 6, 10 or ... or 12, the | 6, 10, 12 or ... or 20, the |
| WORLD-425 | [ ] | 6, 10 nor ... nor 12 has | 6, 10, 12 nor ... nor 20 has |
| WORLD-426 | [ ] | 6, 10 or ... or 12 lacks | 6, 10, 12 or ... or 20 lacks |
| WORLD-427 | [ ] | 6, 10 or ... or 12 has | 6, 10, 12 or ... or 20 has |
| WORLD-429 | [ ] | 6, 10 or ... or 12, and | 6, 10, 12 or ... or 20, and |
| WORLD-499 | [ ] | 6, 10 nor ... nor 12 has | 6, 10, 12 nor ... nor 20 has |
| WORLD-500 | [ ] | 6, 10 or ... or 12 lacks | 6, 10, 12 or ... or 20 lacks |
| WORLD-503 | [ ] | 6, 10 or ... or 12, and | 6, 10, 12 or ... or 20, and |
| WORLD-280 | [x] | 6, 10 and ... and 12 and | 6, 10, 12 and ... and 20 and |
| WORLD-313 | [x] | 6, 10 and ... and 12. | 6, 10, 12 and ... and 20. |
| WORLD-325 | [x] | 6, 10 or ... or 12, then | 6, 10, 12 or ... or 20, then |
| WORLD-109 | [x] | 6, 10 or ... or 12, W21 ... 6, 10 or ... or 12, W22 ... is 10 or ... or 12 and ... is 12, that | 6, 10, 12 or ... or 20, W21 ... 6, 10, 12 or ... or 20, W22 ... is 10, 12 or ... or 20 and ... is 12 or 20, that |
| WORLD-113 | [x] | 6, 10 nor ... nor 12, if | 6, 10, 12 nor ... nor 20, if |
| WORLD-121 | [x] | 6, 10 nor ... nor 12, if | 6, 10, 12 nor ... nor 20, if |
| WORLD-128 | [x] | 6, 10 nor ... nor 12, if, | 6, 10, 12 nor ... nor 20, if, |
| WORLD-223 | [x] | 6, 10 nor ... nor 12, `world::check` | 6, 10, 12 nor ... nor 20, `world::check` |
| WORLD-225 | [x] | 6, 10 nor ... nor 12, when | 6, 10, 12 nor ... nor 20, when |
| WORLD-281 | [x] | 6, 10 or ... or 12 is | 6, 10, 12 or ... or 20 is |
| WORLD-282 | [x] | 6, 10 or ... or 12, the | 6, 10, 12 or ... or 20, the |
| WORLD-283 | [x] | 6, 10 or ... or 12, the | 6, 10, 12 or ... or 20, the |
| WORLD-284 | [x] | 6, 10 or ... or 12, a | 6, 10, 12 or ... or 20, a |
| WORLD-285 | [x] | 6, 10 or ... or 12, a | 6, 10, 12 or ... or 20, a |
| WORLD-286 | [x] | 6, 10 and ... and 12, `world::check` | 6, 10, 12 and ... and 20, `world::check` |
| WORLD-388 | [x] | 6, 10 or ... or 12, a | 6, 10, 12 or ... or 20, a |
| WORLD-389 | [x] | 6, 10 and ... and 12, where | 6, 10, 12 and ... and 20, where |
| WORLD-437 | [ ] | 6, 10 or ... or 12, if | 6, 10, 12 or ... or 20, if |
| WORLD-438 | [ ] | 6, 10 or ... or 12, if | 6, 10, 12 or ... or 20, if |
| WORLD-439 | [ ] | 6, 10 nor ... nor 12, `world::check` | 6, 10, 12 nor ... nor 20, `world::check` |
| WORLD-515 | [ ] | 6, 10 nor ... nor 12, `world::check` | 6, 10, 12 nor ... nor 20, `world::check` |
| WORLD-312 | [x] | 6, 10 and ... and 12, `world::check` | 6, 10, 12 and ... and 20, `world::check` |
| WORLD-132 | [x] | 6, 10 and ... and 12, or | 6, 10, 12 and ... and 20, or |
| WORLD-150 | [x] | 6, 10 or ... or 12, `payments` | 6, 10, 12 or ... or 20, `payments` |
| WORLD-287 | [x] | 6, 10 and ... and 12, in | 6, 10, 12 and ... and 20, in |
| WORLD-289 | [x] | 6, 10 or ... or 12, `world::mutate` | 6, 10, 12 or ... or 20, `world::mutate` |
| WORLD-445 | [ ] | 6, 10 or ... or 12, `world::mutate` | 6, 10, 12 or ... or 20, `world::mutate` |
| WORLD-364 | [x] | 6, 10 or ... or 12 base | 6, 10, 12 or ... or 20 base |
| WORLD-394 | [x] | 6, 10 or ... or 12 base | 6, 10, 12 or ... or 20 base |
| WORLD-447 | [ ] | 6, 10 or ... or 12 base | 6, 10, 12 or ... or 20 base |
| WORLD-164 | [x] | at version 12) and | at versions 12 and 20) and |
| WORLD-191 | [x] | 6, 10 nor ... nor 12 and | 6, 10, 12 nor ... nor 20 and |
| WORLD-194 | [x] | 6, 10 or ... or 12, `payments` | 6, 10, 12 or ... or 20, `payments` |
| WORLD-539 | [ ] | than 10 and ... and 12, an | than 10, 12 and ... and 20, an |
| WORLD-540 | [ ] | version 10 or ... or 12 have | version 10, 12 or ... or 20 have |
| WORLD-541 | [ ] | version 10 or ... or 12 have | version 10, 12 or ... or 20 have |
| WORLD-542 | [ ] | version 10 or ... or 12 in | version 10, 12 or ... or 20 in |
| WORLD-569 | [ ] | is 10 or ... or 12, the | is 10, 12 or ... or 20, the |
| WORLD-570 | [ ] | is 10 or ... or 12, the | is 10, 12 or ... or 20, the |
| WORLD-571 | [ ] | neither 10 nor ... nor 12 has | neither 10, 12 nor ... nor 20 has |
| WORLD-572 | [ ] | is 10 or ... or 12 lacks | is 10, 12 or ... or 20 lacks |
| WORLD-573 | [ ] | version 10 or ... or 12 has | version 10, 12 or ... or 20 has |
| WORLD-575 | [ ] | is 10 or ... or 12, and | is 10, 12 or ... or 20, and |
| WORLD-577 | [ ] | is 10 or ... or 12, if | is 10, 12 or ... or 20, if |
| WORLD-578 | [ ] | is 10 or ... or 12, if | is 10, 12 or ... or 20, if |
| WORLD-579 | [ ] | is 10 or ... or 12, if | is 10, 12 or ... or 20, if |
| WORLD-580 | [ ] | neither 10 nor ... nor 12, `world::check` | neither 10, 12 nor ... nor 20, `world::check` |
| WORLD-583 | [ ] | version 10 or ... or 12 base | version 10, 12 or ... or 20 base |
| WORLD-605 | [ ] | than 12, an | than 12 and 20, an |
| WORLD-606 | [ ] | 12 have | 12 or 20 have |
| WORLD-607 | [ ] | 12 have | 12 or 20 have |
| WORLD-617 | [ ] | 12 base | 12 or 20 base |
| WORLD-619 | [ ] | is 12, the | is 12 or 20, the |
| WORLD-620 | [ ] | is 12, the | is 12 or 20, the |
| WORLD-621 | [ ] | is not 12 ... 12 has ... 12 lacks ... 12 has | is neither 12 ... 12 nor 20 has ... 12 or 20 lacks ... 12 or 20 has |
| WORLD-641 | [ ] | is 12, and | is 12 or 20, and |
| WORLD-638 | [ ] | is 12, `world::check`, | is 12 or 20, `world::check`, |
| WORLD-622 | [ ] | is 12, `world::check` | is 12 or 20, `world::check` |
| WORLD-639 | [ ] | is 12, if | is 12 or 20, if |
| WORLD-640 | [ ] | is 12, `world::check` | is 12 or 20, `world::check` |
| WORLD-623 | [ ] | is 12, `world::check` ... is not 12 ... 12 never. | is 12 or 20, `world::check` ... is neither 12 ... 12 nor 20 never. |
| WORLD-643 | [ ] | version 12, `world::mutate` | version 12 or 20, `world::mutate` |

### proof/proof-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| PROOF-575 | [ ] | 6, 10 or ... or 12. | 6, 10, 12 or ... or 20. |
| PROOF-577 | [ ] | 6, 10 and ... and 12, then | 6, 10, 12 and ... and 20, then |
| PROOF-646 | [ ] | 6, 10 or ... or 12 and | 6, 10, 12 or ... or 20 and |
| PROOF-666 | [ ] | 6, 10 and ... and 12, also | 6, 10, 12 and ... and 20, also |
| PROOF-597 | [ ] | 6, 10 and ... and 12, then | 6, 10, 12 and ... and 20, then |
| PROOF-1435 | [ ] | than 12, whatever | than 12 and 20, whatever |
| PROOF-1470 | [ ] | 12 or higher, the | 12 to 19, the |
