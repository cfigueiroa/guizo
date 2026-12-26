# Questions that you may have

Short answers to the doubts that a reader may have, each with the place where it can be checked. Where an answer is bad news, it stays bad news. A number that changes is not repeated here: follow the link.

In short: Guizo is an experimental, unofficial fork of Rattle. Nobody has audited it, AI agents wrote most of what the fork added, and one person maintains it.

## How do I check your claims without trusting you?

Go from the top and stop when you have seen enough. Each step shows something narrow.

1. **In a browser, with nothing to install.** [Ask two checkers about a false statement](https://guizo-lang.org/#statement), that of the base and that of the fork, or [paste a proof of your own](https://guizo-lang.org/check/) and tick "Ask the base too". The text stays in your browser. The site is still ours, and the same page says how far to trust its answer.
2. **Ask who made the file, before you run it.** With [`gh`](https://cli.github.com/), signed in, and a version from [the releases](https://github.com/cfigueiroa/guizo/releases) in place of `VERSION`:

   ```sh
   gh release download VERSION --repo cfigueiroa/guizo --pattern guizo-x86_64-linux.tar.zst
   gh attestation verify guizo-x86_64-linux.tar.zst --repo cfigueiroa/guizo --signer-workflow cfigueiroa/guizo/.github/workflows/toolchain.yml
   ```

   It shows which public workflow packed the archive, in which run and from which commit. It does not show that the code is right ([how the archive was made](../toolchain/README.md#how-it-was-made)).
3. **Read the public runs.** A measured number has a record in [guizo/measurements](../measurements), and the record of a run names it. [The status](STATUS.md) links them. `gh run view RUN --repo cfigueiroa/guizo --log` prints a log while the forge keeps it.
4. **Run the checks of the repository** in a clone, with Python 3.11 or later: `python3 guizo/tools/run.py check`. They are our checks, so read what they ask before you count on them ([what runs on every change](TESTING.md#what-runs-on-every-change)).
5. **See a proof fail on your machine**, on x86-64 Linux with AVX2: [install](../toolchain/README.md#install), then [break the example](../toolchain/README.md#see-a-proof-fail).
6. **Build the checker yourself and compare the sums**, on x86-64 Linux with `rustup`:

   ```sh
   git clone https://github.com/cfigueiroa/guizo && cd guizo
   git checkout 1e028c9bea9e9811716014ed56d7f900e045fa7d
   rattle/bootstrap/antt.sh
   ```

   The two sums that it prints should be those of [this record](../measurements/antt-built-outside-2026-12-25.json). A contributor, 4lxn, [did it on a machine of their own](TRUSTED_COMPUTING_BASE.md#the-checker-of-the-fork-built-by-someone-else). Equal bytes say where the checker comes from, not that it is right.
7. **Build everything from source.** It takes hours: [how to do it](../../rattle/README.md#building-from-source), and [what it took here](BENCHMARKS.md#the-bootstrap-of-the-compiler). Nobody outside the project has [built the compiler that is published](THREAT_MODEL.md#not-mitigated-yet).

## Why a fork?

Rattle's own page says that it is not maintained and accepts no contributions ([README](../../README.md)). A fault that someone finds there has nowhere to go. Guizo takes it, and [lists each correction](https://guizo-lang.org/faults/) with the name of who wrote it.

## Was it made with AI?

Yes. AI agents wrote most of the text and code of the fork under the owner's direction, and review by people is the [missing control](THREAT_MODEL.md#not-mitigated-yet). The compiler and the library are nearly all Rattle's, and many of the corrections are [other people's work](DIVERGENCES.md#current-divergences). You may use an agent too: say so in the pull request.

## Who reviews a change?

One person, the owner. The project has one maintainer and no second reviewer ([threat model](THREAT_MODEL.md#not-mitigated-yet)). [The checks](TESTING.md#what-runs-on-every-change) run on a change, but they do not replace a reader.

## Are the proofs worth anything?

They cover less than the word may suggest. What is proved holds for every input, which a test cannot say. It holds only if the checker, the front end, the statements and the model of the machine are right, and [some of that is known to be wrong](KNOWN_LIMITATIONS.md). Read [what is guaranteed](GUARANTEES.md) before you rely on any of it.

## What does "proved safe" cover?

For a program without contracts and without foreign code, it says that no input makes it touch memory that is not its own, or do what Rust calls undefined behaviour ([what a pass says](../everyday/README.md#what-a-pass-says)). The proof is about the program as the front end read it, and the front end is [known to be wrong in places](GUARANTEES.md#known-to-be-false). It does not say that the output is right, that the program ends or that it never panics. The program can also run out of stack, heap or threads, and nothing is said about time or secrets ([not known](GUARANTEES.md#not-known)).

## What do I have to trust?

AnTT and its kernel, the front end that turns source into MIR, the definitions and statements of the theorems, the contracts of the library and of foreign code, the model of x86 and Linux, the driver, the build and the machine ([trusted computing base](TRUSTED_COMPUTING_BASE.md)). The kernel of AnTT is not proved, the front end is documented to miscompile some programs, and no theorem covers the executable of the compiler.

## Is it faster or slower than rustc?

The programs that it makes were slower where they were measured. In [the run of 2026-12-25](BENCHMARKS.md#the-programs-that-it-makes-next-to-those-of-rust-and-c), with `v0.1.0-alpha.3`, two programs that other people wrote took longer than Rust's in every row where both were written in the same way. That is two programs on a shared machine, not a picture of a language. How long the compiler takes next to `rustc` has not been measured here: there are only [numbers of other people, about the base](BENCHMARKS.md#what-other-people-measured).

## Will it die?

It may. It has one maintainer and one account, and [the roadmap](ROADMAP.md) promises no dates. The code is under Apache-2.0, so anyone can carry it on.

## What is the licence?

[Apache-2.0](../../LICENSE), as Rattle's. What you send is under the same licence unless you say otherwise in writing, and you may send only what you have the right to send ([contributing](../../CONTRIBUTING.md#licence-of-contributions)).

## Is it from Anthropic?

No. It is an independent fork, not affiliated with Anthropic and not endorsed by it. Anthropic wrote Rattle, and its notices stay ([NOTICE](../NOTICE)).

## Can I use it for real work?

No. Do not deploy it, and do not use it to verify code that you do not trust ([security policy](../../SECURITY.md)).

## What can I do in 30 minutes?

- Try to fool [the checker in the browser](https://guizo-lang.org/check/). A false statement that passes goes [in private](../../SECURITY.md#reporting-a-vulnerability) first.
- Write [an everyday program](../everyday/README.md), 30 to 300 lines of Rust, with nothing to install.
- Take a [good first issue](https://github.com/cfigueiroa/guizo/labels/good%20first%20issue).
- Follow one claim of a page to its source. If it does not hold, [say so](https://github.com/cfigueiroa/guizo/issues).

A person starts the checks of a pull request from outside, so the answer may take hours.
