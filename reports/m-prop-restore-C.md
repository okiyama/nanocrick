# Inspection C of the engine proposal `restore` (head `839d8ee`): INTERIM, suites still running

No BLOCKING finding so far (by reading). Candidates, NON-BLOCKING:
- `gym/card-year/src/run/images.rs:133`: comment "Restore would resume from it without looking at the barrier record" is now false.
- `restore.rs:31`: the message names no file and no way out; deleting the images (the obvious guess) empties the sinks.
- `Store::commit` / `savepoint::image` write epoch 0 without a word; the refusal comes only at the next start.
