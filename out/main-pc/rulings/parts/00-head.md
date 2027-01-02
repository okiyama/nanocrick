# Brief for the specialist: the money rulings of the card year, checked against the rule documents

Written in the night of 1 to 2 January 2027 by a reading agent (lane D-1001). It decides nothing. It changes no repository.

**What this page is for.** The card year is a program that plays one year of invented US credit card accounts: purchases, payments, statements, interest, fees, refunds, disputes. Its payment rules were written by agents. Where the rules had to say who is owed what, a coordinating agent ruled, from its own reading. Nobody had checked those rulings against the rule documents. This page makes that check, one question at a time, and says what a payments specialist is asked to decide.

**How to read it.** Start with the summary table. Each numbered item below it has the same seven parts: the question; the smallest case in dollars; what was ruled; what the documents say; who bears the money; what I recommend; what the specialist is asked. Four short sections close the page: rulings I would change, questions nobody has asked, errors found, and what I did not verify.

**What I had to read from.** The network's published rule books and three Federal Register notices lie in a folder outside the repository. I cite them by section and never copy them. *Regulation Z (12 CFR Part 1026) itself is not in that folder.* The project's texts cite it from the government's online edition, which earlier sessions read. Wherever I say what Regulation Z requires, it is therefore one of two things, and I mark which: "as the project's text reads it", or ***from memory, not from a document here, to be confirmed by the specialist***. The network's full Chargeback Guide is not there either, only a 16-page overview.

## Words

| Word | Meaning |
|---|---|
| card year | the program and its rules; amounts are kept in cents, and I write dollars |
| rules version | the rules grow in numbered steps, 1 to 24. Versions 1 to 5 are built as a program. Version 6 is built next. 6 to 24 exist as texts |
| text | the written rules of a version: a design page, numbered requirement lines and worked examples |
| model A, model B | two small Python programs written from the texts, which play a case and give its figures. Both come from one author, so two equal answers show that the text is clear, not that it is right |
| the line | the branch on which the texts of versions 6 to 24 are being joined into one. I read it at commit `7d935085`. Versions 19, 22, 23 and 24 are not joined yet; I read them on their own branches |
| register, `D-nnn` | the list of all decisions taken, one numbered entry each (`out/DECISIONS-FOR-REVIEW.md`) |
| call | a ruling by the coordinating agent, numbered 1 to 42 (`out/vfinal/CALLS-IN-MESSAGES.md`) |
| approval, hold | the issuer approves a purchase and reserves its amount against the credit limit. The reserved amount is the hold |
| clearing | the merchant's charge arrives and is posted to the account. The network's documents call it presentment |
| available credit | credit limit, less what is owed, less the holds. It can go below zero |
| settlement step | once an hour the program books what has arrived. The step at midnight closes the day |
| stand-in | the network approves a purchase in place of an issuer that answers too late, and tells the issuer afterwards by a message, the advice |
| credit balance | the issuer owes the cardholder, for example after a refund. A payout sends it to the cardholder |
| take-back | a merchant cancels a refund it sent by mistake |
| returned payment | a payment that the cardholder's bank does not honour; it comes back days later |
| cycle, statement, due day | a cycle is a month of the account. The statement closes it. The due day is 23 to 26 days later |
| cent-days | the sum of each day's balance in cents; the interest of a statement is that sum times the yearly rate, divided by 365 |
| TPR | Mastercard, *Transaction Processing Rules*, edition of 9 June 2026 |
| Rules | Mastercard, *Mastercard Rules*, edition of 1 December 2026 |
| overview guide | Mastercard, *Chargebacks Made Simple Guide*, July 2025 |

**My three judgements.** *Agrees with* the documents: a document here says the same. *Not covered*: the documents here are silent, or the deciding document is not here. *Contradicts*: a document here, or the regulation as the project's own text reads it, says otherwise.

**How each case was checked.** I worked each case by hand first and wrote the figures down. Then the case was played on both models. "Played" below means that run; "by hand only" means no program has confirmed it.

