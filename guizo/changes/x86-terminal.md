### Fixed

- `x86-run` answers a request that only a terminal understands without asking Linux, so another thread cannot swap a terminal in between a check and the call. It also refuses to change the line discipline and to take the requests of the console. By AlxcBTW, of the Rattle Foundation.
