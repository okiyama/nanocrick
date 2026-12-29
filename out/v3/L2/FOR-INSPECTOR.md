# For the inspector of the version 3 text

Your task: from the rules text alone, write a small Python model of accounts, payments, settlement steps and statements at rules version 3, and compare it with every value the text states. Report each place where the text was silent, ambiguous or contradicted itself, and each value your model does not reproduce.

Work in a directory of your own. The text is on branch `cc/v3-text`, in `docs/intent/gym/card-year/`.

**Read**

- `rules/rules-design.md`: §1 and §1.1, §2, §3, §4, §5.6, §6, §7 (V19 to V25), §9, §10.3 and §10.4, §11 (HR-30 and HR-37), §13.
- `rules/rules-specs.md`: the lines on `PAYMENT`, settlement, statements, late fees and invariants, and the worked examples (ids `RULES-WIRE`, `RULES-AUTH`, `RULES-SETTLE`, `RULES-STMT`, `RULES-INV`).
- `proof/proof-design.md`: §2, the form of a statement's line, and nothing else of that file before your model is finished.

**Do not read** before your report is written: `engine/`, any Rust source, the oracle, the other files of this notes directory and of `out/v3`.

**Then compare**

1. Every table and every value in a sentence of §10.3 and §10.4.
2. Every worked-example line of `rules-specs.md` with `R = 3`.
3. The text lines of F0 and F22, character for character.
4. The invariants V19 to V25 at every CHECKPOINT of every example.
5. The same payments at `R = 2`, where the text says what version 2 does.

**Then ask of the text**

- Does each requirement line stand alone when it is read by `grep`?
- Do the design and the requirement lines say the same?
- Does any sentence about versions 1 and 2 differ in meaning from `b5b6ad75`?
- Does any sentence claim more about Regulation Z than `card-year-design.md` §8 supports?
