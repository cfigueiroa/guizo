// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Guizo ends with: 132
//
// The name of a function has one `TypeId` in each function that uses it, and another in the next. Rustc
// gives it one everywhere. The first two lines of `main` hold with both compilers, and the last does not.

use std::any::{Any, TypeId};

fn page() {}

fn footer() {}

fn of<T>() {}

fn id_of<T: Any>(_: T) -> TypeId {
    TypeId::of::<T>()
}

fn first() -> TypeId {
    id_of(page)
}

fn second() -> TypeId {
    id_of(page)
}

fn main() {
    assert!(id_of(page) != id_of(footer), "two functions share an id");
    assert!(id_of(of::<u8>) != id_of(of::<u16>), "two arguments share an id");
    assert!(first() == second(), "one function has two ids");
}
