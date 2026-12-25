- `readers.py` lists each source file that names a settings record or asks whether one is missing, and each commit that moved or deleted one.
- The bounds: a file under "no" may only name the record in a message or a path list, so each is read by hand; a reader that drops another
  reader's refusal is not seen; and how often a missing record was said is not counted.
