#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Checks that a panic unwinds in a build with `--panic unwind`: each function drops what it holds, and `catch_unwind` or
# the end of `main` stops it. A panic of the library's own, such as an overflow's, unwinds like any other. It builds the
# standard library from its sources and runs the program, so it needs a sandbox.
set -euo pipefail

rattle=$(realpath -s "$RATTLE")
library=$(realpath -s "$(dirname "$0")/../../library")
mkdir -p "$1"
cd "$1"

# The program's status is the number of the first step that went wrong.
cat > app.rt << 'END'
#![dialect(Rust)]

use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Writes its letter when it is dropped.
struct Note<'a>(&'a RefCell<String>, char);

impl Drop for Note<'_> {
    fn drop(&mut self) {
        self.0.borrow_mut().push(self.1);
    }
}

fn caught<R>(function: impl FnOnce() -> R) -> Result<R, String> {
    catch_unwind(AssertUnwindSafe(function)).map_err(|payload| match payload.downcast_ref::<String>() {
        Some(message) => message.clone(),
        None => String::from("no string"),
    })
}

fn fails(message: &str) -> Vec<String> {
    if !message.is_empty() {
        panic!("failed: {message}");
    }
    vec![String::from("kept")]
}

fn holds_two(log: &RefCell<String>, message: &str) -> Vec<String> {
    let _first = Note(log, 'a');
    let made = {
        let _second = Note(log, 'b');
        fails(message)
    };
    log.borrow_mut().push('c');
    made
}

fn takes(_note: Note<'_>, made: Vec<String>) -> usize {
    made.len()
}

fn in_a_loop(log: &RefCell<String>) -> usize {
    let mut count = 0;
    for letter in ['x', 'y', 'z'] {
        let _note = Note(log, letter);
        if letter == 'y' {
            fails("in a loop");
        }
        count += 1;
    }
    count
}

fn calls(log: &RefCell<String>, function: &dyn Fn() -> usize) -> usize {
    let _note = Note(log, 'd');
    function() + 1
}

/// It catches a panic of its own while another one drops it.
struct Catches<'a>(&'a RefCell<String>);

impl Drop for Catches<'_> {
    fn drop(&mut self) {
        let inner = caught(|| fails("inside"));
        self.0.borrow_mut().push(if inner.is_err() { 'i' } else { '?' });
    }
}

fn is_failure<R>(result: Result<R, String>, message: &str) -> bool {
    result.err().as_deref() == Some(message)
}

fn steps() -> u8 {
    let log = RefCell::new(String::new());
    if caught(|| holds_two(&log, "")) != Ok(vec![String::from("kept")]) || log.take() != "bca" {
        return 1;
    }
    if !is_failure(caught(|| holds_two(&log, "two")), "failed: two") {
        return 2;
    }
    if log.take() != "ba" {
        return 3;
    }
    if !is_failure(caught(|| takes(Note(&log, 'p'), fails("argument"))), "failed: argument") || log.take() != "p" {
        return 4;
    }
    if !is_failure(caught(|| in_a_loop(&log)), "failed: in a loop") || log.take() != "xy" {
        return 5;
    }
    let own = Note(&log, 'o');
    let function = move || {
        let _own = &own;
        fails("closure").len()
    };
    if !is_failure(caught(|| calls(&log, &function)), "failed: closure") || log.take() != "d" {
        return 6;
    }
    drop(function);
    if log.take() != "o" {
        return 7;
    }
    let outer = caught(|| {
        let _catches = Catches(&log);
        fails("outside")
    });
    if !is_failure(outer, "failed: outside") || log.take() != "i" {
        return 8;
    }
    let nested = caught(|| {
        let _note = Note(&log, 'n');
        if caught(|| fails("first")).is_ok() {
            return 0;
        }
        fails("second").len()
    });
    if !is_failure(nested, "failed: second") || log.take() != "n" {
        return 9;
    }
    0
}

/// Each is a panic of the library's own, or of an operator.
#[inline(never)]
fn fails_in_place(way: u32, numbers: &[i32], zero: i32) -> i32 {
    let cell = RefCell::new(zero);
    match way {
        0 => i32::MAX + zero + 1,
        1 => numbers[numbers.len()],
        2 => 7 / zero,
        3 => 1 << (zero + 32),
        4 => -(i32::MIN + zero),
        5 => {
            let _held = cell.borrow_mut();
            let second = *cell.borrow();
            second
        }
        6 => numbers.get(9).copied().unwrap(),
        _ => {
            let mut sum = i32::MAX;
            sum += zero + 1;
            sum
        }
    }
}

