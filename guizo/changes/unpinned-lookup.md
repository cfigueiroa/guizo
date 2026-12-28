### Fixed

- In a file of Rust, `poll` on a `Box<F>` or a `&mut F` runs the method of `F`, and not `Future::poll`. By AlxcBTW, of the Rattle Foundation.
