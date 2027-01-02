# Brief for the specialist: the money rulings of the card year, checked against the rule documents

Written on the evening of 1 January 2027 by a reading agent. It decides nothing. It changes no repository.

**What this page is for.** The card year is a program that plays one year of invented US credit card accounts: purchases, payments, statements, interest, fees, refunds, disputes. Its payment rules were written by agents. Where the rules had to say who is owed what, a coordinating agent ruled, from its own reading. Nobody had checked those rulings against the rule documents. This page makes that check, one question at a time, and says what a payments specialist is asked to decide.

**How to read it.** Start with the summary table. Each numbered item below it has the same seven parts: the question; the smallest case in dollars; what was ruled; what the documents say; who bears the money; what I recommend; what the specialist is asked. Four short sections close the page: rulings I would change, questions nobody has asked, errors found, and what I did not verify.

**What I had to read from.** The network's published rule books and three Federal Register notices lie in a folder outside the repository. I cite them by section and never copy them. When this page was first written, Regulation Z (12 CFR Part 1026) was not in that folder, and every statement about it was marked "as the project's text reads it" or "from memory". A second agent has since fetched the regulation with its official comments (Supplement I) from the government's edition, the eCFR issue of 30 December 2026, and has checked each of those statements against the text; its page is `REG-Z-CHECK.md` beside this one, with the list of what it changed here. A statement about Regulation Z now carries its section and the mark *read in the regulation's text*. What stays marked ***from memory, not from a document here, to be confirmed by the specialist*** is about the network's Chargeback Guide, about other laws, or about practice. The network's full Chargeback Guide is not in the folder, only a 16-page overview.

## Words

| Word | Meaning |
|---|---|
| card year | the program and its rules; amounts are kept in cents, and I write dollars |
| rules version | the rules grow in numbered steps, 1 to 24. Versions 1 to 5 are built as a program. Version 6 is built next. 6 to 24 exist as texts |
| text | the written rules of a version: a design page, numbered requirement lines and worked examples |
| model A, model B | two small Python programs written from the texts, which play a case and give its figures. Both come from one author, so two equal answers show that the text is clear, not that it is right |
| the line, join | the branch on which the texts of versions 6 to 24 are being put together into one; putting a text onto it is a join. I read it at commit `7d935085`. Versions 19, 22, 23 and 24 are not joined yet; I read them on their own branches |
| Julian | the owner of the project. "Not seen by Julian" means he has not yet read the ruling |
| coordinator, author, inspector, reader, joining agent | the project's agents. The coordinator hands out the work and rules where a text cannot decide. An author writes the text of one version. An inspector or reviewer checks that one text. A reader checks several joined texts without having seen them before. The joining agent puts the texts onto the line |
| the credit-balance text, and the like | the text of the version that brings the matter: refunds 9, disputes 11, kinds of approval 13, credit balances 14, payments 15, second rate (offers) 16, stand-in completed 17, openings 18, acquirers 19, entry limits 20, statement 22, chargebacks 23, account changes 24. The world text describes the generator. The gaps page is the project's own list of where it departs from Regulation Z |
| ledger | the account's record: what is owed, what is held, what is available |
| owner's list | the list, in each text, of known limits that the owner is to see |
| register, `D-nnn` | the list of all decisions taken, one numbered entry each (`out/DECISIONS-FOR-REVIEW.md`) |
| call | a ruling by the coordinating agent, numbered 1 to 42 (`out/vfinal/CALLS-IN-MESSAGES.md`) |
| approval, hold | the issuer approves a purchase and reserves its amount against the credit limit. The reserved amount is the hold |
| clearing | the merchant's charge arrives and is posted to the account. The network's documents call it presentment |
| available credit | credit limit, less what is owed, less the holds. It can go below zero |
| final authorization, estimate | an approval for the exact amount of a sale, and one for an amount that may still change (a hotel, a car rental). The network's documents call the second a preauthorization |
| chargeback | the issuer sends a charge back to the merchant's bank, which may answer; the network's documents call the answer a second presentment |
| minimum, due test, past due | the minimum is the least the cardholder must pay by the due day: in the card year 1% of the balance plus the cycle's interest and late fee, at least $25.00, and never more than the balance. The check on the due day whether it was paid is the due test. An account that fails it is past due |
| safe harbor | an amount of a late fee that the regulation allows without the issuer having to show its costs |
| generator, drawn year, seed | a program invents the accounts and purchases of a year from settings; a seed is the number that makes one such draw repeatable |
| time signal | a record in the input that says an hour has passed; when one is missing, the program books late |
| settlement step | once an hour the program books what has arrived. The step at midnight closes the day |
| stand-in | the network approves a purchase in place of an issuer that answers too late, and tells the issuer afterwards by a message, the advice |
| credit balance | the issuer owes the cardholder, for example after a refund. A payout sends it to the cardholder |
| take-back | a merchant cancels a refund it sent by mistake |
| returned payment | a payment that the cardholder's bank does not honour; it comes back days later |
| cycle, statement, due day | a cycle is a month of the account. The statement closes it. The due day is 23 to 26 days later |
| cent-days | the sum of each day's balance in cents; the interest of a statement is that sum times the yearly rate, divided by 365 and cut off to whole cents, once for each statement |
| TPR | Mastercard, *Transaction Processing Rules*, edition of 9 June 2026 |
| Rules | Mastercard, *Mastercard Rules*, edition of 1 December 2026 |
| Switch Rules | Mastercard, *Mastercard Switch Rules*, the rule book of the network's own processing |
| overview guide | Mastercard, *Chargebacks Made Simple Guide*, July 2025 |

**My three judgements.** *Agrees with* the documents: a document here says the same. *Not covered*: the documents here are silent, or the deciding document is not here. *Contradicts*: a document here says otherwise. For Regulation Z the document is its text as the second agent read it.

**How each case was checked.** I worked each case by hand first and wrote the figures down. Then, where the line carries the version, the case was played on both models. "Played" below means that run; "by hand only" means no program has confirmed it.

