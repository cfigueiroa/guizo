# The everyday programs

Ordinary programs in Rust, written by whoever wants to. Each one is built twice, with `rustc` and with the compiler that Guizo publishes, and both have to print the same. Guizo proves that a program is safe before it writes it, and nobody writes a contract or a proof for that.

A program that Guizo refuses is as welcome here as one that it takes. The tests of a compiler are written by the people who wrote the compiler, and they do not think of what you will think of. So yours may be the first to find a fault, and it stays here until the fault is gone.

## Add yours

It takes a browser and an account on the forge. There is nothing to install, and no proof to write.

Think of a program of 30 to 300 lines that does something, and that is not on [the page of the programs](https://guizo-lang.org/programs/) yet. Your own idea needs no task. The [open tasks](https://github.com/cfigueiroa/guizo/labels/everyday%20program) have ideas too: if you take one, say so there.

1. **Keep your address private.** On [the page of your e-mails](https://github.com/settings/emails), tick "Keep my email addresses private", if it is not yet. A commit shows the address of its author for good, so the checks refuse a private one.
2. **[Open a machine in the browser](https://codespaces.new/cfigueiroa/guizo?quickstart=1).** It has `rustc` and Guizo on it. The first time it takes some minutes, and it is ready when `guizo version` answers in its terminal. The forge gives each account some hours a month of these for nothing.
3. **Write `guizo/everyday/YOUR_PROGRAM/main.rs`.** The name of the folder has small letters, digits and `_`. If the program reads its input, put that in `input.txt` beside it. The file begins with two lines, what it does and who you are:

   ```rust
   //! Prints a table with each column as wide as its widest cell, and the numbers to the right.
   // By YOUR-NAME-ON-THE-FORGE.
   ```

4. **Ask both compilers.** The first line writes `expected.txt`, with what the program prints. Read it: whether it is right, only you can say. The second line says what the check of the pull request will say.

   ```sh
   python3 guizo/tools/run.py everyday --write YOUR_PROGRAM
   python3 guizo/tools/run.py everyday --guizo guizo YOUR_PROGRAM
   ```

5. **Send it.** The commit asks if it may link the machine to a fork of yours, new or old: answer `y`. Then open `https://github.com/cfigueiroa/guizo/compare/main...YOUR-NAME:FORK:my-program?expand=1`, with your account and the name of your fork in it, `guizo` or `rattle`. If you had a fork of Rattle already, the address that the push prints leads to Rattle, which takes no contributions.

   ```sh
   git switch -c my-program
   git add guizo/everyday/YOUR_PROGRAM
   git commit -m "Add YOUR_PROGRAM"
   git push -u origin my-program
   ```

A person starts the checks of a pull request from outside, and again after each change that you push, so they can wait some hours. Nothing is wrong with your pull request while it waits. Once they run, the check of your program answers in about a minute, and the others in about eight.

| File | What it has |
|---|---|
| `main.rs` | The program, with the standard library of Rust and nothing else, and without `unsafe`. 400 lines at the most |
| `expected.txt` | What it prints, byte for byte |
| `input.txt` | What it reads, if it reads |
| `refused.txt` | The line with which Guizo refuses it, if it does. The checks print it. This one means that you found something |

The checks build with the edition 2024 of Rust, and give the program 10 seconds to run. It has to end with the status 0, also when it tells of a mistake in its input, and only what it prints with `println!` counts, not with `eprintln!`. It has to print the same each time, so sort what comes out of a `HashMap`. If the input needs an e-mail address, take one of `example.com`: any other is held for the address of a person.

The program has to be your own work, or work that you may share under Apache-2.0. Say in the pull request if an AI wrote it with you: that is allowed, and it has to do what it says all the same.

## Without the machine

You can make the files on the page of the forge too, and let [the Rust Playground](https://play.rust-lang.org/) run the program. [The form](https://github.com/cfigueiroa/guizo/new/main/guizo/everyday) for the first file, with the name `YOUR_PROGRAM/main.rs`, puts it on a new branch of your fork. Make `expected.txt` on that same branch, and only then open the pull request. If you use the link a second time, you begin another branch, and each of the two lacks a file.

## Run them on your own machine

On x86-64 Linux, with `rustc` 1.85 or later and [Guizo installed](https://guizo-lang.org/install/):

```sh
python3 guizo/tools/run.py everyday --guizo ~/.guizo/bin/guizo YOUR_PROGRAM
```

Without `--guizo` it only looks at the files. Without a name it takes all of them.

## What a pass says

It says that the program is safe on every input: no access to memory that is not its own, and none of what Rust calls undefined behaviour. That is what the proof says about the program that the compiler read. The front end that reads it is trusted, and is [known to be wrong in places](../docs/GUARANTEES.md#known-to-be-false). It does not say that the program prints the right thing for other inputs, that it ends, or that it never panics. For that, a program needs [a contract](../examples/installments/README.md), and [the project's own programs](../programs/README.md) have theirs.
