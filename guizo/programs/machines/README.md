# The registry of the machines

The library `machines` has what a server knows of its machines: a text with one line of JSON for each. It writes and reads that text, and it says what a message of an agent changes in it. The program [`keep_registry`](../keep_registry/src/main.rt) keeps the text in a file. This project wrote both, on top of [messages](../messages/README.md) and [coilson](../coilson/README.md).

It is EXPERIMENTAL, as everything here is.

```console
$ cat lines
{"Hello":{"version":1,"name":"web-1"}}
{"Facts":{"processors":8,"memory_total":33554432000,"memory_available":21474836480,"processes":312,"up":86400}}
$ keep_registry registry 1766545200 < lines
$ echo '{"Hello":{"version":1,"name":"db-1"}}' | keep_registry registry 1766548800
$ cat registry
{"name":"web-1","version":1,"first_seen":1766545200,"last_seen":1766545200,"facts":{"processors":8,"memory_total":33554432000,"memory_available":21474836480,"processes":312,"up":86400}}
{"name":"db-1","version":1,"first_seen":1766548800,"last_seen":1766548800,"facts":null}
```

## The file

There is one line for each machine, in the order in which the server met them.

| Member | What it says |
|---|---|
| `name` | The name in the machine's `Hello`. No two lines have the same one. |
| `version` | The version in its last `Hello`. |
| `first_seen`, `last_seen` | When its first message and its last one came, in whole seconds. The caller gives the time. |
| `facts` | What it said of itself last, with the fields of `Facts` in [messages](../messages/README.md), or `null` if it never did. |

A line may be written by hand, with its members in any order, spaces, and any character as an escape. The next save writes it in the form above. In three things `read_line` is stricter than `serde_json` with the plain derive. These lines are machines for `serde_json` and none here:

- a line with a member that a machine doesn't have,
- a line without `facts`, where `null` has to be said,
- the members as an array.

An empty line is no machine either.

## The program

`keep_registry FILE SECONDS` reads the lines of one agent from its standard input, as [`read_from_agent`](../read_from_agent/src/main.rt) prints them. Then it reads the registry in `FILE`, and leaves the new one there. `SECONDS` is when the lines came. No `FILE` is an empty registry.

| Status | `FILE` | When |
|---|---|---|
| 0 | has the new registry | Every line was a message. |
| 2 | has the new registry | A line was no message, or came before the first `Hello`. That line changed nothing, and the others count. |
| 3 | is as it was | A line of the registry is no machine, or its name is there already. The program says which line. |
| 1 | is as it was | The arguments are wrong, or a call of Linux failed. The program says what it couldn't do. |

`Hello` brings a new machine, which comes last, or a new version. `Facts` takes the place of the facts before it. Every message says that its machine was seen. All that comes after a `Hello` is from the machine that it named, up to the next `Hello`.

It writes the new text to `FILE.new`, which must not be there yet, and waits until the disk has it. Then Linux gives that file the name `FILE`, in one step. So whoever reads `FILE` finds the old registry or the new one, and never a part of one.

## Reading and changing it with jq

```console
$ jq -r .name registry
web-1
db-1
$ jq -r 'select(.facts == null).name' registry
db-1
$ jq -r 'select(.last_seen < 1766548800 - 600).name' registry
web-1
$ jq -r 'select(.facts != null) | "\(.name) \(.facts.memory_available * 100 / .facts.memory_total | floor)%"' registry
web-1 64%
$ jq -r '.first_seen |= todate | "\(.name) \(.first_seen)"' registry
web-1 2025-12-24T03:00:00Z
db-1 2025-12-24T04:00:00Z
$ jq -c 'select(.name != "db-1")' registry > registry.new && mv registry.new registry
```

`jq` 1.7 wrote back numbers over 2^53 as they were, as long as it didn't reckon with them:

```console
$ echo '{"name":"it","version":1,"first_seen":18446744073709551615,"last_seen":9007199254740993,"facts":null}' | jq -c .
{"name":"it","version":1,"first_seen":18446744073709551615,"last_seen":9007199254740993,"facts":null}
$ echo '{"name":"it","version":1,"first_seen":18446744073709551615,"last_seen":9007199254740993,"facts":null}' | jq -c '.last_seen += 0'
{"name":"it","version":1,"first_seen":18446744073709551615,"last_seen":9007199254740992,"facts":null}
```

The last change above goes through `registry.new` on purpose. While that file is there, `keep_registry` saves nothing:

```console
$ touch registry.new
$ keep_registry registry 1766548860 < lines
keep_registry: the new registry can't be saved
(status 1)
```

If `keep_registry` is ended while it saves, `registry.new` stays, and somebody has to remove it.

A line that is no machine stops every save until it is mended, and the file stays as it was:

```console
$ cp registry mine && echo "web-2, bought in May" >> mine
$ keep_registry mine 1766548860 < lines
keep_registry: line 2 of the registry is no machine, or its name is there already
(status 3)
$ cat mine
{"name":"web-1","version":1,"first_seen":1766545200,"last_seen":1766545200,"facts":{"processors":8,"memory_total":33554432000,"memory_available":21474836480,"processes":312,"up":86400}}
web-2, bought in May
```

## What is proved of the library

