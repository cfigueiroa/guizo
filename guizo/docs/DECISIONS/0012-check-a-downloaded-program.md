# 0012. A program that was downloaded is checked with the scripts of rattlelang/rattle

- Status: Accepted
- Date: 2026-12-26

## Context

- The compiler checks the proofs of a program itself. Whoever gets the program from someone else has only the word of that person, and of their compiler.
- The base has `rattle/bootstrap/recheck/recheck.sh`, which checks a proof again with AnTT alone. It was made for whoever proved the program: it takes all the caches of the build, and it makes a program, but compares none (VERIFIED, read in the base).
- [Issue 120](https://github.com/cfigueiroa/guizo/issues/120) asks for a command `guizo recheck`. A first try showed that the archive of the compiler lacks the caches of the library, so the proof of a program cannot be checked from what `guizo prove` leaves.
- Rishi Jindal wrote both missing parts in the repository rattlelang/rattle, under Apache-2.0, on the same base: `pack`, which cuts the caches down to what one check needs, and `verify.sh`, which checks a program against a promise that the reader chooses. By that page the proof of `cat` goes from 3.9 GB to 41 MB (DOCUMENTED UPSTREAM). Nobody has measured it here.

## Decision

1. The fork takes three commits of that repository, each as a commit of its own with its author: `eb7b1d6930d766c59d5d03c401fbb6a3e289d3e5`, `71189c3518c93bce156b07ca36a21f1807dd1fdd` and `3f475134dd99b3718d1fd017b50cc9f86ccdce8e`. The files stay where they were there, in `rattle/bootstrap/recheck`, because they read the files beside them.
2. What those commits change in a workflow, in a roadmap and in `rattle/README.md` is left out. The fork's own workflow `recheck` runs the tests that need no proof.
3. The parts have the label EXPERIMENTAL until a run of this project has checked a real proof with them, and `verify_test.sh` has refused what it has to.
4. The promise is always one of the checkout of whoever checks, in `claims/`. A promise that comes with the program is never taken.

## Consequences

- Nothing in the trusted base of the compiler changes. For whoever checks a download, `verify.sh` is trusted, and [its page](../../../rattle/bootstrap/recheck/DOWNLOADS.md#what-you-still-trust) names the rest.
- The program that can be checked is the one that the small compiler of the bootstrap makes, and not the one that `guizo build` writes. A command `guizo recheck` has to say so.
- The fork carries two corrections of its own in these files. [DIVERGENCES.md](../DIVERGENCES.md#the-check-of-a-program-that-was-downloaded) names them.

## Alternatives

- **Put the caches of the library into the archive of the compiler.** Not now. Their size was not measured here, and whoever only wants to check a program would need the whole compiler.
- **Write the command from nothing.** Rejected: the work exists, comes with tests that make each command fail once, and those pass here.
- **Take the program `sha256sum` of the same repository too**, commit `3a2c7d30692c0de8d861059a654cd5fe8bc21c37`. Later: it is a second program with its proof, and the check does not need it.
