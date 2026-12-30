# Card year: backlog of everything the design pages leave out

Made 30 December 2026. Placement is against `PLAN.md` (versions 8 to 19) and `NEVER.md` in this folder. An item counts as taken up by a version only where the words of the plan line cover it. What a planned version's own draft gives up is NOT IN THE PLAN unless a later line names it. Where a placement is a reading rather than a plain match, the note in brackets says so. Items that are open questions may already be ruled outside these pages; the review register was not read. "3 to 7 (in progress)" items were not checked against the code.

## Counts

| Kind | All items | NOT IN THE PLAN | In a version or converter | Never list |
|---|---|---|---|---|
| card world rule | 175 | 106 | 62 | 7 |
| proof check or attack | 148 | 147 | 1 | 0 |
| program limit | 109 | 101 | 7 | 1 |
| documentation only | 21 | 19 | 2 | 0 |
| **total** | 453 | 373 | 72 | 8 |

Items by where the plan puts them:

versions 3 to 7 (in progress): 6, version 8: 12, version 9: 1, version 10: 8, version 11: 12, version 12: 4, version 13: 3, version 14: 2, version 15: 1, version 16: 4, version 17: 3, version 18: 10, version 19: 2, converter (no version number): 4, never list: 8, NOT IN THE PLAN: 373

## NOT IN THE PLAN: full list

The number is the item number in the full list below, where the sources are.

### Card world rule (106)

*Interest*

- 11. Promotional rates and penalty rates do not exist.
- 12. No rate ever changes, so there is no advance notice of a rate change and no protected balance.
- 13. There is no minimum interest charge.
- 14. Interest is not adjusted after a returned payment or a dispute (Regulation Z 1026.54(b)).
- 15. It is not settled whether a merchant refund counts as a payment for the two due day tests.
- 16. A cycle charged from its start charges new purchases even after the old balance is paid in full.

*Fees, late fee and payments*

