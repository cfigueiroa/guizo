# Libraries for programs

These libraries are tested, not proved. They read and write common formats, one of pictures among them, read and write HTTP and serve it, keep a small database and ask it with typed queries, and make web pages. All of them come from [Open Rattle](https://github.com/openrattleorg/rattle), another fork of Rattle, and its contributors wrote them.

They are ordinary Rust, in the part of the language that the compiler of Guizo takes, and use only the standard library. A program that uses one is built and not proved: nothing here has a contract, and `guizo prove` takes one crate. Where a comment in a source says that something is proved, it speaks of the origin, and nobody checked that here. For JSON with a proof, see [coilson](../programs/coilson/README.md).

They are EXPERIMENTAL. No person of this project has audited them, and `http`, `http2`, `server`, `files` and `ws` read what strangers send.

## What is here

Each crate was built from one source with two compilers, the published one of this project and `rustc`, and its tests ran with both.

<!-- A list, because a table of these cells is wider than the page. Each item starts with: Library. -->

- **[`json`](json/src/lib.rs)**<br>**What it does:** JSON values, read and written. JSON Pointer, JSON Patch, and a part of JSON Schema<br>**Tests that pass with Guizo:** 110 · **With `rustc`:** 110<br>**Who wrote it:** noler-projects, PrivacyOnion, AlxcBTW, ABOY-lm, Simon.Driescher, Cassian433
- **[`csv`](csv/src/lib.rs)**<br>**What it does:** CSV, read in pieces of any size and written<br>**Tests that pass with Guizo:** 36 · **With `rustc`:** 36 · **Who wrote it:** PrivacyOnion
- **[`toml`](toml/src/lib.rs)**<br>**What it does:** A reader of TOML 1.0, for settings<br>**Tests that pass with Guizo:** 30 · **With `rustc`:** 30 · **Who wrote it:** PrivacyOnion
- **[`datetime`](datetime/src/lib.rs)**<br>**What it does:** Dates, times, time zones and durations, and the date formats of the web<br>**Tests that pass with Guizo:** 28 · **With `rustc`:** 28<br>**Who wrote it:** PrivacyOnion, THEMAN, AlxcBTW, ABOY-lm, noler-projects
- **[`compress`](compress/src/lib.rs)**<br>**What it does:** DEFLATE, gzip and zlib, both ways, with a limit on the output<br>**Tests that pass with Guizo:** 57 · **With `rustc`:** 57<br>**Who wrote it:** Farouk Umar, PrivacyOnion, noler-projects, David Niessen, AlxcBTW
- **[`image`](image/src/lib.rs)**<br>**What it does:** Pictures in PNG, read and written, and made smaller in linear light. Turns the colours of an ICC profile into sRGB. A JPEG is refused as `Unsupported`<br>**Tests that pass with Guizo:** 31 · **With `rustc`:** 31<br>**Who wrote it:** David Niessen, Farouk Umar, Qsai Wolf, noler-projects
- **[`http`](http/src/lib.rs)**<br>**What it does:** HTTP/1.1: reads requests, writes responses, and finds the function for a path. It opens no socket<br>**Tests that pass with Guizo:** 66 · **With `rustc`:** 66<br>**Who wrote it:** AlxcBTW, noler-projects, Alec Fritsch, PrivacyOnion, David Niessen, ZeroTrustZein, ajvikram
- **[`http2`](http2/src/lib.rs)**<br>**What it does:** HTTP/2: header compression, frames, streams, and the server's side of a connection. It opens no socket<br>**Tests that pass with Guizo:** 36 · **With `rustc`:** 36<br>**Who wrote it:** noler-projects, virp-mta, AlxcBTW
- **[`server`](server/src/lib.rs)**<br>**What it does:** A web server for HTTP/1.1 and HTTP/2: limits on what a request may take, answers sent in pieces, a clean stop, and a mode for many connections on a few threads, which speaks HTTP/1.1 alone. There is no TLS. **A function that panics ends the whole program**: see below<br>**Tests that pass with Guizo:** 137 · **With `rustc`:** 154<br>**Who wrote it:** noler-projects, AlxcBTW, Alec Fritsch, ABOY-lm, PrivacyOnion, Novatory, David Niessen, Simon.Driescher
- **[`files`](files/src/lib.rs)**<br>**What it does:** Serves a folder: the kind of each file, `ETag`, requests that ask for a file only if it changed, and parts of a file. A path or a link never leads out of the folder. `server` sends its answers<br>**Tests that pass with Guizo:** 50 · **With `rustc`:** 50<br>**Who wrote it:** noler-projects, AlxcBTW, ABOY-lm, Alec Fritsch, PrivacyOnion, David Niessen
- **[`ws`](ws/src/lib.rs)**<br>**What it does:** WebSocket (RFC 6455): the opening, frames, messages and compression, for both sides of a connection. It opens no socket<br>**Tests that pass with Guizo:** 156 · **With `rustc`:** 156<br>**Who wrote it:** PrivacyOnion, Farouk Umar, AlxcBTW, noler-projects, Alec Fritsch
- **[`db`](db/src/lib.rs)**<br>**What it does:** A small SQL database in one file<br>**Tests that pass with Guizo:** 82 · **With `rustc`:** 82<br>**Who wrote it:** ABOY-lm, tony-aikit, PrivacyOnion, noler-projects
- **[`no-panic`](no-panic/src/lib.rs)**<br>**What it does:** Finds the places in a source file that can panic<br>**Tests that pass with Guizo:** 15 · **With `rustc`:** 15 · **Who wrote it:** AlxcBTW
- **[`orm`](orm/src/lib.rs)**<br>**What it does:** Describes a table of `db` as a struct, and reads and writes its rows with typed queries. A column of another table or a value of another type does not compile. No value enters the text of the SQL<br>**Tests that pass with Guizo:** 27 · **With `rustc`:** 30 · **Who wrote it:** Csaba Apagyi
- **[`ui`](ui/src/lib.rs)**<br>**What it does:** Web pages as a tree of elements: HTML, the difference between two trees, styles<br>**Tests that pass with Guizo:** 85 · **With `rustc`:** 96<br>**Who wrote it:** noler-projects, PrivacyOnion, THEMAN, AlxcBTW, David Niessen, virp-mta, ABOY-lm, Novatory, ethaenall
- **[`ui-primitives`](ui-primitives/src/lib.rs)**<br>**What it does:** The parts of a page, such as menus, dialogs and tables, with the keyboard and for screen readers<br>**Tests that pass with Guizo:** 141 · **With `rustc`:** 141<br>**Who wrote it:** noler-projects, THEMAN, ABOY-lm, Fabian, David Niessen
- **[`ui-charts`](ui-charts/src/lib.rs)**<br>**What it does:** Line, bar and pie charts as SVG, with a table for screen readers<br>**Tests that pass with Guizo:** 14 · **With `rustc`:** 14 · **Who wrote it:** noler-projects

These are the results of [run 52161540750](https://github.com/cfigueiroa/guizo/actions/runs/52161540750) on 2026-12-27, with Guizo v0.1.0-alpha.6 and `rustc` 1.99.0-nightly of 2026-08-14 (MEASURED). No test failed with either. The names are those of the commits that touched the `src` folder of each library, as the history of the origin has them, without its bots.

The 11 tests of `ui` that only `rustc` runs carry a condition of the origin, `#[cfg(panic = "unwind")]`, which leaves them out of a build with Rattle. Seven start another program, which the library of Guizo could not do before `v0.1.0-alpha.6`. Three make a link to a folder, and one tests a helper of the others. The 3 of `orm` have the same condition, which this project added: two catch a panic, and one starts the test program again with words that only that of `rustc` knows. Of the 17 of `server`, one has that condition in the origin and 16 got it here: 13 need a panic to be caught, and 3 start the test program again. No other test ends in another way, or exists in one build only.

## A panic ends the server

With `rustc`, a function of `server` that panics costs one request: the client gets a 500, and the server goes on. In a program built with Guizo [nothing can catch a panic](missing/catch_unwind.rs), so one request that makes a function panic ends the program for everybody. Write each function to return an error, and give it to `server::fallible`, which answers 500 and keeps the server up. An index out of bounds, an `unwrap` and an overflow panic too. [`no-panic`](no-panic/src/lib.rs) finds such places in a source file. Have something start the program again if it ends.

## Using them

You need [the toolchain](../toolchain/README.md) and a checkout of this repository. [`build.sh`](build.sh) builds a program with the libraries that you name, and checks no proof:

```sh
guizo/stack/build.sh guizo/stack/examples/csv_to_json.rs csv_to_json csv json
printf 'name,city\nAna,Recife\n' | ./csv_to_json
```

This prints `{"name":"Ana","city":"Recife"}`. [The example](examples/csv_to_json.rs) is 65 lines. A test builds it with both compilers and compares what they say, for good input and for bad.

[The other example](examples/serve_folder.rs) serves a folder, and has a WebSocket at `/echo` that sends back what it hears:

```sh
guizo/stack/build.sh guizo/stack/examples/serve_folder.rs serve_folder files http server ws
./serve_folder guizo/docs
```

Its files are at the address that it prints. A test asks it for files over HTTP/1.1 and HTTP/2, for a part of one, for one outside of the folder, and for an echo.

The first lines of `src/lib.rs` of each library say what it promises and where it stops. The origin has a longer page for each: they are in [its folder `stack`](https://github.com/openrattleorg/rattle/tree/a0582d826dd6f805ca2345c12ac156852eceab3c/stack), at the commit that was taken.

## What was taken and what was not

Open Rattle had 65 crates there when the first of these were taken. 32 of them do cryptography or use a crate that does, and this project has not decided about those. The other 33 were built and tested in [run 51824366384](https://github.com/cfigueiroa/guizo/actions/runs/51824366384), with Guizo v0.1.0-alpha.3. A crate comes in only if it builds, all of its tests pass, and the same holds for what it uses. `orm` is newer than those. It also speaks to PostgreSQL in the origin, through the crate `postgres`, which signs in with cryptography. That part was left out, so here it works with `db` alone. `image` came later than those too, and without its part for JPEG: see the table.

None of the crates that came in has a cipher or random numbers of its own, and one has a cryptographic hash. `ws` has a SHA-1, in [`src/sha1.rs`](ws/src/sha1.rs), because RFC 6455 makes the first answer of a server with it. That answer shows that the server read the request, and protects nothing. SHA-1 is broken, so the module is private to the crate, and nothing outside it can call it. The random numbers that a client needs come from its caller. Encryption is the work of what carries the connection, and nothing here does it. `compress` has the checksums of its formats, CRC-32 and Adler-32, and `db` and `ui` have FNV-1a. In `db` it finds a damaged file, and not one that somebody changed on purpose. In `ui` it makes names. Some tests make their input with a generator that starts from a fixed number.

The crates that waited for `std::process::Command`, or for the type of a function as `Any`, were tried again on 2026-12-26 in [run 52036479874](https://github.com/cfigueiroa/guizo/actions/runs/52036479874), with Guizo v0.1.0-alpha.6 (MEASURED). `rustc` passes all the tests of each. The numbers of `ui-state`, `jobs` and of those that use them are from there.

| Crate | Why it is not here |
|---|---|
| JPEG, in `image` | All of its tests pass. It says that it follows the code of libjpeg step by step, and names no licence of libjpeg. A person has to look at that first. |
| `docs`, `bindgen` | All of their tests pass, 9 and 17, and nobody has brought them in yet: [issue 314](https://github.com/cfigueiroa/guizo/issues/314) and [issue 315](https://github.com/cfigueiroa/guizo/issues/315). |
| `ui-state` | 226 of its tests pass and 1 fails. The name of a function has one id as `Any` in each function that uses it, and another in the next. So this library takes a component that was drawn from one place, and then from another, for a new one, and draws all of it again. |
| `ui-web`, `ui-terminal` | All of their tests pass, 71 and 59. They use `ui-state`. |
| `ui-desktop` | 1 of its 60 tests fails, because [nothing can catch a panic](missing/catch_unwind.rs). It uses `ui-state` too. |
| `lsp` | It gives a `File` to a `Command` as its output, and the library takes none: [issue 316](https://github.com/cfigueiroa/guizo/issues/316). |
| `jobs` | 2 of its 21 tests fail. One has a job that panics, and nothing can catch that. The other starts itself again with the words that the test program of `rustc` knows. |
| `log`, `metrics`, `middleware` | 2, 2 and 1 of their tests fail, because nothing can catch a panic. They use `server`. |
| `gpu` | [No `extern "system"`](missing/extern_system.rs) in v0.1.0-alpha.6. The sources of the compiler have it since, by zimkk, and the next one to download will. |
| `foreign` | It is empty on Linux. |
| `cbindgen`, `deploy`, `gpu-core` | They pass. They are for exporting to C, for cloud hosts and for `gpu`, and nothing here needs them yet. |

[`runtime`](runtime/README.md), for asynchronous programs, came in by itself, with a page of its own, and `server` uses it. One of its tests fails here, because nothing can catch a panic, and that page says what follows from it.

## What the compiler lacks

Each program in [`missing/`](missing) is the smallest one that shows something that `rustc` takes and Guizo doesn't. A test asks for the same answer each time, so the day that the compiler to download learns one, the test says so.

<!-- A list, because a table of these cells is wider than a phone. Each item starts with: Program. -->

- **[extern_system.rs](missing/extern_system.rs)**<br>**What Guizo says:** Not supported yet · **What Open Rattle did:** [Commit 57315e14](https://github.com/openrattleorg/rattle/commit/57315e1454214fe63cdead4605e56b8447a6c03c)
- **[catch_unwind.rs](missing/catch_unwind.rs)**<br>**What Guizo says:** It builds, and the panic ends the program<br>**What Open Rattle did:** Nothing: a panic ends the program there too

## Following the origin

<!-- A list, because a table of these cells is wider than the page. -->

- **Origin**<br>[openrattleorg/rattle](https://github.com/openrattleorg/rattle), folder `stack`
- **Commit**<br>`a0582d826dd6f805ca2345c12ac156852eceab3c`, and `36cabc6416eb132fd070071e7f00646da05bde2b` for `orm`, and `f144776868b4908d77edc4db565615448bd2c98c` for `image`
- **Licence**<br>Apache-2.0, with the origin's [LICENSE](LICENSE). Copyright 2026 Open Rattle contributors.
- **What was changed**<br>Each source starts with a note of where it came from. In `toml/src/tests.rs`, a comment stands after three example addresses, because a check of this project asks for it. In `server`, 16 tests are left to `rustc`, and `server/src/lib.rs` says that the crate `https` is not here. `orm` came without its files for PostgreSQL, and three of its tests are left to `rustc`. Its proof of the text of the SQL was not taken: `orm/src/sql.rt` is here because a test compares it with the code. `image` came without its files for JPEG, and one of its tests asks that such a file is refused.

[`take.py`](take.py) writes the files from a checkout of the origin, with their notes. With `--check` it compares every file, and the workflow [`stack`](../../.github/workflows/stack.yml) does that on each run. A pull request may change a library here before the origin does, or in another way. [`ahead.txt`](ahead.txt) names those files with the pull request, `take.py --ahead` writes that, and such a file is not compared. To take a newer commit, change `COMMIT` there, or the commit of one library in `LATER`, run it, and run the tests.
