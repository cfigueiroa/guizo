# AnTT on a Mac

AnTT is the proof checker of Guizo. This page says how to build it on a Mac with Apple silicon and how to check a proof with it.

It is about the checker alone. The compiler of Guizo runs on Linux on x86-64, and it makes programs for that system alone. There is no compiler for a Mac.

## What you need

- A Mac with Apple silicon.
- Apple's command line tools: `xcode-select --install`.
- `rustup`, from <https://rustup.rs>. The version of Rust that AnTT is built with stands in `antt/rust-toolchain.toml`, and `rustup` fetches it by itself.

## Build it

```sh
git clone https://github.com/cfigueiroa/guizo.git
cd guizo/antt
cargo build --locked --release -p antt -p antt-core
```

This makes two programs in `target/release`. `antt` reads what people write and checks it. `antt-core` reads the files that `antt` leaves, and checks each term again with the proved kernel.

## Check the standard library

```sh
export ANTT_CACHE_DIR=$(mktemp -d)
target/release/antt check lib
target/release/antt-core --show std.Nat.add_comm "$ANTT_CACHE_DIR"
```

The first check has an empty folder to work in, so nothing is taken on trust from an earlier run. The last command prints the statement of one theorem as the kernel read it.

## Check a proof of your own

The folder `guizo/ci/smoke/accept` is a small project with true statements. Start from a copy of it, beside it, so that the paths in its `antt-project.json` still lead to the library:

```sh
cd ../guizo/ci/smoke
cp -R accept mine
cd mine
../../../../antt/target/release/antt check --no-cache src
```

The exit status is 0, because every statement is proved. The last of them, in `src/Lib.antt`, says that 2 + 2 is 4:

```antt
two-plus-two : ◌≡◌ {A = ℕ} (2 + 2) 4
two-plus-two = refl
```

Write 5 in place of 4 and check again. The checker names `two-plus-two`, and the exit status is 1. The folder `guizo/ci/smoke/reject` has that false statement.

## What is different on a Mac

- `--process-memory` does nothing. The checker cannot ask macOS how much memory it holds, so it stops at no limit of its own on that. The limits on steps and on the memory of one item work as on Linux.
- A disk of a Mac takes `Nat.antt` and `nat.antt` for one file. Two modules whose names differ in case alone cannot stand in one folder.

## What was tested

The workflow `antt-arm64` builds the checker on macOS when someone asks for it, checks the library, runs the two projects of `guizo/ci/smoke`, and asks for the tests of AnTT. On 2026-12-25 the build and the checks passed on macOS 26 with Apple M1. Not all of the tests have passed there yet. [TESTING.md](TESTING.md#antt-on-arm64) has the runs.