- 29. A returned or reversed payment is not defined.
- 31. A payment more than five numbers behind the highest is lost: never credited, not rejected to the error file, and the holder can be charged a late fee for it.
- 33. There are no days of courtesy before a late fee, and no State-law variation.
- 34. Nothing holds the late fee amounts to the Regulation Z limits (1026.52(b)(1)); the $30 and $41 defaults are the project's own.
- 35. Which late fee amounts are legally in force since a court vacated the 2024 rule is not established.
- 36. Open: whether the default fee amounts change once an official text states the ones in force.
- 37. Open: whether the default first fee should sit below the smallest usual minimum payment.
- 38. The minimum payment size is a house rule (the project's own value); no source read fixes it.
- 39. The payment cut-off at the end of the UTC day, at an invented receiving place, is a house rule.
- 40. A missed minimum payment only marks the account and costs the late fee; credit decisions are not affected.
- 41. A payment frees spending room at the next settlement step with no hold on the funds.

*Credit balances and merchant refunds*

- 49. No deadline for a merchant to send a refund is checked, and a late one is not marked.
- 50. The issuer never holds or reviews a refund that does not fit its purchase; it credits it at once.
- 51. A refund that names no purchase counts against the last statement, so it can avoid that month's minimum payment.
- 52. Late fees and interest charged before a refund arrives stay charged.
- 53. The cardholder gets no notice that a refund lowered what the statement asks for, and the statement is not rewritten.
- 54. Refunds carry no surcharge or currency difference.
- 55. Money the issuer gives back on its own (goodwill, rewards, waived fees or interest) is not modelled.

*Authorization: holds, reversal, clearing in parts*

- 62. No clearing above or below the approved amount is generated.
- 65. A hold ends only at a settlement step that closes a day, so it can outlast its term by up to a day.
- 66. A hold's term starts when settlement confirms the approval, not on the day of approval.
- 67. A clearing that arrives after its hold ended is always posted, even over the credit limit; none of the network's conditions for late clearing is asked.
- 68. A clearing above the approved amount, or with no confirmed approval, is posted in full and only flagged, although network rules require equal amounts for a final authorization.
- 69. A clearing is not compared with the merchant, category or issuer of its request. The same holds for reversals and draft refunds.
- 70. The merchant's 24 hours to send a reversal is not checked.
- 71. The network's 60 minutes to release reversed credit is met only when settlement steps are at most an hour apart.
- 72. Nobody forces a merchant to reverse the unused rest of a preauthorized purchase.
- 73. A clearing part sent after the final part is posted and flagged, although network rules allow none.
- 74. A partial reversal states the total reversed so far, not the replacement amount the network rule uses.
- 75. A hold is released and a clearing posted only at the next settlement step, up to one step late, and the 60 minute step length is the project's own value.
- 76. When the record-keeping half of an approved request arrives late, the hold is placed without checking the money still available.
- 88. The length of an approval hold is a house rule and is not claimed to match card network rules.

*Decisions, limits and answers*

- 89. A declined request produces no answer record; only approvals are written out.
- 90. A repeated or retransmitted request gets no second copy of its first answer.
- 91. The sender of a rejected message is told nothing.
- 92. There is no partial approval and no over-limit tolerance.
- 93. There is no approval code.
- 94. No advice tells a merchant whether to retry a declined request.
- 95. The network issues no transaction identifier; the sender picks the approval's place before asking.
- 96. No record changes an open account's credit limit or cycle day.
- 97. The credit decision rule has no published source and is a house rule.
- 98. At most 16 requests per account are decided between two settlement steps; later ones count as declined and get no logged decision.
- 99. A request limit is set once and cannot be raised, lowered or removed.
- 100. A request limit counts from zero when set; earlier requests in the cycle are not looked up.
- 101. A request decided before the limit existed counts again if repeated afterwards and can use up the limit.
- 102. The request limit is a house rule that matches no published source, network or message.
- 103. It has not been examined whether the cardholder is owed a notice of a request limit.
- 104. The request limit, its count and its refusals appear on no statement.

*Stand-in (the network answers when the issuer does not)*

- 112. What the late issuer would have answered leaves no trace.
- 113. Stand-in declines are never reported to the issuer.
- 114. One decline code covers all three stand-in limits and an overtaken request number.
- 115. A late request overtaken by a higher number is declined although nobody answered it.
- 116. An approval whose advice never arrives and is never cleared stays pending for the whole run.
- 117. The advice amount is not compared with the request amount.
- 118. There is one stand-in limit per approval, not one per transaction category.
- 119. A merchant that gets an answer too late does not take its request back.
- 120. Issuer down, request undeliverable and answer late are treated as one case.
- 121. Stand-in checks no card verification value, online authentication value or chip cryptogram.
- 122. The network cannot decline in stand-in because it sees fraud on a range of cards.
- 123. The issuer cannot block stand-in for card ranges, and no other provider can answer in the network's place.
- 124. Stand-in does not refuse a request that the presentment check at the first step refused.

*Mid-year rules changes*

- 134. A running year cannot change between any other rules versions (3 to 4, 3 to 5, to 7, to refunds).
- 135. A rule cannot be taken away: going back to version 4 after a limit is set is outside the rules and nothing in the saved table prevents it.
- 136. A rules change after the first request-limit record is not supported.
- 137. A change of version cannot change the meaning of bytes in use or the number or kinds of fixed-size state records.

*Disputes and chargebacks*

- 161. Five kinds of billing error in Regulation Z 1026.13(a) (kinds 2, 4, 5, 6 and 7) are not modelled.
- 162. Claims and defences against the merchant (Regulation Z 1026.12(c)) are not modelled.
- 163. A cardholder cannot withdraw a claim.
- 164. Further notices after a denial (1026.13(g)(4)) are not modelled.
- 165. One dispute per purchase: another error or another part of the same item cannot be claimed.
- 166. Liability for unauthorized use is zero by house choice, so the $50 limit binds nowhere.
- 167. A disputed amount must not cost the grace period of the undisputed amounts.
- 168. Interest on an amount found wrong is not given back with the credit (1026.13(e)(1)).
- 169. A denied item does not get back a grace period the account had.
- 170. Payments are not applied so as to spare a disputed amount.
- 171. The date a dispute credit is made is stored nowhere, and interest on daily balances needs it.

*Statements*

- 201. Statements are treated as delivered electronically the day they are cut, with no mail or delivery lag.

*Card, front of the path and tokens*

- 214. There is no card and terminal dialogue (application selection, data lists, contactless kernels, chip data).
- 215. There are no authentication messages, challenge screens or device keys for online checkout.
- 216. There is no offline card authentication, terminal risk check or floor limit; every request goes online.
- 217. There is no PIN, signature or device unlock.
- 218. There is no key management and there are no message authentication codes.
- 219. There is no real EMV chip card cryptography; the planned cryptogram is a house keyed hash, cut short, with a readable key.
- 220. There is no magnetic stripe data or static code, so a copied stripe is not detected.
- 221. Entry mode is proven only for chip, contactless and authenticated online checkout; a downgrade to swipe is believed.
- 222. A stolen but genuine card is not detected.
- 225. Network and issuer do not each check the card's evidence with keys of their own.
- 227. A token is only checked against its mapping and never swapped for the account; a real swap needs a stage in front of the engine.
- 228. The presented token number contains the account, so it hides nothing.
- 229. There is no token cryptogram; the channel is what the input claims.
- 231. A token or virtual card cannot be suspended and resumed.
- 232. What a virtual card approved is never given back after a reversal, expiry or smaller clearing.

*Parties, network and settlement*

- 243. No settlement positions (who owes whom between the parties) are kept, so nothing shows they sum to zero and there is no settlement date or reconciliation.
- 245. The card network is invented: routing is only an issuer number, and response codes are the project's own.
- 246. A merchant is only a number and a category, and neither is used by any rule.
- 247. There is no interchange and no transfer between banks.
- 248. There is no cash back or surcharge.

*Accounts, time, currency and the generated world*

- 254. There are no time zones and no leap seconds.
- 255. Cycle days run from 1 to 28 only, with no month-end rule.
- 256. All accounts are opened before the year starts; none opens during it.

### Program limit (101)

*Interest*

- 19. The engine's ownership check would not stop a rule added to a running year from overwriting the interest sum.
- 20. Interest gathered after an account's last statement of the run appears on no statement.
- 21. The first cycle is free, so a one month run shows no interest.
- 22. No cycle ends on the last day of a month, so the regulation's own grace example cannot be run as written.

*Fees, late fee and payments*

- 42. An account can take at most 65,535 payments, and nothing says or tests what an operator does after that.
- 43. A late fee can be at most $655.35.
- 44. A statement whose due day falls after the next close, or after the simulated range, is never tested for payment.

*Credit balances and merchant refunds*

- 56. A refund beyond an account's fixed number of refund places would be rejected and never credited.
- 57. At the draft's refund rate a run longer than about three years hits the approvals-per-account ceiling.

*Authorization: holds, reversal, clearing in parts*

- 77. An approval takes at most 32 clearing parts.
- 78. An approval's storage place is never reused, so the table grows with run length and multi-year or endless runs are not covered.
- 79. An account holds at most 2,047 approvals per run, and the full-year setting must drop to 1,024.
- 80. The approval keeps only the sum of its clearing parts, not the day or statement of each part, which interest and disputes need.
- 81. The time a partial reversal or part lowered a hold is not kept.

*Decisions, limits and answers*

- 105. An account can make only a set number of requests in a whole run (256 by default).
- 106. Every account reserves the same number of approval places, so the busiest sets the table size and unused places still take storage.
- 107. A single amount or credit limit tops out at $999,999.99.

*Stand-in (the network answers when the issuer does not)*

- 125. A request beyond the 16-entry decision log gets no answer and no log entry, although the network may have counted its approval.
- 126. When a midnight settlement step is missing, one day can use more than one day's stand-in limits.

*Mid-year rules changes*

- 139. A year built under one rules version cannot be resumed under another that uses a different number of storage slots.
- 140. The account record for authorizations keeps only two spare bytes for another added rule.
- 141. The program may stop on a saved table whose request count is above the limit.
- 142. A saved table does not say which rules version wrote it, so a version 5 table can be handed to version 4 and the limits silently stop.
- 143. The check before a version change also refuses a harmless malformed or damaged limit record.

*Disputes and chargebacks*

- 183. No dispute letters are produced; they are only states in the export, because the engine cannot emit records.
- 184. An account can make at most 8 claims in a run by default, refused ones included.
- 185. A statement's figures no longer add up by themselves, because dispute credits are only in the dispute records.

*Statements*

- 202. Purchases, payments and late fees after an account's last statement close appear on no statement.
- 203. The date an account was opened is not stored, so after missed settlement steps a new account can get statements for days before it opened.

*Card, front of the path and tokens*

- 234. The table does not say which card number or token made an approval.
- 235. An expired credential stays usable until the next settlement step when a step is missing.
- 236. Run settings needing a ninth digit for the account within its issuer are refused.
- 237. The decline code does not tell a wrong card value from a contradiction.

*Parties, network and settlement*

- 244. Open: whether settlement positions need more storage than one run-wide record once there are several acquirers.

*Accounts, time, currency and the generated world*

- 258. Generated traffic has no seasonal or day-of-week pattern.
- 259. Account activity is only mildly skewed, with no steeper spread for performance work.
- 260. Each simulated cardholder keeps one payment habit for the whole run.
- 261. Simulated cardholders never react to a late fee, a past-due mark or a request limit.
- 262. An error in the model that drives the generator can make the generated world less realistic.
- 263. It holds no real data, and the generation settings are not statistics about real cardholders.
- 264. It is not a payment product and nothing is certified or conformant.
- 265. There is no wall clock, network connection or user interface.
- 266. What generating a large year costs is open; the reference model may visit every approval at every settlement step.

*Message formats (ISO 8583 and ISO 20022)*

- 271. Messages from anyone else cannot be read, because foreign identifiers cannot be matched to approvals.
- 272. Damaged, repeated or contradictory streams have no message form, and a wrong-issuer request cannot be written in ISO 8583.
- 273. Account openings, payments and request limits have no card message and would need a companion file.
- 274. A run could not be resumed part way from converted messages.

*Limits of the program: engine and saved files*

- 275. Each record yields only emit or not: responses, advices, statement lines and network advices are not produced as records, and ended approvals cannot leave the table. The engine cannot emit records.
- 276. The engine has no tracked access to a second state slot from a processing step.
- 277. The engine cannot reject a record with an application reason code.
- 278. Every commit after a settlement step writes and hashes the whole table, because the engine cannot mark only written pages. No engine test pins the rule.
- 279. The engine does not tie a savepoint (saved copy of the account table) to its input file.
- 280. The engine takes no lock on the savepoint.
- 281. The engine cannot require record checksums, so a cleared checksum flag lets any content through.
- 282. The engine does not bound or report a jump in the save number; after a large jump nothing is saved again, though the run reports success.
- 283. The engine keeps no digest of the committed output files, so altered bytes in saved output are not noticed at restart.
- 284. The engine restores a savepoint numbered zero without checking its place in the input.
- 285. Used without the card year's start checks, the engine accepts a wrong stream, two processes on one directory, lost saved tables, an early end marker and other bad inputs.
- 286. The engine does not tell "no savepoint yet" apart from "savepoint files missing while outputs hold records".
- 287. If a run dies before logging a saved point and the images are then deleted, the next start begins again with no warning.
- 288. A savepoint taken before the first settlement step cannot be resumed, and one is not refused when only late fee amounts differ.
- 289. Export, check and report cannot tell when the last saved point and its log lines are both gone.
- 290. The engine never makes an output file's directory entry durable before counting records in it.
- 291. A power loss after a failed directory sync can leave no valid savepoint, so every record must be replayed.
- 292. After a fresh start whose directory sync failed, a power loss can bring back an old savepoint beside new short outputs.
- 293. Safe Rust can reach undefined behaviour through the engine's state table.
- 294. A run directory is safe only while no other program changes it; swaps and same-length edits can go unnoticed and give a wrong result with success.
- 295. If the run directory is moved away mid-run and replaced, the run may overwrite files there.
- 296. A lock file removed by hand lets a second command in.
- 297. A named pipe in place of a saved or output file hangs export, check, report or compare.
- 298. Export can still replace files of a run directory through mounts, links or special Linux paths, or without a target path.
- 299. A killed export leaves a temporary file that a fresh start does not remove.
- 300. Running short of memory or threads after the start check ends the process with a panic or abort, and container memory limits are not seen.
- 301. Hitting a file size limit kills the process with no message.
- 302. A closed standard output is not detected.
- 303. An approval counts as answered once written, but is durable only at the next save.
- 304. An unwritable savepoint file is found only at the first save.
- 305. The tag tying a savepoint to its run is 8 bytes, and forgery is not defended against.
- 306. The stream description file's hash catches accidents, not forgery.
- 307. A stream description file built in code with a line break in a label can be read as a different one.
- 308. A power loss can make a new run directory disappear although the command succeeded.
- 309. Some effects of a power cut are not covered by the output files' handling.
- 310. A failed background flush call is ignored inside the engine's file storage and output.
- 311. A record's time stamp is not checked against other records; its position decides its day.
- 312. Clock and end-of-input records are accepted without a checksum and their time stamps are not validated.
- 313. The rules define no result for some damaged saved tables that no input can produce; a program may stop.
- 314. A direct call of the network step with an invalid payment is only promised not to crash or write outside its bytes.
- 315. The list of approvals for settlement to visit can miss one if the table is changed outside the pipeline, and a release build trusts it.
- 316. Only the program's start checks stop a swapped file between check and opening.
- 317. A program that starts a run without the expected counts gets weaker checks.
- 318. One kind of wrong count in the stream description file passes the stream checker.
- 319. The oracle names the wrong settings when it refuses a table as too large.
- 320. A resumed run needs disk room for a third savepoint image during its first save.
- 321. A long run prints nothing until it ends, and a run killed repeatedly before its input is written never advances.
- 322. Run output does not count request limits, and statements say nothing of request limits or expired holds. The stream description file counts neither late fees, expired holds nor limit declines.

*Open requirement lines that no current version plainly owns*

- 323. Start is not yet marked as refusing a run setting outside the accepted values (RUN-037).
- 324. Creating output files is not yet marked as leaving existing ones unchanged when a savepoint exists (RUN-113).

*Proof: the test suite itself, memory and speed*

- 429. Killed attack or test runs can leave processes and files that block or disturb later runs.
- 430. A kill run with an unreadable time limit exits only after writing files.
- 431. Replaying a power-cut case can lose older evidence, and writes to the results file can be lost to power cuts or other programs.

*Documentation and sources*

- 453. There is no timer library; each rule finds its own due work.

### Proof check or attack (147)

*Interest*

- 23. The check that recomputes interest is skipped when the checker lacks the payment records or the statement that the input is well formed.
- 24. A charged cycle with a wrong sum above zero passes the other interest sum checks.
- 25. The interest recount judges only cut statements; days after the last close are checked only by replay.
- 26. A grace mark wrongly removed by a late full payment is found only when an earlier saved table is given.
- 27. Statement text and invariant checks for interest are produced by one program only, so they are not compared with the independent second implementation (the oracle).

*Credit balances and merchant refunds*

- 58. The new refund consistency checks trust stored values, so only the oracle and worked cases catch a wrong split.
- 59. Generated refunds never exceed or misfit the purchase, and simulated cardholders do not react to refunds.

*Authorization: holds, reversal, clearing in parts*

- 82. Several wrong expiry, reversal and parts programs pass every consistency check.
- 83. No consistency check reads the purchase count used for expiry.
- 84. A repeated part number with a different amount or final mark is silently ignored, and nothing shows the lost money or release.
- 85. The table cannot tell whether a part flagged as after the end was late or was overtaken by the final part.
- 86. Nothing shows whether a merchant forgot a reversal or the reversal was lost, or which of a crossing reversal and part came first.
- 87. The cost of looking at every approval for expired holds once a day over a full year is not measured.

*Stand-in (the network answers when the issuer does not)*

- 127. The real race, where network and issuer both answer one request, cannot happen in the model and is not attacked.
- 128. Stand-in decision latency (measurement P6) is not measured.
- 129. A lost advice leaves no mark, and no check or daily list repairs it.
- 130. Stand-in approvals are left out of the reconciliation break count.
- 131. Saved checkpoints come right after the daily reset, so a program that never saves the network's counters passes unless special streams and kills are added.
- 132. No table check says who should have answered a request.

*Mid-year rules changes*

- 144. Which rules version ran before a change rests only on the program's own record; no saved byte or output shows it.
- 145. Forged run records, kill evidence and hashes would pass the comparison of a changed run.
- 146. A program built to lie about its rules version would pass.
- 147. The version change is never tried at a save point after the first limit record.
- 148. For streams longer than 92 days only three change points are tried.
- 149. The claim is shown only for a pure extension with one more processing step.
- 150. Saved-table checks miss a request count that is too low and several named wrong programs.
- 151. A year wrongly run back on version 4 cannot be recognised from the saved table alone.
- 152. A checker given only one table skips the two checks that need an earlier table or the input.
- 153. The generated year lacks cases the change needs (a checkpoint inside a settlement window, an overtaken payment, one late fee case), so a second stream is written by hand.
- 154. Two runs being equal says nothing about whether the limit rule is right.
- 155. At the fast test scale the change is not shown for a whole year.
- 156. A changed run is tried in one stage layout only and not under storage faults, lost writes, failed calls, exhaustive or outside kills.

*Disputes and chargebacks*

- 186. A verdict that arrives in time but is settled after the deadline counts as too late, and no check can tell.
- 187. The 30 day written acknowledgement is met by construction only, and no attack on it is claimed.
- 188. Both programs could misread "two complete billing cycles" alike; only hand-worked dates guard it.
- 189. No dispute deadline falls on 29 February 2028.
- 190. Where the two late fee amounts differ, the late fee check accepts either order of credit and due test.
- 191. Dispute text and dispute checks are not compared between the two programs.

*Card, front of the path and tokens*

- 238. "No refused request is approved" is claimed only for well formed input.
- 239. The cost of one keyed hash per authorization is unmeasured.
- 240. A clearing under a different card number than its approval cannot be expressed, so it is never attacked.
- 241. The engine's ownership check no longer catches a processing step writing into settlement's bytes; a test must hold it.

*Open requirement lines that no current version plainly owns*

- 326. The list of planted defects is not yet shown to cover each processing step, rules section and check.
- 328. The plain test command is not yet marked as running every listed suite at the fast scale.

*Proof: the invariant checker (self-consistency checks on the saved table)*

- 329. The checks cannot see a wrong decline reason.
- 330. The checks cannot see a payment credited after the cycle close.
- 331. The checks can miss a wrong past-due mark together with its matching fee.
- 332. Some balance checks run only at save points with no unsettled records.
- 333. Which earlier payment numbers are still owed cannot be checked without the input.
- 334. The request-versus-record mismatch counter misses differences that cancel out.
- 335. The checks cannot see a due date or statement one cycle or one day late.
- 336. No check bounds an approval by the credit limit or counts purchases.
- 337. No check reads merchant, category, times, account status or the settlement counters.
- 338. The checks do not notice undefined codes or flag bits, and miss some wrong amounts and leg bits.
- 339. On a damaged input the checks do not judge anomaly marks and counters.
- 340. The checker accepts a saved table with no run tag.
- 341. The checks miss eight kinds of wrong hold expiry.
- 342. A checker without an earlier table, the run directory or the input skips the checks that need them.
- 343. No suite checks the invariants at any save point of the full-size year.
- 344. Some suites can skip a check without saying so.
- 345. That the checker shares no rule with the pipeline or oracle is shown only by a word search.
- 346. The check command does not judge the contents of the two output files beyond one check on the approved file; only compare does.

*Proof: the second implementation, streams and reference outputs*

- 347. A rules misreading shared by the program and the oracle would pass.
- 348. The oracle is not bound to check statement text, files, commits, end of input, partial records, defaults, resumption or the invariant checker.
- 349. Engine and oracle agreement is shown only for fixed seeds and the situations they produce.
- 350. There is no fuzzer; damaged input is a fixed list of damage kinds.
- 351. No stream starts before February 2027, ends after May 2029 or spans more than twelve months.
- 352. Behaviour as accounts and transactions grow until memory or time runs out is not attacked.
- 353. Balances near the 64-bit limit are not attacked, and no stream reaches the top of the minimum payment.
- 354. No check reorders unrelated accounts or scales every amount and compares results.
- 355. No stream shows the due date test and a cycle close on one day.
- 356. No stated expected values cover one settlement step closing two cycles while payments arrive.
- 357. A well formed generated stream has no overtaken payment, late clearing after expiry, clearing differing from approval or repeated opening.
- 358. No generated stream is promised a day-closing settlement step away from midnight.
- 359. A search for expired holds that remembers only a limited number would not be found.
- 360. The year-to-date fee total is checked only where a worked example states it.
- 361. Values that exist only between two save points are not judged by attacks.
- 362. The full-size year is compared with the oracle in one layout only, and at every save point only at the longest scale in memory.
- 363. The oracle suite runs in memory and says nothing about the files a real run leaves.
- 364. A savepoint hash computed wrongly the same way on write and read would pass.
- 365. Committed reference outputs exist for version 1 only.
- 366. Many command texts are not pinned byte for byte.
- 367. The late fee test world has no overpayments, credit declines or purchase bursts.
- 368. The 1,000 account year is too large for the fast tests to compare at every save point under versions 3 and 5.

*Proof: stream checker and mutations*

- 369. The data checker does not verify that a cleared request was approved or that a payment fits its statement.
- 370. The stream checker does not compare save markers with days, bound payment numbers or check how requests split into approved and declined.
- 371. Several wrong values in the stream description file pass the stream checker (end-of-range counts, seed, version, fee, shares, hold term, limit settings).
- 372. A moved clearing time, a dropped and renumbered clearing or a changed amount passes the stream checker.
- 373. The generator does not run the stream checker on what it writes.
- 374. Some mutations are missing: payments just before the due day, fee, hold and limit settings, wrong-account limits, payments to a non-ledger slot, the first and last settlement and save markers.
- 375. Mixed mutations and edited manifests promise nothing about what is reported.
- 376. No requirement holds the generator to streaming without keeping the whole stream in memory.
- 377. A pipeline built directly from a configuration is not checked to match its input.
- 378. A dead letter whose checksum field does not match its bytes is never reported as a failure.

*Proof: crashes, power and storage faults*

- 379. Real power loss is not attacked; only a model of lost writes in memory is.
- 380. Nothing shows that a sync in the real file code reaches the disk; a sync that does nothing would pass four suites.
- 381. Storage errors on real files are barely attacked, and none is injected on input reads, start-up, log, images, export or digest.
- 382. No case has two storage errors in one run or an error during recovery.
- 383. No case cuts power twice.
- 384. The power-cut suite restarts from whole files and so does not meet the B-072 loss.
- 385. The power-cut suite alone would not catch a model that forgets too little.
- 386. A stalled-output case may not have held any records back.
- 387. Bit flips never reach the savepoint's top hash comparison in this suite.
- 388. Output calls after a failed call are not judged.
- 389. Writing only changed pages at a save is not attacked.
- 390. The exhaustive kill suite has never run at its largest scale.
- 391. Open: whether all kill pairs and 100 kills over the full year fit the longest test tier.
- 392. Exhaustive kills run in one layout only.
- 393. Outside kills and two-processes-at-once cases cannot be replayed.
- 394. No suite kills the parent of a kill run.
- 395. Refusing a damaged manifest, damaged run directories, pipes and links, missing standard output and resource limits are held by tests, not by any suite.
- 396. Export is not attacked on file systems that ignore letter case or lack stable file numbers.
- 397. More than two processes, or two running different streams, are not tried.

*Proof: coverage by rules version, platforms and recorded runs*

- 398. Payment fields (version 2) are not run under exhaustive kills, simulator faults, power cuts, engine attacks or outside kills, and storage-call failure handling is shown only at versions 1 and 2.
- 399. Kill coverage of every crash class is not required for version 2 streams, and no kill aims inside a save holding an uncredited payment.
- 400. Late fees (version 3) are not run under storage faults, lost writes, exhaustive kills, engine or outside kills, random kills or a full-size year, and are not in the merge gate.
- 401. Hold expiry (version 4) is not run under those attacks either and is not in the merge gate.
- 402. Running the parties as separate pipelines is not compared, because only one design exists.
- 403. Same output is not shown on non-Intel processors, other file systems or other memory allocators.
- 404. The "attack all" command leaves out the external and mutants suites.
- 405. At the longest scale several suites have no recorded run, and the reference machine has none for errors, external or mutants.
- 406. No recorded attack run is of the current engine.

*Proof: the test suite itself, memory and speed*

- 408. The planted-defect suite holds only its listed defects; two known kinds have none.
- 409. Four guards that turn a crashed case into a failure have no test.
- 410. No test would notice if the error suite built its pipeline differently from the run command.
- 411. A panic outside a suite's cases, or a crash while preparing a stream, ends the whole attack command with no report.
- 412. The kill suite passes a wrong prediction for a kill at the savepoint rename.
- 413. The simulator suite can fail on a loaded or slow machine with no defect.
- 414. The scan that forbids memory allocation misses calls with explicit type arguments.
- 415. If the machine clock steps back, a test can use an old build and a recorded revision can miss an edit.
- 416. Two one-time test failures under load were never reproduced.
- 417. The layout suite trusts a note of the layout it asked for, and the parallel determinism test cannot catch every failure.
- 418. In engine attacks the first preparing run is not judged.
- 419. The memory allocation test has gaps: it builds its own pipeline, misses several branches, resumed runs, layouts, queue overflow and memory outside Rust.
- 420. Allocation while noting approvals, charging late fees or finding expired holds is not measured.
- 421. The cost of the request-limit processing step is not measured.
- 422. No speed measurement uses rules version 3 or later or a skewed set of accounts.
- 423. Latencies are replay service times; none covers a request arriving during a commit or settlement, or what a live cardholder would wait.
- 424. Published speed numbers are from one old revision on one machine, and the year figures from a single run.
- 425. Under WSL2 a busy Windows host passes the load limit unnoticed.
- 426. Test tier time limits are budgets no test holds, and the slow tiers are not in the normal test run.
- 427. One bind-mount test is counted as passed where it cannot run.
- 428. A test run that changes files without progress is never stopped.
- 432. In the first form of the mid-year test, one manifest names version 5 from the first record.

*Arithmetic of the engine's ownership check and settlement*

- 433. The engine's ownership check cannot see a processing step writing to the wrong kind of record.
- 434. Settlement asserts nothing about late fees or hold expiry itself.
- 435. How many statements a late fee reads has no requirement line.

### Documentation only (19)

*Open requirement lines that no current version plainly owns*

- 325. The storage error suite block, and the one way of building pipelines for three suites, are marked not implemented although code and tests cite them.
- 327. The required set of engine entries in the break register is not yet marked complete.

*Documentation and sources*

- 436. The stand-in timer, limits and advice message are invented; no public rule text gives them.
- 437. The Visa stand-in rules and the Mastercard message timer table were read only in summary or not at all.
- 438. The Mastercard rules were read only in summary by several pages; one later page says the text was read.
- 439. The ISO 20022, ISO 18245 and ISO 8583 standards and official message schemas were not opened.
- 440. The EMVCo (tokens, chip, online authentication) and W3C payment documents were not opened.
- 441. No open source defines card entry modes, cryptograms or virtual card numbers; these are house rules.
- 442. No source document of the upper reliability tiers was retrieved, so none has a file hash.
- 443. How a refund counts toward the minimum payment and grace period is invented.
- 444. The refund rate of 33 per 1,000 purchases has no source and may be low.
- 445. The Mastercard manual contradicts itself on whether a US refund must be authorized, and its chargeback guide was not opened.
- 446. The chosen answer codes rest on code names only, with no definition.
- 447. No conformance to either message format is claimed and the field list is not complete.
- 448. Two Regulation Z sections used by the interest design are not in the source registry.
- 449. The version 4 approval pages still grade the hold rules as read in summary only and list three departures; the version 7 copy says otherwise.
- 450. The measurements section leaves out date, generator version and build overrides, and can label a WSL2 machine as native Linux.
- 451. The probe program behind the first eight break entries is not in the repository.
- 452. The year-change table fingerprints come from two model programs, not from hand work.

## Full backlog

Source names. Paths are under `docs/intent/gym/card-year/` in the version 5 text worktree unless marked. RD, RS = rules/rules-design.md, rules-specs.md. PD = proof/proof-design.md. PS = proof/proof-specs.md. CY = card-year-design.md. WD, WS = world/world-design.md, world-specs.md. INT = decisions/intake-and-settlement.md. README.md, RESULTS.md, BREAKS.md are in `gym/card-year/`. v6:, v7:, sk-refunds:, wire-edge: are those worktrees. ID, IQ, IS = sk-interest rules/interest-design.md, decisions/interest.md, rules/interest-specs.md. DD, DQ, DS = the same three on sk-disputes. FP = sk-front-of-path decisions/front-of-path.md. TK = sk-tokens-vcn decisions/tokens-and-virtual-cards.md. L numbers are line numbers.

### Interest

1. No interest is charged, accrued or shown, and there is no grace period (the time in which a full payer pays no interest).
   - Kind: card world rule. Plan: version 8.
   - Source: RD §1, §6.4, §12, §16.6, §16.7; PD §13.2 R8 L1849, R12 L1880; README.md § What was not attacked; CY §5 Statement, §6 area 6, §11; decisions/regulation-z-gaps.md Context, What would reopen; sk-refunds:decisions/refunds.md §2, §4 From interest; wire-edge:rules/wire-edge-mapping.md §10
2. Open: whether an unpaid late fee bears interest. The interest draft answers provisionally that unpaid interest and late fees do, and applies no law other than the regulation.
   - Kind: card world rule. Plan: version 8.
   - Depends on: the version that brings interest.
   - Source: RD §12; ID §8 row 8; IQ Context table
3. Open ruling: whether an account that pays in full pays no interest.
   - Kind: card world rule. Plan: version 8 (open ruling on the page).
   - Source: IQ What Only Julian Can Decide 1; ID §8 row 1
4. Open ruling: whether new purchases cost interest from their posting day while a balance is carried.
   - Kind: card world rule. Plan: version 8 (open ruling on the page).
   - Source: IQ What Only Julian Can Decide 2; ID §8 row 2
5. Open ruling: whether the minimum payment changes to 1% plus interest, which also raises the late fee cap.
   - Kind: card world rule. Plan: version 8 (open ruling on the page).
   - Source: IQ What Only Julian Can Decide 4; ID §8 row 4
6. Open ruling: the annual interest rates of the simulated accounts. No source sets them; the proposed bands are invented and not set in the design.
   - Kind: card world rule. Plan: version 8 (open ruling on the page).
   - Source: IQ What Only Julian Can Decide 5; ID §8 row 5
7. Open ruling: the part of a cent per statement always goes to the cardholder and no remainder is carried.
   - Kind: card world rule. Plan: version 8 (open ruling on the page).
   - Source: IQ What Only Julian Can Decide 6; ID §8 row 6
8. Provisional, not asked of the owner: after a missed settlement step a purchase is owed from its posting day.
   - Kind: card world rule. Plan: version 8 (answered provisionally).
   - Source: ID §8 row 7, §11
9. Provisional, not asked of the owner: the wording a statement without a grace period shows about avoiding interest.
   - Kind: card world rule. Plan: version 8 (answered provisionally).
   - Source: ID §8 row 9; IS STMT-122
10. An account has one balance and one interest rate, so payment allocation to the highest rate first (Regulation Z 1026.53) is never exercised.
   - Kind: card world rule. Plan: version 15.
   - Depends on: a second rate on the account.
   - Source: ID §5, §12, §8 row 3; IQ Question 4, What follows, What Only Julian Can Decide 3; ID §1 table, §5, §12; IQ Question 4
11. Promotional rates and penalty rates do not exist.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (15 names a second rate only).
   - Source: ID §5, §12, §8 row 3; IQ Question 4, What follows, What Only Julian Can Decide 3
12. No rate ever changes, so there is no advance notice of a rate change and no protected balance.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: ID §12, §1 table; IQ Recommended First Slice "Given up"
13. There is no minimum interest charge.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Depends on: the rest of the account under Regulation Z (the US consumer credit rules) being specified.
   - Source: RD §1, §6.4, §12, §16.7; ID §12, HR-40
14. Interest is not adjusted after a returned payment or a dispute (Regulation Z 1026.54(b)).
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Depends on: disputes and returned payments.
   - Source: ID §7, §12; IQ "Given up"
15. It is not settled whether a merchant refund counts as a payment for the two due day tests.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Depends on: the area that adds refunds.
   - Source: ID §7
16. A cycle charged from its start charges new purchases even after the old balance is paid in full.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (the page says a later version).
   - Source: ID §11 last row; IQ Question 2
17. The interest rules are specified but not built, and the draft has no owner ruling.
   - Kind: program limit. Plan: version 8.
   - Source: IS intro; IQ Status; ID line 1
18. The free room in the account record cannot hold all that interest and other fees need, and interest and the mid-year rule both claim the only free eight-byte field. Whether interest needs more storage is open.
   - Kind: program limit. Plan: version 8.
   - Depends on: the version that brings interest; area 6.
   - Source: RD §12, §16.7; RD §4.1, §12, §16.6; CY §11 item 2
19. The engine's ownership check would not stop a rule added to a running year from overwriting the interest sum.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: IQ Recommended First Slice; ID §7
20. Interest gathered after an account's last statement of the run appears on no statement.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: ID §4.4; IS STMT-114; IQ Edges
21. The first cycle is free, so a one month run shows no interest.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: IQ Edges the rules must state; ID §4.3
22. No cycle ends on the last day of a month, so the regulation's own grace example cannot be run as written.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: ID §10
23. The check that recomputes interest is skipped when the checker lacks the payment records or the statement that the input is well formed.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: ID §6, §11; IS INV-048, INV-051, INV-052
24. A charged cycle with a wrong sum above zero passes the other interest sum checks.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: ID §6
25. The interest recount judges only cut statements; days after the last close are checked only by replay.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: ID §6
26. A grace mark wrongly removed by a late full payment is found only when an earlier saved table is given.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: ID §6; IS INV-045, INV-054, INV-056
27. Statement text and invariant checks for interest are produced by one program only, so they are not compared with the independent second implementation (the oracle).
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: IS "Who is bound"

### Fees, late fee and payments

28. There is no fee other than the late fee.
   - Kind: card world rule. Plan: never list.
   - Depends on: the rest of the account under Regulation Z (the US consumer credit rules) being specified.
   - Source: RD §1, §6.4, §12, §16.7; PD §13.2 R8 L1849; README.md § What was not attacked; CY §5 Statement, §6 area 6
29. A returned or reversed payment is not defined.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1853; README.md § Rules version 2
30. A payment overtaken by a higher payment number is never credited (versions 1 and 2), or is credited only if at most five behind (version 3).
   - Kind: card world rule. Plan: versions 3 to 7 (in progress) (version 3 repairs up to five behind).
   - Depends on: a storage slot for every payment would remove the limit of five.
   - Source: README.md § Sources and house rules; CY §10; WD §1 (Five rules versions), §8.3 (Payment numbers); decisions/regulation-z-gaps.md §1, Selection, What it obliges, What it forecloses
31. A payment more than five numbers behind the highest is lost: never credited, not rejected to the error file, and the holder can be charged a late fee for it.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Depends on: a storage slot for every payment would remove the limit of five.
   - Source: RD §5.6, §6.5, §11 HR-30 and HR-37, §13, §15; PD §13.2 L1851; decisions/regulation-z-gaps.md §1, Selection, What it obliges, What it forecloses
32. A late fee is never waived or reversed, even when a payment that arrives later would have met the minimum (Regulation Z 1026.10(c); also a payment stamped in time that arrives after the day closed).
   - Kind: card world rule. Plan: version 18 (fee reversal).
   - Source: RD §6.6, §11 HR-34, §13, §15; decisions/regulation-z-gaps.md §5, Selection
33. There are no days of courtesy before a late fee, and no State-law variation.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: RD §11 HR-34, §15 (When the fee is charged)
34. Nothing holds the late fee amounts to the Regulation Z limits (1026.52(b)(1)); the $30 and $41 defaults are the project's own.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: RD §2.1, §11 HR-33, §13, §15; PD §13.2 R8 L1849; CY §8.2 (note under the table)
35. Which late fee amounts are legally in force since a court vacated the 2024 rule is not established.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Depends on: an official text; an official text stating the amounts in force.
   - Source: RD §1, §13, §15; CY §8.2 (note under the table); decisions/regulation-z-gaps.md §6, Selection
36. Open: whether the default fee amounts change once an official text states the ones in force.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (open question).
   - Depends on: an official text stating the amounts.
   - Source: RD §13, §16.4
37. Open: whether the default first fee should sit below the smallest usual minimum payment.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (open question).
   - Source: RD §16.5
38. The minimum payment size is a house rule (the project's own value); no source read fixes it.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: RD §6.5, §11 HR-27, §13; PD §13.2 R8 L1849; README.md § Rules version 2
39. The payment cut-off at the end of the UTC day, at an invented receiving place, is a house rule.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: RD §2.2, §11 HR-1 and HR-26; PD §13.2 R8 L1849; README.md § Rules version 2; decisions/regulation-z-gaps.md §4, Selection
40. A missed minimum payment only marks the account and costs the late fee; credit decisions are not affected.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: RD §6.5, §11 HR-31
41. A payment frees spending room at the next settlement step with no hold on the funds.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: RD §11 HR-29
42. An account can take at most 65,535 payments, and nothing says or tests what an operator does after that.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: RD §2.3, §5.6; PD §13.2 L1855
43. A late fee can be at most $655.35.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: RD §2.1, §15 (Range of the amounts)
44. A statement whose due day falls after the next close, or after the simulated range, is never tested for payment.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: RD §6.5, §6.6; RS STMT-049

### Credit balances and merchant refunds

45. A credit balance is never paid back to the cardholder, neither on written request nor after six months (Regulation Z 1026.11(a)).
   - Kind: card world rule. Plan: version 14.
   - Depends on: interest landing first (for the six-month question); weighed again when interest lands.
   - Source: RD §1, §6.5, §11 HR-28, §12, §13, §16.3; PD §13.2 R8 L1849; README.md § Sources and house rules; decisions/regulation-z-gaps.md §2, Selection; sk-refunds:decisions/refunds.md §3 choice F, §4 What is given up, §6 q13
46. Merchant refunds do not exist, so no money is ever given back for a cleared purchase. The draft waits on 14 questions for the owner and a specialist.
   - Kind: card world rule. Plan: version 9.
   - Depends on: refunds.
   - Source: CY §6 (under the table); decisions/approval-life.md Selection; v7:rules/approval-parts-design.md §11; sk-refunds:decisions/refunds.md Status, §6; wire-edge:rules/wire-edge-mapping.md §10; DD §9; DQ Question 4
47. A drafted refund arrives already cleared: no authorization request, no pending refund shown to the cardholder, no answer to the merchant.
   - Kind: card world rule. Plan: version 13 (refund authorization).
   - Source: sk-refunds:decisions/refunds.md §3 choice B, §4 What is given up, §6 q2
48. A refund sent by mistake cannot be taken back, so a duplicate under a new number is credited twice.
   - Kind: card world rule. Plan: version 14.
   - Source: sk-refunds:decisions/refunds.md §4 What is given up, §6 q14
49. No deadline for a merchant to send a refund is checked, and a late one is not marked.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: sk-refunds:decisions/refunds.md §4 What is given up, §6 q12
50. The issuer never holds or reviews a refund that does not fit its purchase; it credits it at once.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: sk-refunds:decisions/refunds.md §3 choice C, §4, §6 q4 to q7
51. A refund that names no purchase counts against the last statement, so it can avoid that month's minimum payment.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: sk-refunds:decisions/refunds.md §3 choice D (W8, W11), §4, §6 q10
52. Late fees and interest charged before a refund arrives stay charged.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (the page says best weighed again after disputes).
   - Source: sk-refunds:decisions/refunds.md §3 choice D, §4 From interest, §6 q11
53. The cardholder gets no notice that a refund lowered what the statement asks for, and the statement is not rewritten.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: sk-refunds:decisions/refunds.md §3 choice D, §4 What is given up
54. Refunds carry no surcharge or currency difference.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: sk-refunds:decisions/refunds.md §4 What is given up
55. Money the issuer gives back on its own (goodwill, rewards, waived fees or interest) is not modelled.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: sk-refunds:decisions/refunds.md §4 What is given up
56. A refund beyond an account's fixed number of refund places would be rejected and never credited.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: sk-refunds:decisions/refunds.md §3 choice A, §4 What is given up, §6 q1
57. At the draft's refund rate a run longer than about three years hits the approvals-per-account ceiling.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: sk-refunds:decisions/refunds.md §3 choice A
58. The new refund consistency checks trust stored values, so only the oracle and worked cases catch a wrong split.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: sk-refunds:decisions/refunds.md §5
59. Generated refunds never exceed or misfit the purchase, and simulated cardholders do not react to refunds.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: sk-refunds:decisions/refunds.md §4 Generator

### Authorization: holds, reversal, clearing in parts

60. A purchase authorization cannot be reversed.
   - Kind: card world rule. Plan: versions 3 to 7 (in progress).
   - Depends on: comes after expiry (CY §6).
   - Source: RD §12; PD §13.2 R7 L1848; README.md § What was not attacked; CY §5, §6 area 5; WD §10
61. A clearing cannot come in parts; each approval gets one full clearing, although network rules are reported to allow several.
   - Kind: card world rule. Plan: versions 3 to 7 (in progress).
   - Depends on: comes after expiry (CY §6).
   - Source: RD §12; RD §5.5, §11 HR-11; RS AUTH-046; PD §13.2 R7 L1848; README.md § What was not attacked; CY §5, §6 area 5; WD §10, §12 (Clearing amount)
62. No clearing above or below the approved amount is generated.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (7 adds parts; PLAN.md does not name a clearing above the approved amount).
   - Depends on: needs rules for partial and excess clearing.
   - Source: WD §10, §12 (Clearing amount)
63. No request says whether its amount is an estimate, so every approval gets the same 7 day hold and there is no longer term for hotels or car hire.
   - Kind: card world rule. Plan: version 13.
   - Depends on: a stream that is to show hotels, car hire or other trades that authorize an estimate long before clearing.
   - Source: rules/approval-life-design.md §8, §11 q1; decisions/approval-life.md option 3, What is given up; v7:rules/approval-parts-design.md §12.1, §15 q1; v7:decisions/approval-life.md option 3, What would reopen; wire-edge:rules/wire-edge-mapping.md §8
64. No message lets a merchant extend a hold or raise the approved amount.
   - Kind: card world rule. Plan: version 13.
   - Depends on: same reopening condition as the estimate term.
   - Source: rules/approval-life-design.md §8; decisions/approval-life.md What is given up; v7:rules/approval-parts-design.md §12.1, §15 q2; v7:decisions/approval-life.md option 8
65. A hold ends only at a settlement step that closes a day, so it can outlast its term by up to a day.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (open question).
   - Source: rules/approval-life-design.md §8, §11 q2; v7:rules/approval-parts-design.md §12.1; decisions/approval-life.md What is given up
66. A hold's term starts when settlement confirms the approval, not on the day of approval.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: rules/approval-life-design.md §8; v7:rules/approval-parts-design.md §12.1
67. A clearing that arrives after its hold ended is always posted, even over the credit limit; none of the network's conditions for late clearing is asked.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: v7:rules/approval-parts-design.md §12.1; decisions/approval-life.md What is given up
68. A clearing above the approved amount, or with no confirmed approval, is posted in full and only flagged, although network rules require equal amounts for a final authorization.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: RD §6.3, §11 HR-10; README.md § Sources and house rules; v7:rules/approval-parts-design.md §12.1
69. A clearing is not compared with the merchant, category or issuer of its request. The same holds for reversals and draft refunds.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: RS AUTH-045; wire-edge:rules/wire-edge-mapping.md §4.4; v7:rules/approval-parts-design.md §4; sk-refunds:decisions/refunds.md §3 choice A
70. The merchant's 24 hours to send a reversal is not checked.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: v7:rules/approval-parts-design.md §12.1
71. The network's 60 minutes to release reversed credit is met only when settlement steps are at most an hour apart.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: v7:rules/approval-parts-design.md §12.1
72. Nobody forces a merchant to reverse the unused rest of a preauthorized purchase.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: v7:rules/approval-parts-design.md §12.1
73. A clearing part sent after the final part is posted and flagged, although network rules allow none.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: v7:rules/approval-parts-design.md §12.1, HR-L8
74. A partial reversal states the total reversed so far, not the replacement amount the network rule uses.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: v7:rules/approval-parts-design.md §12.1, HR-L5
75. A hold is released and a clearing posted only at the next settlement step, up to one step late, and the 60 minute step length is the project's own value.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: README.md § Sources and house rules; CY §2; INT Option A, What it obliges; INT What it obliges; CY §8
76. When the record-keeping half of an approved request arrives late, the hold is placed without checking the money still available.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: RD §6.3; RS SETTLE-030
77. An approval takes at most 32 clearing parts.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: v7:rules/approval-parts-design.md §3, §12 HR-L7, §12.1
78. An approval's storage place is never reused, so the table grows with run length and multi-year or endless runs are not covered.
   - Kind: program limit. Plan: **NOT IN THE PLAN** (the page keeps one byte free for a generation number).
   - Depends on: the engine lets a settlement step emit records, or a run is to cover several years or an endless stream.
   - Source: decisions/approval-life.md option 2, What would reopen; v7:decisions/approval-life.md option 2, What would reopen
79. An account holds at most 2,047 approvals per run, and the full-year setting must drop to 1,024.
   - Kind: program limit. Plan: **NOT IN THE PLAN** (from version 7).
   - Source: v7:rules/approval-parts-design.md §3, HR-L10; v7:decisions/approval-life.md Selection
80. The approval keeps only the sum of its clearing parts, not the day or statement of each part, which interest and disputes need.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Depends on: interest and disputes need it; clearing in parts.
   - Source: v7:rules/approval-parts-design.md §9, §11 (Interest, Disputes); DD §9; DQ What would follow
81. The time a partial reversal or part lowered a hold is not kept.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: v7:rules/approval-parts-design.md §9
82. Several wrong expiry, reversal and parts programs pass every consistency check.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: rules/approval-life-design.md §6 What they do not show; v7:rules/approval-parts-design.md §9
83. No consistency check reads the purchase count used for expiry.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: rules/approval-life-design.md §6 last table row
84. A repeated part number with a different amount or final mark is silently ignored, and nothing shows the lost money or release.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: v7:rules/approval-parts-design.md §7.1, §9, §13, §15 q3; v7:decisions/approval-life.md What is given up
85. The table cannot tell whether a part flagged as after the end was late or was overtaken by the final part.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: v7:rules/approval-parts-design.md §7.1, §9
86. Nothing shows whether a merchant forgot a reversal or the reversal was lost, or which of a crossing reversal and part came first.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: v7:rules/approval-parts-design.md §9
87. The cost of looking at every approval for expired holds once a day over a full year is not measured.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: engine/engine-design.md §4.1; PD §13.2 L1925
88. The length of an approval hold is a house rule and is not claimed to match card network rules.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1936

### Decisions, limits and answers

89. A declined request produces no answer record; only approvals are written out.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (16 adds a separate answer record for stand-in; PLAN.md does not say it answers declines).
   - Source: RD §3.5, §5.2, §16.2; RS WIRE-096; wire-edge:decisions/wire-edge.md Context; wire-edge:rules/wire-edge-mapping.md §4.2
90. A repeated or retransmitted request gets no second copy of its first answer.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (open question).
   - Depends on: an output record that is not an approval.
   - Source: RD §11 HR-12, §15 (Answer to a repeated request), §16.2; wire-edge:rules/wire-edge-mapping.md §4.3
91. The sender of a rejected message is told nothing.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: wire-edge:rules/wire-edge-mapping.md §6.3
92. There is no partial approval and no over-limit tolerance.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (none planned on the page).
   - Source: RD §5.3, §11 HR-8; RS AUTH-030; wire-edge:rules/wire-edge-mapping.md §8
93. There is no approval code.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (none planned on the page).
   - Source: wire-edge:rules/wire-edge-mapping.md §4.2, §8
94. No advice tells a merchant whether to retry a declined request.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (none planned on the page).
   - Source: wire-edge:rules/wire-edge-mapping.md §8
95. The network issues no transaction identifier; the sender picks the approval's place before asking.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (the page says area 4 or 10).
   - Source: wire-edge:rules/wire-edge-mapping.md §4.1, §8
96. No record changes an open account's credit limit or cycle day.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: RD §3.2, §5.1, §11 HR-13; RS AUTH-006
97. The credit decision rule has no published source and is a house rule.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: README.md § Sources and house rules
98. At most 16 requests per account are decided between two settlement steps; later ones count as declined and get no logged decision.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: RD §5.2, §5.3, §11 HR-7; README.md § Five minutes; CY §2; INT What it obliges; WD §4.4, §12
99. A request limit is set once and cannot be raised, lowered or removed.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: rules/mid-year-rule-design.md §4, §14.1; decisions/mid-year-rule.md What is given up; WD §8.3 (Second limits), WS WORLD-463
100. A request limit counts from zero when set; earlier requests in the cycle are not looked up.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: rules/mid-year-rule-design.md §4, §9.2, §14.2; decisions/mid-year-rule.md What is given up
101. A request decided before the limit existed counts again if repeated afterwards and can use up the limit.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: rules/mid-year-rule-design.md §5.4, §12; rules/mid-year-rule-examples.md K10, K14, K15
102. The request limit is a house rule that matches no published source, network or message.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: rules/mid-year-rule-design.md §3, §11 HR-M1 to HR-M7; decisions/mid-year-rule.md C5; PD §13.2 L1934
103. It has not been examined whether the cardholder is owed a notice of a request limit.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: rules/mid-year-rule-design.md §11
104. The request limit, its count and its refusals appear on no statement.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (18 covers what Regulation Z asks for; nothing says it asks for this).
   - Source: rules/mid-year-rule-design.md §6
105. An account can make only a set number of requests in a whole run (256 by default).
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: RD §2.1, §2.4
106. Every account reserves the same number of approval places, so the busiest sets the table size and unused places still take storage.
   - Kind: program limit. Plan: **NOT IN THE PLAN** (open question).
   - Depends on: whether the cost is too high at full scale.
   - Source: RD §15 (Approval slot ids, Size of the blocks), §16.1; CY §9; WD §9; CY §9, §11 item 1
107. A single amount or credit limit tops out at $999,999.99.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: RD §2.3, §11 HR-4

### Stand-in (the network answers when the issuer does not)

108. There is no stand-in: the issuer always answers, with no delay, silent period, advice or stand-in limit.
   - Kind: card world rule. Plan: versions 3 to 7 (in progress) (version 6).
   - Depends on: stand-in needs only issuer delay and silence, not acquirers (CY §6).
   - Source: RD §4.1, §12; PD §13.2 R6 L1847; README.md § intro, What was not attacked; README.md § intro; CY §5, §6 area 4, §10; WD §10; engine/engine-design.md §3.2, §7, §8 Deferred 1
109. The version 7 design is built without stand-in, so a version 6 run is refused under it.
   - Kind: card world rule. Plan: versions 3 to 7 (in progress) (versions 6 and 7 are built apart).
   - Source: v7:rules/approval-parts-design.md §1, §4, §11
110. Stand-in limits do not build up over the days of a multi-day outage.
   - Kind: card world rule. Plan: version 16.
   - Source: v6:rules/stand-in-design.md §14, §17 q1
111. The network's answer takes effect where the request sits in the input, and no record carries the time of an answer.
   - Kind: card world rule. Plan: version 16 (reading: the plan's separate answer record).
   - Source: v6:decisions/stand-in.md What is given up; wire-edge:rules/wire-edge-mapping.md §4.2, §10
112. What the late issuer would have answered leaves no trace.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (16 names a separate answer record; the page does not say it covers this).
   - Source: v6:decisions/stand-in.md What is given up
113. Stand-in declines are never reported to the issuer.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: v6:rules/stand-in-design.md §13 HR-S5, §15; v6:decisions/stand-in.md
114. One decline code covers all three stand-in limits and an overtaken request number.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: v6:rules/stand-in-design.md §13 HR-S7, §15; v6:decisions/stand-in.md
115. A late request overtaken by a higher number is declined although nobody answered it.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: v6:rules/stand-in-design.md §8, §15; v6:decisions/stand-in.md
116. An approval whose advice never arrives and is never cleared stays pending for the whole run.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: v6:rules/stand-in-design.md §7, §13 HR-S16, §15; v6:decisions/stand-in.md
117. The advice amount is not compared with the request amount.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: v6:rules/stand-in-design.md §3, §13 HR-S5, §15
118. There is one stand-in limit per approval, not one per transaction category.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: v6:rules/stand-in-design.md §14
119. A merchant that gets an answer too late does not take its request back.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (open question).
   - Source: v6:rules/stand-in-design.md §17 q2
120. Issuer down, request undeliverable and answer late are treated as one case.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: v6:rules/stand-in-design.md §14
121. Stand-in checks no card verification value, online authentication value or chip cryptogram.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Depends on: the card year has none of these data.
   - Source: v6:rules/stand-in-design.md §14
122. The network cannot decline in stand-in because it sees fraud on a range of cards.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: v6:rules/stand-in-design.md §14
123. The issuer cannot block stand-in for card ranges, and no other provider can answer in the network's place.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: v6:rules/stand-in-design.md §14
124. Stand-in does not refuse a request that the presentment check at the first step refused.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (the page says a later version).
   - Depends on: stand-in.
   - Source: FP §4 "What follows it"
125. A request beyond the 16-entry decision log gets no answer and no log entry, although the network may have counted its approval.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: v6:rules/stand-in-design.md §5.3, §10, HR-S11; wire-edge:rules/wire-edge-mapping.md §4.3, HR-W6
126. When a midnight settlement step is missing, one day can use more than one day's stand-in limits.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: v6:rules/stand-in-design.md §6
127. The real race, where network and issuer both answer one request, cannot happen in the model and is not attacked.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: v6:rules/stand-in-design.md §10; v6:decisions/stand-in.md What is given up
128. Stand-in decision latency (measurement P6) is not measured.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Depends on: rules defining stand-in; the rules must define stand-in.
   - Source: RESULTS.md § Measurements, Measurements year; PS PROOF-397; PD §12.3 P6 L1785
129. A lost advice leaves no mark, and no check or daily list repairs it.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: v6:rules/stand-in-design.md §10; v6:decisions/stand-in.md option 3
130. Stand-in approvals are left out of the reconciliation break count.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: v6:rules/stand-in-design.md §6, §10, §15
131. Saved checkpoints come right after the daily reset, so a program that never saves the network's counters passes unless special streams and kills are added.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN** (the page says suites must add them).
   - Source: v6:rules/stand-in-design.md §10
132. No table check says who should have answered a request.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: v6:rules/stand-in-design.md §9, §10

### Mid-year rules changes

133. A running year cannot move to rules version 6.
   - Kind: card world rule. Plan: version 16 (5 to 6).
   - Depends on: a change to 6 would need a conversion or a weaker check.
   - Source: v6:rules/stand-in-design.md §12, §17 q3; v6:decisions/stand-in.md; v7:rules/approval-parts-design.md §1, §11; sk-refunds:decisions/refunds.md §4
134. A running year cannot change between any other rules versions (3 to 4, 3 to 5, to 7, to refunds).
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (16 names 5 to 6 only).
   - Depends on: a change to 6 would need a conversion or a weaker check.
   - Source: v6:rules/stand-in-design.md §12, §17 q3; v6:decisions/stand-in.md; v7:rules/approval-parts-design.md §1, §11; sk-refunds:decisions/refunds.md §4; rules/mid-year-rule-design.md §2, §9.2, §10.3; rules/mid-year-rule-specs.md SWITCH-037; engine/engine-design.md §5.7; RD §1, §2.1; PD §13.2 R4 L1845
135. A rule cannot be taken away: going back to version 4 after a limit is set is outside the rules and nothing in the saved table prevents it.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: rules/mid-year-rule-design.md §9.2, §12; engine/engine-design.md §5.7; PD §13.2 R4 L1845
136. A rules change after the first request-limit record is not supported.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 R4 L1845
137. A change of version cannot change the meaning of bytes in use or the number or kinds of fixed-size state records.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: rules/mid-year-rule-design.md §9.2; RD §12
138. A rule nobody foresaw cannot be shown as added mid-year: the stream description file names the new version from January, and no successor file naming its predecessor is defined.
   - Kind: card world rule. Plan: version 16 (successor manifest).
   - Source: PD §13.2 R4 L1844; rules/mid-year-rule-design.md §9.2; decisions/mid-year-rule.md Question 3, What is given up, next step; CY §6 (area 7)
139. A year built under one rules version cannot be resumed under another that uses a different number of storage slots.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: DD §9; DQ Question 1; RD §12
140. The account record for authorizations keeps only two spare bytes for another added rule.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: decisions/mid-year-rule.md What is given up
141. The program may stop on a saved table whose request count is above the limit.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: rules/mid-year-rule-specs.md Tables outside the rules; engine/engine-design.md §3.5
142. A saved table does not say which rules version wrote it, so a version 5 table can be handed to version 4 and the limits silently stop.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: engine/engine-design.md §5.7 What this does not show; rules/mid-year-rule-design.md §12 Version in the savepoint header
143. The check before a version change also refuses a harmless malformed or damaged limit record.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: rules/mid-year-rule-design.md §10.3; rules/mid-year-rule-examples.md Y8
144. Which rules version ran before a change rests only on the program's own record; no saved byte or output shows it.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §9.7 L1441, L1460, §13.2 R4 L1843; PS PROOF-1307; CY §6 (area 7); rules/mid-year-rule-design.md §9, §9.1, §10.1, §12; decisions/mid-year-rule.md Selection; rules/mid-year-rule-examples.md Y2
145. Forged run records, kill evidence and hashes would pass the comparison of a changed run.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PS PROOF-1310; rules/mid-year-rule-design.md §10.5; rules/mid-year-rule-specs.md SWITCH-049; rules/mid-year-rule-examples.md Y17
146. A program built to lie about its rules version would pass.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: rules/mid-year-rule-design.md §10.5; rules/mid-year-rule-examples.md Y17
147. The version change is never tried at a save point after the first limit record.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: rules/mid-year-rule-design.md §10.3; rules/mid-year-rule-specs.md SWITCH-049
148. For streams longer than 92 days only three change points are tried.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: rules/mid-year-rule-design.md §10.1; rules/mid-year-rule-specs.md SWITCH-025
149. The claim is shown only for a pure extension with one more processing step.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: rules/mid-year-rule-design.md §9.2; decisions/mid-year-rule.md Question 5, What is given up
150. Saved-table checks miss a request count that is too low and several named wrong programs.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: rules/mid-year-rule-design.md §7 What they do not show; PD §8 L1040, §13.2 L1932
151. A year wrongly run back on version 4 cannot be recognised from the saved table alone.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: rules/mid-year-rule-design.md §14.3; PD §13.2 L1933
152. A checker given only one table skips the two checks that need an earlier table or the input.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: rules/mid-year-rule-design.md §7; rules/mid-year-rule-specs.md LIMIT-048
153. The generated year lacks cases the change needs (a checkpoint inside a settlement window, an overtaken payment, one late fee case), so a second stream is written by hand.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: rules/mid-year-rule-design.md §10.4; rules/mid-year-rule-examples.md The stream Z
154. Two runs being equal says nothing about whether the limit rule is right.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: rules/mid-year-rule-design.md §9.1, §9.3
155. At the fast test scale the change is not shown for a whole year.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §9.7 L1458
156. A changed run is tried in one stage layout only and not under storage faults, lost writes, failed calls, exhaustive or outside kills.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §3 L476, §13.2 L1930; PD §13.2 L1931

### Disputes and chargebacks

157. There are no disputes, so a cardholder cannot contest a flagged or wrong posting.
   - Kind: card world rule. Plan: version 11.
   - Depends on: refunds land first (CY §6); must name the posting, not the approval; the 60-day notice period still needs a source.
   - Source: RD §1, §12, §15 (Clearing against a declined request); README.md § What was not attacked, Rules version 2; CY §5 Disputes, §6 area 8; WD §10; rules/approval-life-design.md §7; v7:rules/approval-parts-design.md §11; sk-refunds:decisions/refunds.md §4 From disputes; wire-edge:rules/wire-edge-mapping.md §7, §10; PD §13.2 L1853
158. The dispute rules are specified but not built, and the draft has no owner ruling.
   - Kind: program limit. Plan: version 11.
   - Source: DS intro; DQ Status; DD line 1
159. The network's side does not exist: nothing is recovered from a merchant or acquirer, the issuer bears every credit, and nothing may be called a chargeback.
   - Kind: card world rule. Plan: version 19.
   - Depends on: acquirers.
   - Source: DD §1, §9, §12; DQ Question 4, Context, What Only Julian Can Decide 1
160. No merchant answers a dispute, so a verdict has no cause inside the simulation.
   - Kind: card world rule. Plan: version 19 (the page does not place this).
   - Source: DQ Question 4
161. Five kinds of billing error in Regulation Z 1026.13(a) (kinds 2, 4, 5, 6 and 7) are not modelled.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: DD §12, HR-D2; DQ Question 4 "Kinds of error"
162. Claims and defences against the merchant (Regulation Z 1026.12(c)) are not modelled.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: DD §12; DQ Context table
163. A cardholder cannot withdraw a claim.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: DD §12; DQ "Given up"
164. Further notices after a denial (1026.13(g)(4)) are not modelled.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: DD §12
165. One dispute per purchase: another error or another part of the same item cannot be claimed.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: DD HR-D3, §8 q8; DQ "Given up", What Only Julian Can Decide 8
166. Liability for unauthorized use is zero by house choice, so the $50 limit binds nowhere.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: DD §4, HR-D7, §7.1; DQ Context table
167. A disputed amount must not cost the grace period of the undisputed amounts.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (interact once both exist; PLAN.md does not name it).
   - Depends on: interest and disputes both present.
   - Source: ID §7; DD §9; DQ What would follow
168. Interest on an amount found wrong is not given back with the credit (1026.13(e)(1)).
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Depends on: interest and disputes both present.
   - Source: ID §7; DD §9; DQ What would follow
169. A denied item does not get back a grace period the account had.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Depends on: interest and disputes both present.
   - Source: DD §9; DQ What would follow
170. Payments are not applied so as to spare a disputed amount.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Depends on: interest and disputes both present.
   - Source: DD §9; DQ What would follow
171. The date a dispute credit is made is stored nowhere, and interest on daily balances needs it.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Depends on: interest.
   - Source: DD §7, §9, §11
172. Open ruling: whether disputes land before interest and fees.
   - Kind: card world rule. Plan: version 11 (open ruling on the page).
   - Source: DQ What Only Julian Can Decide 2; DD §8 q2
173. Open ruling: whether silence by the issuer credits the cardholder in full.
   - Kind: card world rule. Plan: version 11 (open ruling on the page).
   - Source: DQ What Only Julian Can Decide 3; DD §8 q3
174. Open ruling: how much of a minimum payment may be withheld.
   - Kind: card world rule. Plan: version 11 (open ruling on the page).
   - Source: DQ What Only Julian Can Decide 4; DD §8 q4
175. Open ruling: whether a purchase may be disputed before a statement shows it.
   - Kind: card world rule. Plan: version 11 (open ruling on the page).
   - Source: DQ What Only Julian Can Decide 5; DD §8 q5, HR-D6
176. Open ruling: whether disputes may take one byte of the approval record.
   - Kind: card world rule. Plan: version 11 (open ruling on the page).
   - Source: DQ What Only Julian Can Decide 6; DD §8 q6
177. Open ruling: whether a claim of unauthorized use may come at any time.
   - Kind: card world rule. Plan: version 11 (open ruling on the page).
   - Source: DQ What Only Julian Can Decide 7; DD §4, §8 q7; DS DISP-035
178. Open choice: payments after the due day still count when a late fee is judged again.
   - Kind: card world rule. Plan: version 11 (open choice on the page).
   - Source: DD §6, §8 second table, §14, HR-D9
179. Open choice: a fully credited late fee does not make the next one a repeat fee.
   - Kind: card world rule. Plan: version 11 (open choice on the page).
   - Source: DD §6, §8 second table, §14, HR-D10
180. Open choice: how much late fee may be withheld (all owed from before the claim, and all of a later repeat fee above the first amount).
   - Kind: card world rule. Plan: version 11 (open choice on the page).
   - Source: DD §8 second table, §14; DD §5, §8 second table, §14
181. Open choice: the past due mark stays after a credit shows the smaller minimum was met.
   - Kind: card world rule. Plan: version 11 (open choice on the page).
   - Depends on: anything that reports from the mark.
   - Source: DD §8 second table, §14, HR-D11
182. Interest and disputes are not designed together: both drafts claim rules version 4 and the same statement flag bit.
   - Kind: card world rule. Plan: version 8 (and 11; PLAN.md step 2 map fixes numbers and bits).
   - Source: DD §1, §3, §9; ID §2, §7
183. No dispute letters are produced; they are only states in the export, because the engine cannot emit records.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Depends on: record emission (engine request 4).
   - Source: DD §12; DQ "Given up"
184. An account can make at most 8 claims in a run by default, refused ones included.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: DQ Question 1; DD §2, HR-D1
185. A statement's figures no longer add up by themselves, because dispute credits are only in the dispute records.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: DD §7; DQ Question 3
186. A verdict that arrives in time but is settled after the deadline counts as too late, and no check can tell.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: DD §4 Endings
187. The 30 day written acknowledgement is met by construction only, and no attack on it is claimed.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: DD §4, §7.1, HR-D5; DQ Question 2
188. Both programs could misread "two complete billing cycles" alike; only hand-worked dates guard it.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: DQ The Attack That Lands With It
189. No dispute deadline falls on 29 February 2028.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: DQ Question 2
190. Where the two late fee amounts differ, the late fee check accepts either order of credit and due test.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: DS Lines of version 3 table, row INV-036 and INV-037
191. Dispute text and dispute checks are not compared between the two programs.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: DS "Lines of version 3 that read differently", row Who is bound

### Statements

192. Statements do not list each purchase with the seller's name and place (Regulation Z 1026.7(b)(2)).
   - Kind: card world rule. Plan: version 18.
   - Source: RD §6.4, §13; README.md § Sources and house rules; decisions/regulation-z-gaps.md §7; wire-edge:rules/wire-edge-mapping.md §8
193. Statements show payments as one sum, without each payment or credit and its date.
   - Kind: card world rule. Plan: version 18.
   - Depends on: a storage slot for every payment.
   - Source: RD §6.4, §13, §15 (Number of payments on a statement); README.md § Sources and house rules; decisions/regulation-z-gaps.md §7, What it obliges, What would reopen
194. Statements carry no address for billing error notices and no billing rights statement.
   - Kind: card world rule. Plan: version 18.
   - Source: RD §6.4, §13; DD §12; decisions/regulation-z-gaps.md §7, Selection
195. Statements carry no minimum payment warning or repayment estimates (Regulation Z 1026.7(b)(12)).
   - Kind: card world rule. Plan: version 18.
   - Depends on: decided together with interest; interest, which makes them computable.
   - Source: RD §6.4, §13; PD §13.2 R8 L1849; decisions/regulation-z-gaps.md §7, What would reopen; ID §12, §4.5; IQ Recommended First Slice "Given up", "What follows"
196. The minimum payment is not shown with the grouping Regulation Z 1026.7(b)(13) asks for.
   - Kind: card world rule. Plan: version 18.
   - Source: RD §6.4, §13
197. The late fee warning gives the run's highest fee, not the fee that applies to this account.
   - Kind: card world rule. Plan: version 18.
   - Source: RD §6.4, §15 (The late fee that may be imposed)
198. Statements do not explain the balance the interest rate was applied to, or name the method with a telephone number.
   - Kind: card world rule. Plan: version 18.
   - Source: ID §12, §1 table
199. In versions 1 and 2 statements name no late fee, and in version 3 only the text form names it, not the stored record.
   - Kind: card world rule. Plan: version 18 (the page says repaired in version 3 text form only).
   - Source: decisions/regulation-z-gaps.md §3, Selection, What it obliges
200. The card year does less than Regulation Z asks in several places; the overview says they are stated, not repaired, except two in version 3.
   - Kind: card world rule. Plan: version 18 (18 covers the statement contents only).
   - Source: CY §10; README.md § Sources and house rules
201. Statements are treated as delivered electronically the day they are cut, with no mail or delivery lag.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: RD §11 HR-15, §15 (Delivery day)
202. Purchases, payments and late fees after an account's last statement close appear on no statement.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: RD §6.4; RS STMT-028, STMT-044, STMT-062
203. The date an account was opened is not stored, so after missed settlement steps a new account can get statements for days before it opened.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: RD §6.4; RS STMT-008

### Card, front of the path and tokens

204. How the card was presented is missing: terminal, chip, stripe or online checkout, and point of sale conditions.
   - Kind: card world rule. Plan: version 10.
   - Source: CY §5 Terminal, §6 area 10; WD §10; wire-edge:rules/wire-edge-mapping.md §8
205. No chip, magnetic track or cardholder check data exists.
   - Kind: card world rule. Plan: version 10 (the page says facts without cryptography).
   - Source: wire-edge:rules/wire-edge-mapping.md §8
206. Merchants send no local date and time.
   - Kind: card world rule. Plan: version 10.
   - Source: wire-edge:rules/wire-edge-mapping.md §8
207. Open ruling: whether front of the path moves ahead of disputes and tokens, and ahead of or after tokens.
   - Kind: card world rule. Plan: version 10 (open ruling on the page).
   - Source: FP §6 q4, §4 "Place in the landing order"; TK §6 q5
208. Open ruling: whether a failed online authentication ends the checkout with no request.
   - Kind: card world rule. Plan: version 10 (open ruling on the page).
   - Source: FP §6 q5
209. Open ruling: whether this area may take bytes held for stand-in and for the life of an approval.
   - Kind: card world rule. Plan: version 10 (open ruling on the page).
   - Source: FP §6 q6, §4
210. Front of the path is a draft only; nothing is built or specified and no option is chosen.
   - Kind: program limit. Plan: version 10.
   - Source: FP Status
211. There are no card numbers, tokens, virtual card numbers or card controls; an account is just a number with no expiry date.
   - Kind: card world rule. Plan: version 12.
   - Source: RD §11 HR-23, §12, §15 (Routing); PD §13.2 R13 L1881; README.md § What was not attacked; CY §5 Card or wallet, §6 area 9; WD §1, §10; wire-edge:rules/wire-edge-mapping.md §4.1, §8, §10
212. Real card numbers are not used.
   - Kind: card world rule. Plan: never list.
   - Source: RD §11 HR-23, §12, §15 (Routing); CY §5 Card or wallet, §6 area 9; WD §1, §10
213. Tokens and virtual cards are a draft only; nothing is built or specified.
   - Kind: program limit. Plan: version 12.
   - Source: TK Status
214. There is no card and terminal dialogue (application selection, data lists, contactless kernels, chip data).
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: FP Question 1, §6 q1
215. There are no authentication messages, challenge screens or device keys for online checkout.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: FP Question 1 table, §4
216. There is no offline card authentication, terminal risk check or floor limit; every request goes online.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: FP Question 1 table, §4 "What is given up"
217. There is no PIN, signature or device unlock.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: CY §1; v6:rules/stand-in-design.md §14; FP Question 1 table
218. There is no key management and there are no message authentication codes.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (keys are out of scope on the wire page).
   - Source: CY §1 What it is not; wire-edge:rules/wire-edge-mapping.md §3, §8
219. There is no real EMV chip card cryptography; the planned cryptogram is a house keyed hash, cut short, with a readable key.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: CY §1; FP Question 1 table, §4 "The value", §6 q2
220. There is no magnetic stripe data or static code, so a copied stripe is not detected.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: FP Question 1 table, §4 "What is given up"
221. Entry mode is proven only for chip, contactless and authenticated online checkout; a downgrade to swipe is believed.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: FP §4 "What is given up"
222. A stolen but genuine card is not detected.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: FP §4 "What is given up"
223. There are no limits or refusals that differ by how the card was presented.
   - Kind: card world rule. Plan: version 17 (limits by entry method).
   - Depends on: stand-in.
   - Source: FP Question 3, §6 q3
224. There is no card transaction counter; reuse is caught only through the request number.
   - Kind: card world rule. Plan: version 17 (card counter).
   - Source: FP Question 4, §4 "What follows it"
225. Network and issuer do not each check the card's evidence with keys of their own.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: FP Question 2
226. A wallet token is not an entry mode, and that a token was read is not recorded by the front of the path.
   - Kind: card world rule. Plan: version 12 (the page places it in the tokens area).
   - Depends on: tokens (area 9).
   - Source: FP Question 1 wallet row
227. A token is only checked against its mapping and never swapped for the account; a real swap needs a stage in front of the engine.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Depends on: a stage in front of the engine.
   - Source: TK Question 2, §6 q1
228. The presented token number contains the account, so it hides nothing.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: TK Question 2, §4 "What is given up"
229. There is no token cryptogram; the channel is what the input claims.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (the page says a later version).
   - Depends on: the front of the path.
   - Source: TK §4 "What is given up", "What follows it"
230. Only two tokens and one virtual card per account for a whole run, none replaced.
   - Kind: card world rule. Plan: version 17 (a slot per card number).
   - Depends on: an engine grant (request 5).
   - Source: TK Question 1, §4 "What is given up", "What follows it", §6 q2
231. A token or virtual card cannot be suspended and resumed.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (the page says a later version).
   - Source: TK §4 "What is given up"
232. What a virtual card approved is never given back after a reversal, expiry or smaller clearing.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (the page says it can follow after the life of an approval).
   - Depends on: the life of an approval.
   - Source: TK Question 3, §6 q4
233. Open ruling: whether the network declines a virtual card when the issuer is late.
   - Kind: card world rule. Plan: version 12 (open ruling on the page).
   - Depends on: stand-in.
   - Source: TK §4 "With stand-in", §6 q3
234. The table does not say which card number or token made an approval.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: TK §4 "What is given up"
235. An expired credential stays usable until the next settlement step when a step is missing.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: TK Question 4
236. Run settings needing a ninth digit for the account within its issuer are refused.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: TK §4 "Presented number"
237. The decline code does not tell a wrong card value from a contradiction.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: FP §4 "What is given up"
238. "No refused request is approved" is claimed only for well formed input.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: FP §4 Invariants
239. The cost of one keyed hash per authorization is unmeasured.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN** (the page says report it with this version).
   - Source: FP Question 2 table, recommendation
240. A clearing under a different card number than its approval cannot be expressed, so it is never attacked.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: TK §4 "What is given up"
241. The engine's ownership check no longer catches a processing step writing into settlement's bytes; a test must hold it.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: TK §4 "What is given up"

### Parties, network and settlement

242. There are no acquirers (merchants' banks); all records enter as if from one.
   - Kind: card world rule. Plan: version 10.
   - Depends on: arrives with the first area that needs a second party.
   - Source: CY §5 Acquirer, §6, §10; WD §10; wire-edge:rules/wire-edge-mapping.md §6.1, §6.2, §8, §10
243. No settlement positions (who owes whom between the parties) are kept, so nothing shows they sum to zero and there is no settlement date or reconciliation.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (pages say at the latest area 10; PLAN.md line 10 does not name it).
   - Depends on: needs acquirers (CY §6).
   - Source: RD §12; PD §13.2 R5 L1846; CY §5 Settlement between parties, §6, §11 item 3; WD §10; wire-edge:rules/wire-edge-mapping.md §6.1, §6.2, §8, §10
244. Open: whether settlement positions need more storage than one run-wide record once there are several acquirers.
   - Kind: program limit. Plan: **NOT IN THE PLAN** (open).
   - Depends on: several acquirers.
   - Source: CY §11 item 3
245. The card network is invented: routing is only an issuer number, and response codes are the project's own.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: RD §5.3, §11 (opening text) and HR-9; CY §5 Network routing
246. A merchant is only a number and a category, and neither is used by any rule.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: RD §3.2; RS WIRE-084; CY §5 Merchant; CY §8.1 (ISO 18245 row)
247. There is no interchange and no transfer between banks.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: CY §1
248. There is no cash back or surcharge.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (none planned on the page).
   - Source: wire-edge:rules/wire-edge-mapping.md §8

### Accounts, time, currency and the generated world

249. There is only one currency, US dollars, with no conversion.
   - Kind: card world rule. Plan: never list.
   - Source: RD §2.3, §11 HR-3; CY §1; WD §12 (Currency and time); wire-edge:rules/wire-edge-mapping.md §8
250. There is no debit.
   - Kind: card world rule. Plan: never list.
   - Source: CY §1
251. There are no cash advances.
   - Kind: card world rule. Plan: never list.
   - Source: ID §5, §12, §8 row 3; IQ Question 4, What follows, What Only Julian Can Decide 3
252. There are no installment plans.
   - Kind: card world rule. Plan: never list.
   - Source: CY §1; v7:rules/approval-parts-design.md §12.1
253. Accounts are never closed.
   - Kind: card world rule. Plan: never list.
   - Source: WD §4.1; sk-refunds:decisions/refunds.md §3 choice C
254. There are no time zones and no leap seconds.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: RD §2.2, §11 HR-1 and HR-26; WD §2.1, §12 (Currency and time); CY §5 Payment
255. Cycle days run from 1 to 28 only, with no month-end rule.
   - Kind: card world rule. Plan: **NOT IN THE PLAN**.
   - Source: WD §2.2, §12 (Cycle days)
256. All accounts are opened before the year starts; none opens during it.
   - Kind: card world rule. Plan: **NOT IN THE PLAN** (the page says the full year area).
   - Source: WD §4.1, §10 Full year
257. A run is a function of one finished input file; nothing outside can react during the run and there is no live listener.
   - Kind: program limit. Plan: never list.
   - Source: INT What it foreclosed; CY §10; wire-edge:decisions/wire-edge.md option 1, Selection, What is given up
258. Generated traffic has no seasonal or day-of-week pattern.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: WD §10 Full year
259. Account activity is only mildly skewed, with no steeper spread for performance work.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Depends on: the world part must offer a skewed stream.
   - Source: WD §13 item 2; PD §12.3 P1 L1780
260. Each simulated cardholder keeps one payment habit for the whole run.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: WD §2.4, §12 (Behaviour of a payer)
261. Simulated cardholders never react to a late fee, a past-due mark or a request limit.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: WD §4.6, §12 (A cardholder's view of fees); WD §4.7, §12 (Cardholders and limits)
262. An error in the model that drives the generator can make the generated world less realistic.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: WD §4.5
263. It holds no real data, and the generation settings are not statistics about real cardholders.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: CY §1; WD §1
264. It is not a payment product and nothing is certified or conformant.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: README.md § intro; CY §1
265. There is no wall clock, network connection or user interface.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: CY §1
266. What generating a large year costs is open; the reference model may visit every approval at every settlement step.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: WD §13 item 1

### Message formats (ISO 8583 and ISO 20022)

267. No program reads or writes published card message formats; only a field mapping document exists.
   - Kind: program limit. Plan: converter (no version number).
   - Depends on: card numbers and acquirers (areas 9 and 10).
   - Source: wire-edge:decisions/wire-edge.md Selection, What is given up; wire-edge:rules/wire-edge-mapping.md intro, §1
268. Which message format the converter does first is undecided.
   - Kind: documentation only. Plan: converter (no version number).
   - Depends on: falls due with the converter.
   - Source: wire-edge:decisions/wire-edge.md Selection
269. The field mapping covers rules versions 1 to 5 only; rows for later areas are owed.
   - Kind: documentation only. Plan: converter (no version number).
   - Depends on: each area adds its rows when it lands.
   - Source: wire-edge:rules/wire-edge-mapping.md intro, §10; wire-edge:decisions/wire-edge.md Selection
270. The round trip from records to messages and back has never been run.
   - Kind: proof check or attack. Plan: converter (no version number).
   - Depends on: a converter.
   - Source: wire-edge:rules/wire-edge-mapping.md §12; wire-edge:decisions/wire-edge.md The Attack
271. Messages from anyone else cannot be read, because foreign identifiers cannot be matched to approvals.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Depends on: someone has messages of their own to bring.
   - Source: wire-edge:decisions/wire-edge.md option 3, What is given up, What would reopen; wire-edge:rules/wire-edge-mapping.md §9.2
272. Damaged, repeated or contradictory streams have no message form, and a wrong-issuer request cannot be written in ISO 8583.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: wire-edge:decisions/wire-edge.md What is given up; wire-edge:rules/wire-edge-mapping.md §4.1, §9.1, HR-W9, §12
273. Account openings, payments and request limits have no card message and would need a companion file.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: wire-edge:rules/wire-edge-mapping.md §5, §9.2, HR-W7
274. A run could not be resumed part way from converted messages.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: wire-edge:rules/wire-edge-mapping.md §9.1

### Limits of the program: engine and saved files

275. Each record yields only emit or not: responses, advices, statement lines and network advices are not produced as records, and ended approvals cannot leave the table. The engine cannot emit records.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Depends on: needs record emission in the engine (INT What would reopen it); NC-CORE engine work; Operator ABI v2 (the next version of the engine's plug-in interface).
   - Source: INT C6, Option A, Selection; CY §2; CY §11; INT Option F; engine/engine-design.md §8 request 4; decisions/approval-life.md What would reopen; v6:decisions/stand-in.md What would reopen
276. The engine has no tracked access to a second state slot from a processing step.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Depends on: NC-CORE engine work.
   - Source: CY §11; INT Option F; engine/engine-design.md §8 request 5
277. The engine cannot reject a record with an application reason code.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Depends on: NC-CORE engine work.
   - Source: CY §11; engine/engine-design.md §8 request 6
278. Every commit after a settlement step writes and hashes the whole table, because the engine cannot mark only written pages. No engine test pins the rule.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Depends on: needs engine dirty marking by written page; NC-CORE engine work.
   - Source: README.md § Open breaks; BREAKS.md B-047; CY §2, §9; INT C7; CY §9, §11; INT Selection; engine/engine-design.md §4.4, §7 Work finding, §8 request 3
279. The engine does not tie a savepoint (saved copy of the account table) to its input file.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Depends on: NC-CORE engine work.
   - Source: CY §11; engine/engine-design.md §5.2, §8 request 1
280. The engine takes no lock on the savepoint.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Depends on: NC-CORE engine work.
   - Source: CY §11; engine/engine-design.md §5.4 The lock, §8 request 7
281. The engine cannot require record checksums, so a cleared checksum flag lets any content through.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Depends on: NC-CORE engine work.
   - Source: CY §11; engine/engine-design.md §5.2, §8 request 2; BREAKS.md B-007
282. The engine does not bound or report a jump in the save number; after a large jump nothing is saved again, though the run reports success.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Depends on: NC-CORE engine work.
   - Source: CY §11; engine/engine-design.md §5.5, §8 request 8; PD §16 L2185, §10 N3
283. The engine keeps no digest of the committed output files, so altered bytes in saved output are not noticed at restart.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Depends on: NC-CORE engine work; a check at restart belongs in the savepoint header, which the engine owns.
   - Source: CY §11; engine/engine-design.md §5.2, §8 request 9; README.md § Open breaks; BREAKS.md B-003; PD §13.2 L1821, §10 N2 L1473, §12.1 L1753, §16 L2185, Decisions L2068
284. The engine restores a savepoint numbered zero without checking its place in the input.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: engine/engine-design.md §5.4, §8 request 10
285. Used without the card year's start checks, the engine accepts a wrong stream, two processes on one directory, lost saved tables, an early end marker and other bad inputs.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: README.md § Open breaks; PD §10 L1470-L1493
286. The engine does not tell "no savepoint yet" apart from "savepoint files missing while outputs hold records".
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: PD §16 request 1 L2187, §10 N4
287. If a run dies before logging a saved point and the images are then deleted, the next start begins again with no warning.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: PD §2.2 L353
288. A savepoint taken before the first settlement step cannot be resumed, and one is not refused when only late fee amounts differ.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: engine/engine-design.md §5.2, §5.4 untagged image, §7 Untagged image
289. Export, check and report cannot tell when the last saved point and its log lines are both gone.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1829; README.md § Five minutes
290. The engine never makes an output file's directory entry durable before counting records in it.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: PD §6.4 L827, §16 request 3 L2189, §10 L1493
291. A power loss after a failed directory sync can leave no valid savepoint, so every record must be replayed.
   - Kind: program limit. Plan: **NOT IN THE PLAN** (B-072, accepted; the page says a fix can be added at any time).
   - Depends on: a later directory sync reaching the disk, per state design §5.1; closing it costs one extra whole-image write at each restart.
   - Source: README.md § Open breaks; BREAKS.md B-072; PD §6.6 L888-L905, §13.2 L1890, §16 request 4 L2190
292. After a fresh start whose directory sync failed, a power loss can bring back an old savepoint beside new short outputs.
   - Kind: program limit. Plan: **NOT IN THE PLAN** (B-095).
   - Source: README.md § Open breaks; PD §13.2 L1894
293. Safe Rust can reach undefined behaviour through the engine's state table.
   - Kind: program limit. Plan: **NOT IN THE PLAN** (B-088; a decision document is proposed on a branch).
   - Source: README.md § Open breaks; BREAKS.md B-088
294. A run directory is safe only while no other program changes it; swaps and same-length edits can go unnoticed and give a wrong result with success.
   - Kind: program limit. Plan: **NOT IN THE PLAN** (B-013, B-074, B-093).
   - Source: README.md § Open breaks; PD §13.2 L1912, §2.2 L349; engine/engine-design.md §5.4 Plain files, What the start checks hold for; engine/engine-design.md §5.5
295. If the run directory is moved away mid-run and replaced, the run may overwrite files there.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1913
296. A lock file removed by hand lets a second command in.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1914
297. A named pipe in place of a saved or output file hangs export, check, report or compare.
   - Kind: program limit. Plan: **NOT IN THE PLAN** (B-103).
   - Source: README.md § Open breaks; PD §13.2 L1915
298. Export can still replace files of a run directory through mounts, links or special Linux paths, or without a target path.
   - Kind: program limit. Plan: **NOT IN THE PLAN** (B-076).
   - Source: README.md § Open breaks; PD §13.2 L1824, Decisions L2022; PD §2.1 L306-L308, §13.2 L1825, Decisions L2023; PD §13.2 L1826; PD §13.2 L1827
299. A killed export leaves a temporary file that a fresh start does not remove.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: PD §2 L196
300. Running short of memory or threads after the start check ends the process with a panic or abort, and container memory limits are not seen.
   - Kind: program limit. Plan: **NOT IN THE PLAN** (B-081, B-082).
   - Source: README.md § Five minutes, Open breaks; PD §13.2 L1828, L1909; PD §13.2 L1908; engine/engine-design.md §5.4 Memory and threads
301. Hitting a file size limit kills the process with no message.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1910
302. A closed standard output is not detected.
   - Kind: program limit. Plan: **NOT IN THE PLAN** (B-080).
   - Depends on: seeing it needs code the package does not allow.
   - Source: README.md § Five minutes, Open breaks; PD §2 L149, §13.2 L1907, Decisions L2031
303. An approval counts as answered once written, but is durable only at the next save.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: PD §12.3 L1787
304. An unwritable savepoint file is found only at the first save.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: engine/engine-design.md §5.4 The restore
305. The tag tying a savepoint to its run is 8 bytes, and forgery is not defended against.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: engine/engine-design.md §7 Binding tag
306. The stream description file's hash catches accidents, not forgery.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: WD §6.1
307. A stream description file built in code with a line break in a label can be read as a different one.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: WD §6.1
308. A power loss can make a new run directory disappear although the command succeeded.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: WD §5.4
309. Some effects of a power cut are not covered by the output files' handling.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: engine/engine-design.md §5.4 The sinks
310. A failed background flush call is ignored inside the engine's file storage and output.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1892
311. A record's time stamp is not checked against other records; its position decides its day.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: RD §2.2, §6.5, §15 (What decides a leg's window, When a payment counts)
312. Clock and end-of-input records are accepted without a checksum and their time stamps are not validated.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: RD §3.1, §3.3; RS WIRE-052, WIRE-053
313. The rules define no result for some damaged saved tables that no input can produce; a program may stop.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: RD §4.4, §6.4; RS preamble (Tables outside the rules)
314. A direct call of the network step with an invalid payment is only promised not to crash or write outside its bytes.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: engine/engine-design.md §3.2
315. The list of approvals for settlement to visit can miss one if the table is changed outside the pipeline, and a release build trusts it.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: engine/engine-design.md §4.1 The check on the index, holds at their end; engine/engine-specs.md SETTLE-087; engine/engine-design.md §4.2
316. Only the program's start checks stop a swapped file between check and opening.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: engine/engine-design.md §5.4 Plain files, What the start checks hold for
317. A program that starts a run without the expected counts gets weaker checks.
   - Kind: program limit. Plan: **NOT IN THE PLAN** (B-021).
   - Source: README.md § Open breaks
318. One kind of wrong count in the stream description file passes the stream checker.
   - Kind: program limit. Plan: **NOT IN THE PLAN** (B-037).
   - Source: README.md § Open breaks; BREAKS.md B-037
319. The oracle names the wrong settings when it refuses a table as too large.
   - Kind: program limit. Plan: **NOT IN THE PLAN** (B-019).
   - Source: README.md § Open breaks
320. A resumed run needs disk room for a third savepoint image during its first save.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: README.md § Five minutes
321. A long run prints nothing until it ends, and a run killed repeatedly before its input is written never advances.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: README.md § Five minutes
322. Run output does not count request limits, and statements say nothing of request limits or expired holds. The stream description file counts neither late fees, expired holds nor limit declines.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: PD §2 L236, §4 L514, Decisions L2173, L2181; WD §6.1 (Versions 3, 4, 5 additions)

### Open requirement lines that no current version plainly owns

323. Start is not yet marked as refusing a run setting outside the accepted values (RUN-037).
   - Kind: program limit. Plan: **NOT IN THE PLAN** (code not checked).
   - Source: engine/engine-specs.md RUN-037
324. Creating output files is not yet marked as leaving existing ones unchanged when a savepoint exists (RUN-113).
   - Kind: program limit. Plan: **NOT IN THE PLAN** (code not checked).
   - Source: engine/engine-specs.md RUN-113
325. The storage error suite block, and the one way of building pipelines for three suites, are marked not implemented although code and tests cite them.
   - Kind: documentation only. Plan: **NOT IN THE PLAN** (the page shows passing error runs; code not checked).
   - Source: PS PROOF-269, 935 to 954, 1110 to 1119, 1160, 1161
326. The list of planted defects is not yet shown to cover each processing step, rules section and check.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PS PROOF-378
327. The required set of engine entries in the break register is not yet marked complete.
   - Kind: documentation only. Plan: **NOT IN THE PLAN**.
   - Source: PS PROOF-407
328. The plain test command is not yet marked as running every listed suite at the fast scale.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PS PROOF-412

### Proof: the invariant checker (self-consistency checks on the saved table)

329. The checks cannot see a wrong decline reason.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: RD §7; PD §8 L1021, §13.2 L1830; README.md § What was not attacked; PS PROOF-202, 382, 1233, 1279
330. The checks cannot see a payment credited after the cycle close.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: RD §7; PD §8 L1023, §13.2 L1850
331. The checks can miss a wrong past-due mark together with its matching fee.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: RD §7; PD §8 L1025, §13.2 L1922
332. Some balance checks run only at save points with no unsettled records.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: RD §7, §15 (A leg without effect); RS INV-019, INV-020; PD §8 L959-L973; PS PROOF-176, 182, 558, 588, 591
333. Which earlier payment numbers are still owed cannot be checked without the input.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: RD §7; RS INV-021, INV-033
334. The request-versus-record mismatch counter misses differences that cancel out.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: RD §6.2; RS SETTLE-018
335. The checks cannot see a due date or statement one cycle or one day late.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1831; PD §13.2 L1832
336. No check bounds an approval by the credit limit or counts purchases.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1833; PD §13.2 L1834
337. No check reads merchant, category, times, account status or the settlement counters.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1835; PD §13.2 L1836
338. The checks do not notice undefined codes or flag bits, and miss some wrong amounts and leg bits.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1837; PD §13.2 L1838
339. On a damaged input the checks do not judge anomaly marks and counters.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §8 L971, §13.2 L1839
340. The checker accepts a saved table with no run tag.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1840, Decisions L2028
341. The checks miss eight kinds of wrong hold expiry.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §8 L1027-L1038, §13.2 L1926
342. A checker without an earlier table, the run directory or the input skips the checks that need them.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PS PROOF-176, 182, 558, 588, 591; rules/approval-life-design.md §6; rules/approval-life-specs.md LIFE-036; v7:rules/approval-parts-design.md §8
343. No suite checks the invariants at any save point of the full-size year.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1862; README.md § Five minutes
344. Some suites can skip a check without saying so.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1858, Decisions L2138
345. That the checker shares no rule with the pipeline or oracle is shown only by a word search.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1859
346. The check command does not judge the contents of the two output files beyond one check on the approved file; only compare does.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: README.md § Five minutes; PS PROOF-184

### Proof: the second implementation, streams and reference outputs

347. A rules misreading shared by the program and the oracle would pass.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §9.2 L1146, §9.3 L1180; README.md § What was not attacked
348. The oracle is not bound to check statement text, files, commits, end of input, partial records, defaults, resumption or the invariant checker.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: RS preamble (Who is bound)
349. Engine and oracle agreement is shown only for fixed seeds and the situations they produce.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1867
350. There is no fuzzer; damaged input is a fixed list of damage kinds.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 R10 L1878; README.md § What was not attacked
351. No stream starts before February 2027, ends after May 2029 or spans more than twelve months.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 R11 L1879
352. Behaviour as accounts and transactions grow until memory or time runs out is not attacked.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 R14 L1882; README.md § What was not attacked
353. Balances near the 64-bit limit are not attacked, and no stream reaches the top of the minimum payment.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1854; PD §13.2 R12 L1880
354. No check reorders unrelated accounts or scales every amount and compares results.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1917
355. No stream shows the due date test and a cycle close on one day.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1916
356. No stated expected values cover one settlement step closing two cycles while payments arrive.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1861
357. A well formed generated stream has no overtaken payment, late clearing after expiry, clearing differing from approval or repeated opening.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: RD §9; PD §13.2 L1852; PD §13.2 L1929; WD §1 (Version 3), §2.4, §12 (Overtaken payments); WD §1 (Version 4), §2.6, §12 (Clearings after the expiry)
358. No generated stream is promised a day-closing settlement step away from midnight.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1927
359. A search for expired holds that remembers only a limited number would not be found.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1928
360. The year-to-date fee total is checked only where a worked example states it.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §9.4 L1258, §13.2 L1937
361. Values that exist only between two save points are not judged by attacks.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §9.4 L1257, §9.5 L1336, §9.6 L1381; PD §13.2 L1863
362. The full-size year is compared with the oracle in one layout only, and at every save point only at the longest scale in memory.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1864; PD §13.2 L1866, §9.2 L1176, Decisions L2123; README.md § Five minutes, Rules version 2; PS PROOF-623
363. The oracle suite runs in memory and says nothing about the files a real run leaves.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §9.2 L1176
364. A savepoint hash computed wrongly the same way on write and read would pass.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1865
365. Committed reference outputs exist for version 1 only.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §3 L421, L451, L463, L476, Decisions L2142; PS PROOF-639
366. Many command texts are not pinned byte for byte.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §2 L238, §13.2 L1869
367. The late fee test world has no overpayments, credit declines or purchase bursts.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: WD §2.5
368. The 1,000 account year is too large for the fast tests to compare at every save point under versions 3 and 5.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN** (versions 3 and 5).
   - Source: WD §12 (Small version 3 set, Small version 5 set)

### Proof: stream checker and mutations

369. The data checker does not verify that a cleared request was approved or that a payment fits its statement.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: WD §7; WD §7, §12 (Payment beside a statement)
370. The stream checker does not compare save markers with days, bound payment numbers or check how requests split into approved and declined.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: WD §7 W6; WS WORLD-118; WD §7.1, §12 (Bound on the payment number); WS WORLD-283; WD §7.2
371. Several wrong values in the stream description file pass the stream checker (end-of-range counts, seed, version, fee, shares, hold term, limit settings).
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: WD §7.2
372. A moved clearing time, a dropped and renumbered clearing or a changed amount passes the stream checker.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: WD §7.2
373. The generator does not run the stream checker on what it writes.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: WD §7.2, §3.4
374. Some mutations are missing: payments just before the due day, fee, hold and limit settings, wrong-account limits, payments to a non-ledger slot, the first and last settlement and save markers.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN** (the page says only if fee attacks hit too few).
   - Depends on: if the fee attacks hit too few.
   - Source: WD §13 item 3; WD §8.3, §12 (Mutation kinds for the late fee); WD §12 (A limit for another account); WD §8.3 (A payment to a slot that is no LEDGER slot); WD §8.3 (The first TICK, The last CHECKPOINT); WS WORLD-144, WORLD-145
375. Mixed mutations and edited manifests promise nothing about what is reported.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: WD §8.3, §12 (What "Breaks" promises); WD §6.2, §6.3
376. No requirement holds the generator to streaming without keeping the whole stream in memory.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: WD §9
377. A pipeline built directly from a configuration is not checked to match its input.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: RS preamble (Who is bound)
378. A dead letter whose checksum field does not match its bytes is never reported as a failure.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PS PROOF-044

### Proof: crashes, power and storage faults

379. Real power loss is not attacked; only a model of lost writes in memory is.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: README.md § intro, Open breaks (B-072), What was not attacked; PD §6.4 L830, §13.2 L1883
380. Nothing shows that a sync in the real file code reaches the disk; a sync that does nothing would pass four suites.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §5.6 L755, §13.2 L1885; README.md § Open breaks
381. Storage errors on real files are barely attacked, and none is injected on input reads, start-up, log, images, export or digest.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: README.md § What was not attacked; PD §13.2 L1891
382. No case has two storage errors in one run or an error during recovery.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: README.md § What was not attacked; PD §13.2 L1893
383. No case cuts power twice.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: README.md § What was not attacked; PD §13.2 L1887, Decisions L2092
384. The power-cut suite restarts from whole files and so does not meet the B-072 loss.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: README.md § The attack suites
385. The power-cut suite alone would not catch a model that forgets too little.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1888
386. A stalled-output case may not have held any records back.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1889
387. Bit flips never reach the savepoint's top hash comparison in this suite.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §6.2 L798
388. Output calls after a failed call are not judged.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1891
389. Writing only changed pages at a save is not attacked.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1841
390. The exhaustive kill suite has never run at its largest scale.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1884
391. Open: whether all kill pairs and 100 kills over the full year fit the longest test tier.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN** (open question).
   - Source: PD §5.6 L754, §16 Open 1 L2195; PD §16 Open 2 L2196
392. Exhaustive kills run in one layout only.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §14 X5 L1949
393. Outside kills and two-processes-at-once cases cannot be replayed.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §1 L21, §5.7 L764, §10 N11(b); PS PROOF-338, 368, 416, 525; README.md § Five minutes
394. No suite kills the parent of a kill run.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1902
395. Refusing a damaged manifest, damaged run directories, pipes and links, missing standard output and resource limits are held by tests, not by any suite.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1886; PD §13.2 L1822; PD §13.2 L1915; PD §13.2 L1907-L1910
396. Export is not attacked on file systems that ignore letter case or lack stable file numbers.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1823
397. More than two processes, or two running different streams, are not tried.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1911

### Proof: coverage by rules version, platforms and recorded runs

398. Payment fields (version 2) are not run under exhaustive kills, simulator faults, power cuts, engine attacks or outside kills, and storage-call failure handling is shown only at versions 1 and 2.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1856; PD §13.1 R2 L1802, §6.6 L842; README.md § Rules version 2
399. Kill coverage of every crash class is not required for version 2 streams, and no kill aims inside a save holding an uncredited payment.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §5.5 L737, §13.2 L1857; PD §13.2 L1860
400. Late fees (version 3) are not run under storage faults, lost writes, exhaustive kills, engine or outside kills, random kills or a full-size year, and are not in the merge gate.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §3 L451, §13.2 L1918; PD §13.2 L1920; PD §13.2 L1921; README.md § What was not attacked
401. Hold expiry (version 4) is not run under those attacks either and is not in the merge gate.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §3 L463, §13.2 L1923; README.md § What was not attacked
402. Running the parties as separate pipelines is not compared, because only one design exists.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 R3 L1842
403. Same output is not shown on non-Intel processors, other file systems or other memory allocators.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: README.md § What was not attacked; PD §13.2 R9 L1877
404. The "attack all" command leaves out the external and mutants suites.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: README.md § The attack suites; PS PROOF-410
405. At the longest scale several suites have no recorded run, and the reference machine has none for errors, external or mutants.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: README.md § The attack suites
406. No recorded attack run is of the current engine.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: README.md § The attack suites
407. At versions 3 and 4 the check, report and generate commands do not follow the rules yet.
   - Kind: program limit. Plan: versions 3 to 7 (in progress).
   - Source: README.md § What was not attacked

### Proof: the test suite itself, memory and speed

408. The planted-defect suite holds only its listed defects; two known kinds have none.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: BREAKS.md § Surviving mutants; PD §13.2 L1896
409. Four guards that turn a crashed case into a failure have no test.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1898
410. No test would notice if the error suite built its pipeline differently from the run command.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN** (B-101).
   - Source: README.md § Open breaks
411. A panic outside a suite's cases, or a crash while preparing a stream, ends the whole attack command with no report.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN** (B-061).
   - Source: README.md § Open breaks; PD §13.2 L1897, Decisions L2160
412. The kill suite passes a wrong prediction for a kill at the savepoint rename.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN** (B-033).
   - Source: README.md § Open breaks; BREAKS.md § Surviving mutants
413. The simulator suite can fail on a loaded or slow machine with no defect.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN** (B-090).
   - Source: README.md § Open breaks; PD §13.2 L1905, §15 L1978
414. The scan that forbids memory allocation misses calls with explicit type arguments.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN** (B-018).
   - Source: README.md § Open breaks; BREAKS.md B-018, § Surviving mutants
415. If the machine clock steps back, a test can use an old build and a recorded revision can miss an edit.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN** (B-017, B-062).
   - Source: README.md § Open breaks; BREAKS.md B-017, B-062; PD §13.2 L1901
416. Two one-time test failures under load were never reproduced.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN** (B-023, B-068).
   - Source: BREAKS.md B-023, B-068
417. The layout suite trusts a note of the layout it asked for, and the parallel determinism test cannot catch every failure.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §7 L945, §13.2 L1899; PD §13.2 L1900
418. In engine attacks the first preparing run is not judged.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1895
419. The memory allocation test has gaps: it builds its own pipeline, misses several branches, resumed runs, layouts, queue overflow and memory outside Rust.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1873, Decisions L1991; PD §13.2 L1874; PD §13.2 L1875
420. Allocation while noting approvals, charging late fees or finding expired holds is not measured.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1876; PD §13.2 L1919; PD §13.2 L1924
421. The cost of the request-limit processing step is not measured.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1935
422. No speed measurement uses rules version 3 or later or a skewed set of accounts.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Depends on: the world part must offer a skewed stream.
   - Source: PD §12.2 L1759, §13.2 L1935; PD §12.3 P1 L1780
423. Latencies are replay service times; none covers a request arriving during a commit or settlement, or what a live cardholder would wait.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: RESULTS.md § P2; PD §12.3 L1787-L1789
424. Published speed numbers are from one old revision on one machine, and the year figures from a single run.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: README.md § The attack suites; RESULTS.md § head; RESULTS.md § Measurements, year
425. Under WSL2 a busy Windows host passes the load limit unnoticed.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: RESULTS.md § both measurement sections; PS PROOF-798
426. Test tier time limits are budgets no test holds, and the slow tiers are not in the normal test run.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §15 L1973; CY §9
427. One bind-mount test is counted as passed where it cannot run.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §15 L1979, Decisions L1988
428. A test run that changes files without progress is never stopped.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1906
429. Killed attack or test runs can leave processes and files that block or disturb later runs.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1903; PD §13.2 L1904; README.md § Open breaks
430. A kill run with an unreadable time limit exits only after writing files.
   - Kind: program limit. Plan: **NOT IN THE PLAN** (B-100).
   - Source: README.md § Open breaks
431. Replaying a power-cut case can lose older evidence, and writes to the results file can be lost to power cuts or other programs.
   - Kind: program limit. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1870; PD §13.2 L1872
432. In the first form of the mid-year test, one manifest names version 5 from the first record.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: CY §6 (area 7)

### Arithmetic of the engine's ownership check and settlement

433. The engine's ownership check cannot see a processing step writing to the wrong kind of record.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: engine/engine-design.md §3; decisions/mid-year-rule.md The room there is; rules/mid-year-rule-design.md §3
434. Settlement asserts nothing about late fees or hold expiry itself.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: engine/engine-design.md §4.3
435. How many statements a late fee reads has no requirement line.
   - Kind: proof check or attack. Plan: **NOT IN THE PLAN**.
   - Source: engine/engine-design.md §4.1 The late fee

### Documentation and sources

436. The stand-in timer, limits and advice message are invented; no public rule text gives them.
   - Kind: documentation only. Plan: **NOT IN THE PLAN** (the page says ask a specialist).
   - Depends on: a public text with these values; a public text that prescribes the advice.
   - Source: v6:rules/stand-in-design.md §10, §13, §14; v6:decisions/stand-in.md; v6:rules/stand-in-design.md §14; v6:decisions/stand-in.md What would reopen
437. The Visa stand-in rules and the Mastercard message timer table were read only in summary or not at all.
   - Kind: documentation only. Plan: **NOT IN THE PLAN**.
   - Source: v6:rules/stand-in-design.md §14
438. The Mastercard rules were read only in summary by several pages; one later page says the text was read.
   - Kind: documentation only. Plan: **NOT IN THE PLAN**.
   - Source: CY §8, §8.1; RD §11 HR-10 and HR-11, §13; rules/approval-life-design.md §8; decisions/approval-life.md (v5 copy); v7:decisions/approval-life.md; README.md § Sources and house rules
439. The ISO 20022, ISO 18245 and ISO 8583 standards and official message schemas were not opened.
   - Kind: documentation only. Plan: **NOT IN THE PLAN**.
   - Depends on: someone fetches the publisher's files with a browser.
   - Source: README.md § Sources and house rules; CY §8, §8.1; wire-edge:rules/wire-edge-mapping.md §2, §11, §12; wire-edge:decisions/wire-edge.md What would reopen; wire-edge:decisions/wire-edge.md Context; wire-edge:rules/wire-edge-mapping.md §2, §4.4, §9.3, §12; RD §11 HR-10 and HR-11, §13
440. The EMVCo (tokens, chip, online authentication) and W3C payment documents were not opened.
   - Kind: documentation only. Plan: **NOT IN THE PLAN**.
   - Source: CY §8.1; FP §1 Sources; TK §1 Sources; README.md § Sources and house rules
441. No open source defines card entry modes, cryptograms or virtual card numbers; these are house rules.
   - Kind: documentation only. Plan: **NOT IN THE PLAN**.
   - Source: FP §1 Sources; TK §1 Sources
442. No source document of the upper reliability tiers was retrieved, so none has a file hash.
   - Kind: documentation only. Plan: **NOT IN THE PLAN**.
   - Source: CY §8.1 (below the table)
443. How a refund counts toward the minimum payment and grace period is invented.
   - Kind: documentation only. Plan: **NOT IN THE PLAN**.
   - Source: sk-refunds:decisions/refunds.md §1, §6 q8, q9
444. The refund rate of 33 per 1,000 purchases has no source and may be low.
   - Kind: documentation only. Plan: **NOT IN THE PLAN**.
   - Source: sk-refunds:decisions/refunds.md §3 choice A, §6 q1
445. The Mastercard manual contradicts itself on whether a US refund must be authorized, and its chargeback guide was not opened.
   - Kind: documentation only. Plan: **NOT IN THE PLAN**.
   - Source: sk-refunds:decisions/refunds.md §1, §6 q2
446. The chosen answer codes rest on code names only, with no definition.
   - Kind: documentation only. Plan: **NOT IN THE PLAN** (the page says a specialist should check).
   - Source: wire-edge:rules/wire-edge-mapping.md §4.3, §11
447. No conformance to either message format is claimed and the field list is not complete.
   - Kind: documentation only. Plan: **NOT IN THE PLAN**.
   - Source: wire-edge:rules/wire-edge-mapping.md §12
448. Two Regulation Z sections used by the interest design are not in the source registry.
   - Kind: documentation only. Plan: **NOT IN THE PLAN**.
   - Source: ID §10; IQ Context
449. The version 4 approval pages still grade the hold rules as read in summary only and list three departures; the version 7 copy says otherwise.
   - Kind: documentation only. Plan: **NOT IN THE PLAN**.
   - Source: rules/approval-life-design.md §8; decisions/approval-life.md (v5 copy); v7:decisions/approval-life.md
450. The measurements section leaves out date, generator version and build overrides, and can label a WSL2 machine as native Linux.
   - Kind: documentation only. Plan: **NOT IN THE PLAN**.
   - Source: PD §13.2 L1871
451. The probe program behind the first eight break entries is not in the repository.
   - Kind: documentation only. Plan: **NOT IN THE PLAN**.
   - Source: BREAKS.md § head
452. The year-change table fingerprints come from two model programs, not from hand work.
   - Kind: documentation only. Plan: **NOT IN THE PLAN**.
   - Source: rules/mid-year-rule-examples.md A year that changes its rules
453. There is no timer library; each rule finds its own due work.
   - Kind: program limit. Plan: **NOT IN THE PLAN** (the page says tables outside the rules; needs a trigger).
   - Depends on: a second area with work that falls due by time.
   - Source: decisions/approval-life.md option 6

## `[D]` lines (deferred requirements)

There are none. The marker `[D]` appears only in the header that defines it. Checked: engine-specs.md, proof-specs.md, rules-specs.md, world-specs.md, approval-life-specs.md and mid-year-rule-specs.md in the version 5 tree; a search of the card-year folders of the v6, v7, refunds and wire-edge worktrees; and the interest and disputes specs on their branches. So there are no ids to list.

Open `[ ]` lines that no current version plainly owns are items in the section "Open requirement lines" above. The other `[ ]` lines belong to versions 3 to 5 and are not listed one by one.

## What was not read or not finished

- How this was made: seven readers each read a share of the files and noted items; one writer merged and placed them. The writer did not reread the source pages, apart from a few spot checks. Sources are copied from the readers' notes.
- `BREAKS.md`: only the head, part of B-003 and "Surviving mutants" were read. For other entries only headings and first status lines were scanned. Limits stated only inside an entry may be missing.
- Not in the reading list and not read: the review register, worked examples of interest and disputes, the Python models, and the specs and examples of versions 6 and 7.
- Nothing was checked against the code.
- Every other file in the reading list was reported read in full.
