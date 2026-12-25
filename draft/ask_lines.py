import sys
import time

import same_lines as s

program = [sys.argv[1]]
for name, asked in s.questions(s.ROUNDS, s.SEED):
    count, found = s.differences(program, asked)
    print("LINES", name, count, "compared", len(found), "difference(s)")
    for it in found:
        print("  DIFFERS", it)
print("NOT REFUSED", s.not_refused(program))
text = b"the quick brown fox jumps over the lazy dog 2026\n" * 200000
for wanted in (b"fox", b"[0-9]+x", b"(qu|la)[a-z]+ dog"):
    for command in (program, list(s.GREP)):
        began = time.time()
        status, printed = s.answer(command, wanted, text, 600)
        print("TIME", wanted, command[0][-8:], status, len(printed), round(time.time() - began, 3), "s for", len(text), "bytes")
