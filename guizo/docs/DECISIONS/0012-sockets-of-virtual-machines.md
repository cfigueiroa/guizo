# 0012. A program may open a socket between a virtual machine and its host

- Status: Accepted
- Date: 2026-12-26

## Context

- The base lets a program open sockets of three families, `AF_UNIX`, `AF_INET` and `AF_INET6`. The list is `is_family` in `rattle/logic/linux/calls/src/SystemCalls.antt`, which belongs to the [trusted base](../TRUSTED_COMPUTING_BASE.md) (VERIFIED, read at the base commit).
- `AF_VSOCK` is the family through which a virtual machine and its host talk. A machine without a network has no other socket to the outside. [Issue 242](https://github.com/cfigueiroa/guizo/issues/242) has a program that needs it, and that gets no verdict for the one number of its family.
- The model of Linux below the logic has the family. `socketFamilies` in `x86-model/x86-user/antt/X86User/Linux/External/Signature.antt` lists six: the three above, `AF_NETLINK`, `AF_PACKET` and `AF_VSOCK` (VERIFIED, read at the base commit).
- The base gives no reason for leaving the family out. What it says beside the list is about the type and the protocol of a socket: "Another type or protocol can give a socket of another family, or start the loader of modules."

## Decision

`is_family` lists `AF_VSOCK` too, and so does `is_plain_socket` in `rattle/logic/linux/signatures/src/Signatures.antt`, which says what a crate assumes of the call. Nothing else changes: the types and protocols that pass are those that passed.

## Consequences

- A program can open such a socket and have a verdict. `bind`, `listen`, `connect` and `accept4` already take an address of any bytes, so they need no change.
- The list stands in two files, since a crate cannot import the first one. The base's test `every_signature` asks that they be equal, and failed while only the first had the family (MEASURED, 2026-12-26, [run 51987277044](https://github.com/cfigueiroa/guizo/actions/runs/51987277044), part `rest`).
- The backend's proof has to hold with the longer list, because it shows that each call that passes is one that the model describes. It does not rest on this record.
- A compiler has the logic that it was built with inside, and refuses to prove with another: "this compiler was built with another logic; `RattleLinux` differs" (MEASURED, 2026-12-26, [run 51971333110](https://github.com/cfigueiroa/guizo/actions/runs/51971333110)). So the change is of use with the next compiler, and no published one can be told of it.
- More is claimed of Linux than before: that it treats this family as the model says. The base's authors wrote that part of the model, and the fork did not compare it with the kernel.
- `x86-run`, which runs a program on the model, makes no sockets of this family, as [its page](../../../x86-model/x86-run/docs/DETAILS.md) says. So a program with one cannot be tried there.
- `AF_NETLINK` and `AF_PACKET` stay out. Through them a program changes the network of the machine, and nobody asked for them.

## What would change this

- A new upstream version whose list has the family. Then the fork drops its own line.
- A fault that shows that Linux does something with such a socket that the model leaves out.

## Alternatives

- **To call C for it.** A contract of a function in C is an axiom, so the verdict would trust more, and not less.
- **Types such as `VsockListener` at once.** They are more code and need contracts of their own. The one line serves a program that lays out the address itself, and they can stand on it later.
