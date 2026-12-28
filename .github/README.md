<!-- Written by `python3 guizo/tools/run.py refresh` from guizo/site/pages/repository.txt. A change by hand goes there. -->

<p align="center">
<a href="https://guizo-lang.org/"><picture>
<source media="(prefers-color-scheme: dark)" srcset="https://guizo-lang.org/readme/banner-dark.svg">
<img src="https://guizo-lang.org/readme/banner.svg" width="100%" alt="Guizo. It rattles before the bug bites. A woodcut of a coiled rattlesnake with its rattle up.">
</picture></a>
</p>

**Guizo is a language close to Rust in which a program carries its own proof.** The proof is checked from the compiler's intermediate form down to a model of the machine code ([what is trusted](../guizo/docs/TRUSTED_COMPUTING_BASE.md)).

It is an independent, unofficial fork of [Rattle](https://github.com/anthropics/rattle), which Anthropic published as a research preview and does not maintain. Here, faults get corrected: [each correction](https://guizo-lang.org/faults/) has a test that fails without it. The compiler installs with one command.

Experimental and not audited. Not affiliated with Anthropic. AI agents wrote most of what the fork added.

<p>
<a href="https://guizo-lang.org/#statement"><picture><source media="(prefers-color-scheme: dark)" srcset="try-dark.svg"><img src="try.svg" height="42" alt="Try it in your browser"></picture></a>
<a href="#prove-a-program-in-seconds"><picture><source media="(prefers-color-scheme: dark)" srcset="install-dark.svg"><img src="install.svg" height="42" alt="Install it"></picture></a>
<a href="#your-first-pull-request"><picture><source media="(prefers-color-scheme: dark)" srcset="contribute-dark.svg"><img src="contribute.svg" height="42" alt="Send your first pull request"></picture></a>
</p>

<sub>Want to follow it? **Star** the repository to find it again, or choose **Watch, Custom, Releases** to hear only of new versions.</sub>

## A false statement walks into two checkers

<p align="center">
<a href="https://guizo-lang.org/#statement"><picture>
<source media="(prefers-color-scheme: dark)" srcset="https://guizo-lang.org/readme/verdicts-dark.svg">
<img src="https://guizo-lang.org/readme/verdicts.svg" width="100%" alt="The statement: 5 equals 4. Rattle, as published: accepted. Guizo: rejected.">
</picture></a>
</p>

A proof is worth what its checker is worth. Here two plus signs look alike, and the statement says that 5 equals 4. Rattle's checker accepts it. Guizo's does not. **[Ask both of them in your browser](https://guizo-lang.org/#statement)**, or [paste a proof of your own](https://guizo-lang.org/check/).

## Prove a program in seconds

You write what a function must do beside its code. The compiler writes the program only if a proof shows that it does.

```sh
curl -fsSL https://guizo-lang.org/install.sh | sh
export PATH="$HOME/.guizo/bin:$PATH"
guizo run --proved ~/.guizo/examples/installments 10000 3
```

For Linux on x86-64, with AVX2: 316 MB to download, 3.4 GB on disk, no password. [About the install](https://guizo-lang.org/install/)

Rather check first? [Verify the signed statement of who made the archive](https://guizo-lang.org/install/#first) before anything runs.

The example splits 100.00 in three: 33.34, 33.33 and 33.33. Proving it, writing the program and running it took 4 to 6 seconds on four systems. Its promises hold for every price, and not only for those that a test tried:

```rust
#[total]
fn split(total: u64, count: u64) -> Vec<u64>
    requires { 0 < count }
    ensures nothing_is_lost { specs.sum result ≡ total }
    ensures as_many_as_asked { length result ≡ count }
    ensures fair { specs.Fair result }
```

> [!WARNING]
> This is an [alpha](https://github.com/guizo-lang/guizo/releases). No person has audited it, and its checker [can still be fooled](../guizo/docs/KNOWN_LIMITATIONS.md) in seven known ways. Do not use it to protect anyone.
> Most of the text and code of this fork was written by AI agents under the owner's direction, and [no second person reviews changes](../guizo/docs/THREAT_MODEL.md#not-mitigated-yet).

## Now break it

```sh
cp -r ~/.guizo/examples/installments .
sed -i 's/total % count/0/' installments/src/main.rt
guizo prove installments
```

This forgets the cents that are left over. A test with 100.00 in four parts sees nothing wrong. Guizo writes no program, and names the promise that breaks:

```text
error: `split` has goals that its tactic doesn't prove
...
    goal returns-clause-nothing_is_lost, line 26 : ⟦specs.sum result ≡ total⟧ ...
```

## Then write your own

```sh
guizo new change
guizo run --proved change
```

This makes a small program that gives change, with a promise and its proof, for you to edit. It proves the program and prints 750. While you work, `guizo check change` names what is not proved yet, in 1 to 2 seconds.

## Put a program of yours here

You know Rust? Write 30 to 300 lines that do something you like: a game, a parser, a report. It is ordinary Rust, with no contract and no proof. The checks build it with `rustc` and with Guizo, which has to prove first that it is safe on every input, if [what is taken on trust](../guizo/docs/GUARANTEES.md#taken-on-trust) is right. It stands on [the page of the programs](https://guizo-lang.org/programs/#everyday) with your name. If Guizo refuses it, you found a fault, and that is worth as much.

It takes a browser, and nothing to install: [the five steps](../guizo/everyday/README.md), [ideas that wait for someone](https://github.com/guizo-lang/guizo/labels/everyday%20program), and [a machine in the browser](https://codespaces.new/guizo-lang/guizo?quickstart=1) with both compilers on it.

## What works today

A row counts as working only when a test in this repository uses it and passed in a public run. Most of it came with Rattle. [The whole list](../guizo/docs/FEATURES.md) has 152 rows, and says for each what shows it and who wrote it.

- [**The language**](../guizo/docs/FEATURES.md#the-language): 15 of 20 rows<br>**Works:** `match`, `?`, `const fn`, macros, raw pointers, files in `.rs`<br>**Not there:** Procedural macros, `union`, inline `asm!`
- [**Types and traits**](../guizo/docs/FEATURES.md#types-and-traits): 10 of 11 rows<br>**Works:** Generics, trait objects, `impl Trait`, destructors, and values that must be used up<br>**Not there:** A check, while it builds, of types that grow without end
- [**Async**](../guizo/docs/FEATURES.md#async): 8 of 9 rows<br>**Works:** `async fn`, `.await`, a runtime with timers and sockets, `select!`<br>**Not there:** `async` closures that lend what they hold
- [**Collections, text and numbers**](../guizo/docs/FEATURES.md#collections-text-and-numbers): 21 of 23 rows<br>**Works:** `Vec`, maps, sets, strings, formatting, SIMD<br>**Not there:** Contracts for most of it
- [**Files, time and threads**](../guizo/docs/FEATURES.md#files-time-and-threads): 14 of 17 rows<br>**Works:** Files, pipes, clocks, signals, threads, locks, channels<br>**Not there:** Starting another program
- [**Networking**](../guizo/docs/FEATURES.md#networking): 4 of 10 rows<br>**Works:** Addresses, TCP, UDP, and HTTP without its sockets<br>**Not there:** TLS, QUIC
- [**C and Rust**](../guizo/docs/FEATURES.md#c-and-rust): 6 of 9 rows<br>**Works:** Calls in both directions<br>**Not there:** A proof of the program that mixes them
- [**Proofs**](../guizo/docs/FEATURES.md#proofs): 6 of 8 rows<br>**Works:** What a function returns, what a program reads and writes, and that it ends<br>**Not there:** A proof for every safe program, and time
- [**The command `guizo`**](../guizo/docs/FEATURES.md#the-command-guizo): 7 of 8 rows<br>**Works:** `new`, `check`, `prove`, `run` and `test`<br>**Not there:** Crates from crates.io
- [**Tools**](../guizo/docs/FEATURES.md#tools): 8 of 10 rows<br>**Works:** Errors that point at the line, a formatter, an interpreter<br>**Not there:** Line numbers in a debugger
- [**Libraries for programs**](../guizo/docs/FEATURES.md#libraries-for-programs): 15 of 22 rows<br>**Works:** JSON, CSV, TOML, dates, gzip, a web server, a small database, regular expressions, SHA-256<br>**Not there:** TLS, an interface on a screen
- [**Systems**](../guizo/docs/FEATURES.md#systems): 1 of 5 rows<br>**Works:** Linux on x86-64 with AVX2. The checker alone also on ARM64: on Linux, and in part on macOS<br>**Not there:** Windows, and programs for ARM64 and macOS

## Why not plain Rattle?

| | Rattle, as published | Guizo |
|---|---|---|
| **The compiler** | [Build it yourself](../rattle/README.md#building-from-source), in four to six hours | [One command](#prove-a-program-in-seconds) |
| **A borrow in safe code** | Can last longer than what it borrows | [Refused](https://guizo-lang.org/faults/#named-impl-lifetimes) |
| **`x as u16`, built without a proof** | Can keep the bits that should go | [Drops them](https://guizo-lang.org/faults/#lossy-casts), as Rust does |
| **An axiom behind a module that is passed on** | The verdict can say nothing of it | [It is listed](https://guizo-lang.org/faults/#axiom-nobody-saw), but for one case |
| **A folder that the checker refuses twice** | `fresh.sh` can call it a pass | [It fails](https://guizo-lang.org/faults/#passed-when-refused), and shows the log |
| **A clone on Windows** | It stops, and leaves an empty folder | [Every file comes out](https://guizo-lang.org/faults/#names-that-windows-refuses) |
| **The next fault that you find** | ["Not maintained and not accepting contributions"](../README.md) | [It is read](../SECURITY.md), then corrected or listed as open |

[Every correction](https://guizo-lang.org/faults/) has a test that fails without it, and the name of who wrote it. By Rattle's own record, some of the faults let a false statement pass.

## Which fork is for you?

Several people continue Rattle, and the forks share work. This is what the page of each project said on 28 December 2026. Tell us if a line is wrong.

| | Guizo | [Open Rattle](https://github.com/openrattleorg/rattle) | [Rattle Foundation](https://github.com/rattle-foundation/rattle) |
|---|---|---|---|
| **In a few words** | Corrects faults one at a time, and keeps the evidence | The open community fork, with front end and UI, for many platforms | A continuation with the core first |
| **The compiler** | Linux on x86-64, with one command | Linux on x86-64, built from source | Linux on x86-64, with one command. For Windows, a preview that does not prove yet |
| **Check the download** | SHA-256, and [a signed statement](https://guizo-lang.org/install/#first) of the run that made it | There is no release to download | SHA-256 |
| **On a Mac** | The proof checker, [built from source](../guizo/docs/ANTT_ON_A_MAC.md) | The proof checker, built from source | The proof checker, from Homebrew |
| **In a browser** | [Two proof checkers](https://guizo-lang.org/check/), which run in the page | A page of recorded examples | [A playground](https://rattleplayground.dev) by an independent author, which proves and runs programs |
| **Choose it if** | You want to see what was wrong, and the test that shows it | You want to build with a large community, or work on UI | You want Homebrew, Docker or Windows |

None of them is affiliated with Anthropic. Most corrections in Guizo were written first by other people, many of them in other forks, and [each one is named](https://guizo-lang.org/faults/).

## Do not take our word for it

- **The same bytes, twice.** Two machines built the compiler that you download, both from the same earlier compiler, and it came out equal. No one outside the project has built it yet. [Both runs, and what they began with](https://guizo-lang.org/install/#before)
- **4,535 tests passed, and one failed.** The compiler that you download ran Rattle's own tests and ours in [a public run](../guizo/docs/TESTING.md#what-runs-when-someone-asks-for-the-original-tests). The one that failed shows a known difference from Rust, on tuples of 13 fields. The checker passed all of its own. That is a test and not a proof: no theorem covers the compiler, and [faults are known to be open](../guizo/docs/GUARANTEES.md#known-to-be-false).
- **A first tool of its own.** [A program proved in Guizo](../guizo/programs/README.md) reads the paths of the tree and names those that Windows cannot check out. The other checks are still in Python.
- **Every claim has a receipt.** [The status](../guizo/docs/STATUS.md) gives its evidence and a label, down to "unknown".

Right now: [![guizo-checks](https://github.com/guizo-lang/guizo/actions/workflows/guizo-checks.yml/badge.svg?branch=main)](https://github.com/guizo-lang/guizo/actions/workflows/guizo-checks.yml) The compiler to install is [v0.1.0-alpha.7](https://github.com/guizo-lang/guizo/releases/tag/v0.1.0-alpha.7), of 28 December 2026. [What it can and cannot do](https://guizo-lang.org/install/), and [what changed since](https://guizo-lang.org/changelog/).

## Fair questions

Was it made with AI, who reviews, how do you check this without trusting us? [Questions that you may have](../guizo/docs/QUESTIONS.md) answers these and more.

**What does a proof cover?** The promises, down to a model of Linux on x86-64. [Not time, and not the hardware itself](../guizo/toolchain/README.md#what-a-verdict-says).

**Who wrote the corrections?** Other people did, first, but for a few. Guizo tests their work, brings it together, and [names each one](https://guizo-lang.org/faults/).

**I know Rust. Where do I start?** [The guide](../rattle/docs/GUIDE.md), then [the primer](../antt/docs/primer.md) on proofs. For an AI agent there are [skills](../skills).

**What is it for?** Aegis, a privacy network that people at risk may rely on one day. Tests are not enough for that. [Charter](../guizo/docs/PROJECT_CHARTER.md) and [roadmap](../guizo/docs/ROADMAP.md)

## Add a segment

<p align="center">
<a href="https://guizo-lang.org/faults/"><picture>
<source media="(prefers-color-scheme: dark)" srcset="https://guizo-lang.org/readme/tail-dark.svg">
<img src="https://guizo-lang.org/readme/tail.svg" width="100%" alt="The rattle, lying down, with one segment for every five faults corrected. Bring the next one.">
</picture></a>
</p>

A rattlesnake gains a segment each time it sheds its skin. This one, for every five faults corrected.

[Open an issue](https://github.com/guizo-lang/guizo/issues) with a text that shows a fault, or with a link to your correction. Your name goes with it. A new way to make a false statement pass goes [in private](../SECURITY.md) first.

## Your first pull request

Most of what is open needs no compiler, only Python. One command, `python3 guizo/tools/run.py check`, runs every check of a change and says what to do about each one that fails. [The five steps](../CONTRIBUTING.md#your-first-pull-request) go from the clone to the pull request.

| You know | Start with |
|---|---|
| Python, shell, HTML or how to write | [A good first issue](https://github.com/guizo-lang/guizo/labels/good%20first%20issue): each one says which files to change, and how to see that it is done |
| Rust | [An everyday program](../guizo/everyday/README.md) of what you like, or [one with a promise and its proof](../guizo/programs/README.md) |
| Proofs | [The ways in which the checker can still be fooled](../guizo/docs/KNOWN_LIMITATIONS.md) |
| None of this, but you have an AI agent | Give it [the rules](../guizo/AGENTS.md) and [the skills](../skills). The checks are the same for you and for it |

---

<sub>**Guizo**, said *GHEE-zoo*, is Portuguese for the rattle of a snake. Not affiliated with or endorsed by Anthropic. "Rattle" and "AnTT" name the upstream projects. Apache-2.0, as upstream: [licence](../LICENSE), [notices](../NOTICE), and [Rattle's own description](../README.md), unchanged.</sub>