fn core_steps() -> u8 {
    let texts = [
        "attempt to add with overflow",
        "index out of bounds",
        "attempt to divide by zero",
        "attempt to shift left with overflow",
        "attempt to negate with overflow",
        "RefCell already mutably borrowed",
        "called `Option::unwrap()` on a `None` value",
        "attempt to add with overflow",
    ];
    let log = RefCell::new(String::new());
    for (way, text) in texts.iter().enumerate() {
        let result = caught(|| {
            let _note = Note(&log, 'c');
            fails_in_place(way as u32, &[1, 2], 0)
        });
        if !result.err().unwrap_or_default().starts_with(text) {
            return 61 + way as u8;
        }
    }
    if log.take() != "cccccccc" {
        return 69;
    }

    static RUNS: AtomicUsize = AtomicUsize::new(0);
    std::panic::set_hook(Box::new(|_| {
        RUNS.fetch_add(1, Ordering::Relaxed);
    }));
    let result = caught(|| fails_in_place(0, &[], 0));
    drop(std::panic::take_hook());
    if result.is_ok() || RUNS.load(Ordering::Relaxed) != 1 {
        return 70;
    }
    0
}

struct Says(&'static str);

impl Drop for Says {
    fn drop(&mut self) {
        println!("{}", self.0);
    }
}

struct Fails;

impl Drop for Fails {
    fn drop(&mut self) {
        fails("destructor");
    }
}

extern "C" fn for_c() {
    fails("extern");
}

fn main() -> std::process::ExitCode {
    let _says = Says("main is left");
    match std::env::args().nth(1).as_deref() {
        Some("main") => {
            fails("main");
        }
        Some("overflow") => {
            fails_in_place(0, &[], 0);
        }
        Some("destructor") => {
            let _ = caught(|| drop(Fails));
        }
        Some("thread") => {
            let _ = caught(|| std::thread::spawn(|| fails("thread")).join());
        }
        Some("extern") => {
            let _ = caught(|| for_c());
        }
        _ => {
            let wrong = [steps(), core_steps()];
            return std::process::ExitCode::from(wrong.into_iter().find(|step| *step != 0).unwrap_or(0));
        }
    }
    std::process::ExitCode::from(20)
}
END

for level in --baseline ""; do
    app=app$level
    # shellcheck disable=SC2086
    "$rattle" build --unproved $level --panic unwind --library-crates core,os,access,heap,global,alloc,std \
        --crate-name app --output "$app" core="$library/core/src/lib.rt" os="$library/os/src/lib.rt,core" \
        access="$library/access/src/lib.rt,core,os" heap="$library/heap/src/lib.rt,core,access,os" \
        global="$library/global/src/lib.rt,core" alloc="$library/alloc/src/lib.rt,core,global" \
        std="$library/std/src/lib.rt,core,access,alloc,global,heap,os" app=app.rt,core,std

    status=0
    "./$app" > output 2> errors || status=$?
    [[ $status == 0 ]] || { echo "$app: step $status went wrong"; cat errors; exit 1; }

    # A panic that leaves main drops what it holds, writes what is buffered and ends with Rust's status.
    status=0
    "./$app" main > output 2> errors || status=$?
    [[ $status == 101 && $(cat output) == "main is left" ]] \
        || { echo "$app: a panic that leaves main gives $status and"; cat output errors; exit 1; }
    grep -q "failed: main" errors || { echo "$app: the panic has no message"; exit 1; }

    # So does an overflow that nothing can catch.
    status=0
    "./$app" overflow > output 2> errors || status=$?
    [[ $status == 101 && $(cat output) == "main is left" ]] \
        || { echo "$app: an overflow that leaves main gives $status and"; cat output errors; exit 1; }
    grep -q "add with overflow" errors || { echo "$app: the overflow has no message"; exit 1; }

    # A panic may leave none of these, so the program is aborted.
    for case in destructor extern thread; do
        status=0
        "./$app" $case > output 2> errors || status=$?
        ((status > 128)) || { echo "$app: a panic that leaves $case gives $status"; exit 1; }
        grep -q "cannot unwind" errors || { echo "$app $case: another message:"; cat errors; exit 1; }
    done
done
