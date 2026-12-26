# The everyday programs

Ordinary programs in Rust, written by whoever wants to. Each one is built twice, with `rustc` and with the compiler that Guizo publishes, and both have to print the same. Guizo proves that a program is safe before it writes it, and nobody writes a contract or a proof for that.

A program that Guizo refuses is as welcome here as one that it takes. The tests of a compiler are written by the people who wrote the compiler, and they do not think of what you will think of. So yours may be the first to find a fault, and it stays here until the fault is gone.

## Add yours

You need no compiler and no Linux. All of it can be done on the page of the forge, and the check of your program answers in about a minute.

1. Think of a program of 30 to 300 lines that does something, and that is not in the table of [the page of the programs](https://guizo-lang.org/programs/) yet. The [open tasks](https://github.com/cfigueiroa/guizo/labels/everyday%20program) have ideas. If you take one, say so there. Your own idea needs no task.
2. On [the page of your e-mails](https://github.com/settings/emails), tick "Keep my email addresses private", if it is not yet. A commit shows the address of its author for good, so the checks refuse a private one.
3. On the forge, [make a new file](https://github.com/cfigueiroa/guizo/new/main/guizo/everyday) with the name `YOUR_PROGRAM/main.rs`. It begins with two lines, what it does and who you are:

   ```rust
   //! Prints a table with each column as wide as its widest cell, and the numbers to the right.
   // By YOUR-NAME-ON-THE-FORGE.
   ```

4. In the same folder, make `expected.txt`, with what it prints. [The Rust Playground](https://play.rust-lang.org/) runs it for you. If the program reads its input, put that in `input.txt`.
5. Open the pull request into `main`. The checks build your program with both compilers. When one of them fails, its last lines say what to do.

| File | What it has |
|---|---|
| `main.rs` | The program, with the standard library of Rust and nothing else, and without `unsafe`. 400 lines at the most |
| `expected.txt` | What it prints, byte for byte |
| `input.txt` | What it reads, if it reads |
| `refused.txt` | The line with which Guizo refuses it, if it does. The checks print it. This one means that you found something |

The program has to be your own work, or work that you may share under Apache-2.0. Say in the pull request if an AI wrote it with you: that is allowed, and it has to do what it says all the same.

## Try it with both compilers first

[Open a machine in the browser](https://codespaces.new/cfigueiroa/guizo?quickstart=1). It has `rustc` and Guizo on it, and takes some minutes to be ready the first time. The forge gives each account some hours a month of these for nothing. Write your two files there, and ask in its terminal:

```sh
python3 guizo/tools/run.py everyday --guizo "$(command -v guizo)" YOUR_PROGRAM
```

It says what the check of the pull request will say. The same machine takes your change to a pull request: it makes the fork for you.

## Run them on your own machine

On x86-64 Linux, with `rustc` 1.85 or later and [Guizo installed](https://guizo-lang.org/install/):

```sh
python3 guizo/tools/run.py everyday --guizo ~/.guizo/bin/guizo YOUR_PROGRAM
```

Without `--guizo` it only looks at the files. Without a name it takes all of them.

## What a pass says

It says that the program is safe on every input: no access to memory that is not its own, and none of what Rust calls undefined behaviour. It does not say that the program prints the right thing for other inputs, that it ends, or that it never panics. For that, a program needs [a contract](../examples/installments/README.md), and [the project's own programs](../programs/README.md) have theirs.