| In the contract | In words |
|---|---|
| `result ≡ shaped.line machine.now`, on `line` | The text of a machine is the one of the tree in [Shape.antt](specs/Shape.antt). |
| `taking.line result ≡ Some machine.now`, on `line` | `read_line` gives the same machine back from it, whatever is in its name. |
| `HasNoEnd result`, on `line` | There is no end of a line in it, so a name can't make two lines of one. |
| `result ≡ taking.line line.now`, on `read_line` | It gives the machine that the line is by [Taking.antt](specs/Taking.antt), and `None` if it is none. |
| `result ≡ listed.read text.now`, on `read` | It gives the machines of all lines, or the number of the first line that is no machine or repeats a name. [Registry.antt](specs/Registry.antt) is that rule. |
| `listed.IsOnce result`, on `read` | No name is there twice in what it gives. |
| `listed.AreOnce machines.now → listed.read result ≡ Ok machines.now`, on `write` | Reading what was written gives the same machines, as long as no name is there twice. |
| `told.find other machines.new ≡ told.find other machines.old`, for every `other` that is not `name.now`, on `seen` | Whoever is looked up under another name than the sender's is found as before. Nothing happens to any other machine. |
| `told.find name.now machines.new ≡ told.after message.now name.now seconds (told.find name.now machines.old)`, on `seen` | What changes of the sender is in `after` in [Telling.antt](specs/Telling.antt), and nothing else does. |
| `machines.new ≡ told.seen …`, on `seen` | A machine that is known keeps its place, and a new one comes last. |
| `listed.AreOnce machines.old → listed.AreOnce machines.new`, on `seen` | No name is there twice afterwards. |
| `result ≡ told.update seconds text.now lines.now`, on `update` | The new text is what the lines make of the old one, each line in its turn. The flag says whether every line was a message that came after a `Hello`. |
| `told.IsAgain result`, on `update` | The new text is a registry again: `read` gives the machines that it was written from. |
| `#![total]` | Every function ends, and none panics. It may abort when memory runs out. |

`find` gives the first machine that has a name. It has three lines, and it is all that a person has to read to know what `seen` promises about the other machines.

## What is proved of the program

The proof is about each call of Linux, at every moment, and about what the calls did together when the program ends. [keep_registry/specs/Lib.antt](../keep_registry/specs/Lib.antt) has it.

| In the contract | In words |
|---|---|
| `specs.IsExpected`, on `main` | It opens `FILE` only to read. It makes `FILE.new`, and only if that is not there yet. It reads its standard input and the file that it opened, and nothing else. It writes to the file that it made and to standard error, and nowhere else. It asks for that file to be on the disk, gives it the name `FILE`, or removes it. It never removes a `FILE.new` that it didn't make. The program itself asks nothing else of Linux. |
| `saves`, in `IsKeeping` | It makes `FILE.new` only when it has read all lines and the whole registry, to the end of both, and when the new text is `update` of the two. So a registry with a bad line is never written over. |
| `puts_in_place`, in `IsSaving` | `FILE.new` gets the name `FILE` only after it got the whole new text and Linux said that the disk has it. |
| `specs.Ends`, for the status 0 or 2 | The new registry has the name `FILE`: Linux said that this step worked. With 0 every line was a message, and with 2 one was not. |
| `specs.Ends`, for the status 3 | A line of the registry is no machine or repeats a name. All that the program did after it had read that was to say which line, in these words and with this number. |
| `#![never_panics]` | It never panics. It may abort when memory runs out. |

@RUN_PROOF@

## What is not proved

- **What Linux does with the calls.** That a new name comes in one step, and that a file is on the disk after `fsync`, is what the manual pages say. The folder itself is not written out, so after a loss of power the old registry may be back. It is whole too.
- **Why the status is 1.** The contract says nothing of a run that ends with it. A program that always gave up would meet it too. The comparison is what speaks against that: see [the mistakes](#the-mistakes).
- **The other words on standard error.** The contract has those about a line of the registry. The others are compared.
- **Two copies at once.** The one that starts to save second gives up, because `FILE.new` is there. But if the first has ended by then, the second writes over what it did, since it had read `FILE` before. So let one run at a time, for example with [`run_with_limit --alone`](../time_limit/README.md).
- **The mode and the owner of the file.** The new file can be read and written by its owner alone, whatever the old one was. A `FILE` that is only to be read gets a new one in its place, and a link is replaced and not followed.
- **That the time is right.** `SECONDS` is taken as it is, and a `last_seen` may be before `first_seen`.
- **That a machine is who it says.** Any `Hello` is believed.
- **That the specification is the right one.** A language model wrote it, and no person has reviewed it. The comparison below is what speaks for it.
- **The tools under the proof.** The compiler, the checker of proofs, Linux and the machine are trusted, as for [the other programs](../README.md#what-is-not-proved).

A message that is damaged on its way costs more than itself if it is a `Hello`: what comes after it goes to the machine that spoke before. `read_from_agent` reads the frames of one connection, and there the first message is the `Hello`.

## How it was compared with Rust

[keep_registry/original](../keep_registry/original/src/main.rs) does the same in Rust, with `serde` 1.0.228 and `serde_json` 1.0.157. Bazel does not build it. One command gives the same registry and the same lines to both, and compares the file, every byte that they say, the status, and what else is in the folder:

```bash
cd guizo/programs && bazel build //... && bash keep_registry/compare.sh
```

@RUN_COMPARED@

## The mistakes

Each file in the folders `mistakes` of both crates changes one place of the code, and the proof has to refuse it for the reason that the file names.

@RUN_MISTAKES@

## Speed

@RUN_SPEED@

## Using the library

```python
deps = ["//machines"],  # in the BUILD.bazel of the program
```

```rust
let (text, is_fine) = machines::update(&old, &lines, seconds)?;
```
