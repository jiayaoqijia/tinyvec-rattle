<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">tinyvec-rattle</h1>

<p align="center">
  <strong>Vectors in an array, without <code>unsafe</code>, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/Lokathor/tinyvec"><code>tinyvec</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20tinyvec%201.13.3-344%2C400%20calls-blue" alt="tested against tinyvec 1.13.3: 344,400 calls" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/Lokathor/tinyvec"><img src="https://img.shields.io/badge/port%20of-tinyvec-dea584?logo=rust&amp;logoColor=white" alt="port of: tinyvec" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!IMPORTANT]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and nobody has
> audited this code. The interface may change without notice.
>
> **Only tested, not proved:** that it does the same as the Rust crate, on 344,400 random calls, and that a vector on
> the heap has room for what was asked.
> **Missing:** `splice`, `dedup`, `fill` and `drain` for a `SliceVec`, Serde and other optional features. See
> [What is missing](#what-is-missing).

`tinyvec` has three vectors. An `ArrayVec` keeps its elements in an array, and never uses the heap. A `TinyVec` starts
like that, and moves to the heap when it grows. A `SliceVec` uses a slice that it borrows. What sets them apart from
other such crates is that **an unused slot holds a value too**, mostly a default. So nothing is ever uninitialised, and
no line needs `unsafe`.

```rust
use tinyvec::{ArrayVec, SliceVec, TinyVec};

let mut v: TinyVec<u32, 4> = TinyVec::from([1, 2, 3, 4]);
assert!(v.is_inline());                    // in place
v.push(5);
assert!(v.is_heap());                      // now on the heap

let mut a: ArrayVec<u32, 4> = ArrayVec::new();
a.extend([7, 8, 9]);
a.pop();
assert!(a.into_inner() == [7, 8, 0, 0]);   // the unused slots hold defaults

let mut slots = [1, 2, 3, 0, 0];
{
    let mut s = SliceVec::from_slice_len(&mut slots, 3);
    s.insert(1, 4);
    s.remove(0);
}
assert!(slots == [4, 2, 3, 0, 0]);
```

| Claim | Basis |
|:--|:--|
| Each function gives and leaves the elements that its contract says, for every type, capacity and input | **Proved** |
| What each unused slot holds after a call, and what `into_inner` gives | **Proved** |
| Functions panic only for the reasons that their contracts name, and `try_push` and its like refuse exactly when there is no room | **Proved**. The contracts of `Extend`, `FromIterator` and `From` an array name none |
| Whether a `TinyVec` is in place or on the heap after each call | **Proved**, but not for `Extend` and `FromIterator` |
| After a `SliceVec` is gone, the slice holds its elements and then the unused slots | **Proved** |
| Every call ends, if the methods of the element type do | **Proved**, but not for `Debug`, or for adding from an iterator |
| It does the same as the Rust crate | **Tested**, on 344,400 random calls |
| How much memory a vector on the heap has, and how long a call takes | **No claim.** Only [measured](#benchmarks) |

**Related work.** The siblings [arrayvec-rattle](https://github.com/jiayaoqijia/arrayvec-rattle) and
[smallvec-rattle](https://github.com/jiayaoqijia/smallvec-rattle) prove nearly the same functions for vectors whose
unused slots are empty. Some proofs here come from them. Rattle's own compiler has
[a `SmallVec` with proofs](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/base/src/small_vec.rt)
for elements that are `Copy`. A search of GitHub found no other port of `tinyvec` to Rattle, which doesn't show that
there is none.

## Features

- **Proved for every type and every capacity**, also 0 and above 65535.
- **No `unsafe`**, as in the crate, and here a proof also covers what the crate only checks when it runs.
- **Exact about the unused slots**: contracts say which of them have a default value.
- **Exact about the heap**: contracts say when a `TinyVec` moves there, and when it comes back.
- **The functions of the Rust crate**, without [a few of them](#what-is-missing).

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/tinyvec-rattle.git
cd tinyvec-rattle
bazel build //...
bazel run //example

# Write what the Rust crate does on each call, and replay that with the proved program
mkdir -p tests/vectors
cargo run --release --manifest-path tests/oracle/Cargo.toml > tests/vectors/all.txt
bazel run //tests/vector_test -- $PWD/tests/vectors/all.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs, the example and the tests took about a minute and a half more, on a shared machine with 32 cores.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "tinyvec_rattle")
local_path_override(module_name = "tinyvec_rattle", path = "../tinyvec-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@tinyvec_rattle//tinyvec",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails.

```mermaid
flowchart LR
    src["<b>tinyvec/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>tinyvec/specs</b><br/>what the contracts mean"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>tinyvec/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What a contract sees

| Type | In a contract |
|:--|:--|
| `ArrayVec<T, CAP>` | `items`, the list of its elements, and `spare`, the list of what the unused slots hold |
| `TinyVec<T, CAP>` | `specs.elements it`, and `specs.on_heap it`, which is `true` or `false` |
| `SliceVec<T>` | `items`, `spare`, and `ends`, which is what the slice will hold once the vector is gone |

This is the contract of `ArrayVec::remove`, for example:

```rattle
pub fn remove(&mut self, index: usize) -> T
    ensures value { specs.slice.HasAt self.old.items index result }
    ensures rest { self.new.items ≡ take index self.old.items ++ drop (index + 1) self.old.items }
    ensures spare { specs.Frees T-Default.is_default 1 self.old.spare self.new.spare }
    panics_only_if { length self.old.items ≤ index ⊎ bounds-panic }
```

`Frees` says that one more slot is unused now, that it has a default value, and that the others are as they were.
`bounds-panic` stands for a panic in a method of `T`, such as its `default` or its destructor.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: the ones in [`tinyvec/src`](tinyvec/src), and the definitions in
  [`tinyvec/specs`](tinyvec/specs/Lib.antt).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's
  [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 1,694 | 771 | 1,927 |

There is about one line of proof for each line of code. That is less than for the siblings, since no proof has to follow
which slots are empty. The work on slices is in a few functions in [`runs.rt`](tinyvec/src/runs.rt), which `ArrayVec`
and `SliceVec` share.

## Design

```mermaid
flowchart TB
    tiny["<b>TinyVec</b><br/>an ArrayVec or a Vec"] --> array["<b>ArrayVec</b><br/>an array and a length"]
    tiny --> vec["<b>Vec</b><br/>of Rattle's library"]
    slice["<b>SliceVec</b><br/>a borrowed slice and a length"] --> runs
    array --> runs["<b>runs.rt</b><br/>moving elements within a slice"]
    classDef part fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class tiny,array,vec,slice,runs part
```

A `TinyVec` goes to the heap when the array has no room for what is added or reserved. It stays there when it gets
shorter, and only `shrink_to_fit` brings it back:

```mermaid
stateDiagram-v2
    direction LR
    inline: In place, in an ArrayVec
    heap: On the heap, in a Vec
    [*] --> inline: new, from an array
    [*] --> heap: with_capacity above CAP
    inline --> heap: no room, or move_to_the_heap
    heap --> inline: shrink_to_fit, if they fit
```

## API

| Part | `ArrayVec` | `TinyVec` | `SliceVec` |
|:--|:--|:--|:--|
| Create | `new`, `from_array_len`, `try_from_array_len`, `from_array_empty`, `From` an array, `TryFrom` a slice | `new`, `with_capacity`, `with_initial_len`, `from_array_len`, `try_from_array_len`, `From` an array, a slice or an `ArrayVec` | `from_slice_len`, `try_from_slice_len`, `From` a slice |
| Size | `len`, `is_empty`, `is_full`, `capacity`, `set_len` | `len`, `is_empty`, `capacity`, `is_heap`, `is_inline`, `reserve`, `reserve_exact`, `shrink_to_fit`, `move_to_the_heap`, `move_to_the_heap_and_reserve`, and a `try_` form of each but `shrink_to_fit` | `len`, `is_empty`, `is_full`, `capacity`, `set_len` |
| Add | `push`, `try_push`, `insert`, `try_insert`, `append`, `try_append`, `extend_from_slice`, `resize`, `resize_with`, `fill`, `Extend`, `FromIterator` | `push`, `insert`, `append`, `extend_from_slice`, `resize`, `resize_with`, `Extend`, `FromIterator`, `io::Write` | `push`, `insert`, `append`, `extend_from_slice`, `Extend` |
| Remove | `pop`, `remove`, `swap_remove`, `truncate`, `clear`, `split_off`, `drain`, `retain`, `retain_mut` | The same | `pop`, `remove`, `swap_remove`, `truncate`, `clear`, `split_off`, `retain` |
| Convert | `as_slice`, `as_inner`, `into_inner`, `grab_spare_slice`, `drain_to_vec`, `drain_to_vec_and_reserve`, their `_mut` or `try_` forms, `into_iter` | `as_slice`, `as_mut_slice`, `into_vec`, `into_iter` | `as_slice`, `as_inner`, `grab_spare_slice`, and their `_mut` forms |

All three have `==`, `<`, `Ord`, `Hash`, `Debug` and the methods of slices. `ArrayVec` and `TinyVec` have `Clone`, and
all have `Default`.

### Differences from the Rust crate

The types are `ArrayVec<T, CAP>` and `TinyVec<T, CAP>`, and not `ArrayVec<[T; CAP]>`. These are deliberate:

- **Removed elements always leave a default value**, as the crate's documentation of `ArrayVec` says. The crate skips
  that in `truncate`, `clear` and `drain` for a type without a destructor, such as `u32`, so its `into_inner` shows the
  old numbers. Here `clear` takes [longer](#benchmarks) for that.
- **A sum that is too large is refused.** With one element or more, `try_reserve(usize::MAX)` is an error here, and
  `reserve(usize::MAX)` ends the program, as when there is no memory left. In a release build of the crate the sum
  wraps, and both return as if there were room.
- **An array with more than 65535 slots** has room for 65535 elements, since the length has 16 bits. The crate's
  documentation says so too. Whatever needs more is refused here, or goes to the heap. Some of the crate's functions
  cut the length to 16 bits instead, so that `try_from_array_len(array, 65537)` gives a vector with one element.
- **`drain` takes the range out at once**, and gives an iterator that owns the elements. In the crate they go when the
  iterator is dropped.
- **`SliceVec::split_off` panics** if `at` is past the length, as documented. In a release build of the crate, the new
  vector can get a length near 2^64, and panics when it is used.
- `as_mut_inner` gives a slice and not an array.
- After `SliceVec::retain`, the default values are in front of the other unused slots, and in the crate behind them.

### What is missing

- `splice`, `dedup` and its variants, `into_boxed_slice`, `constructor_for_capacity`, and the macros `array_vec!` and
  `tiny_vec!`.
- For `SliceVec`: `drain`, `fill`, `resize`, `resize_with`, `IntoIterator` by value and `fmt::Write`.
- Raw pointers, `Copy`, formatting other than `Debug`, Serde, Borsh, Arbitrary and the other optional features.
- `==` with a slice or an array. Compare `as_slice()`.

## Use it with an AI model

[`skills/tinyvec-rattle`](skills/tinyvec-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/tinyvec-rattle
/plugin install tinyvec-rattle@tinyvec-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/tinyvec-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Collect at most 16 matches in an ArrayVec, and prove that it never panics.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`tinyvec/src`](tinyvec/src) | The code, with its contracts |
| [`tinyvec/specs`](tinyvec/specs) | The definitions that the contracts use |
| [`tinyvec/proofs`](tinyvec/proofs) | The proofs |
| [`example`](example) | A small program with contracts and their proofs, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that records what the Rust crate does |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays it |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 344,400 random calls, a third of them on each type, with arrays of 0, 1, 4 and 8 slots. After
each call it compares the answer, the elements, what the unused slots hold and whether a `TinyVec` is on the heap with
what the Rust crate 1.13.3 had. It also counts the drops of `Rc`s, and tries sums above `usize::MAX` and an array of
70,000 slots. The [quickstart](#quickstart) has the commands.

The Rust program uses elements with a destructor, since the crate skips some default values for others. It also undoes
one [difference](#differences-from-the-rust-crate), in the order of unused slots after `SliceVec::retain`. Calls that
panic aren't compared.

<details>
<summary><b>Twenty-eight planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

**`ArrayVec`**

- `push` goes on when the array is full
- `try_push` refuses the last slot
- `pop` doesn't shorten the vector
- `insert` puts the value at index 0
- `try_insert` refuses the index at the end
- `remove` takes the index just past the end
- `swap_remove` treats index 0 as the last one
- `truncate` leaves the last removed value in its slot
- `try_from_array_len` takes a length of 65536, which wraps to 0
- `append` compares with the capacity and forgets the elements that are there
- `resize` adds one element too few
- `fill` stops one element early
- `split_off` keeps its old length
- `drain` takes the last elements instead of the range
- `retain`, and in another try `retain_mut`, leaves a gap where an element went
- `next_back` gives an element twice

**`TinyVec`**

- `with_capacity` goes to the heap although the array is large enough
- moving to the heap copies the first element over and over
- `reserve` moves to the heap when the elements just fit
- `shrink_to_fit` leaves a full array's worth on the heap
- `shrink_to_fit` brings back one element more than fits
- `insert` refuses the index at the end
- `drain` takes one element too many

**`SliceVec`**

- `from_slice_len` takes a length past the end of the slice
- `split_off` compares with the slice and not with the length
- `append` doesn't count what it adds
- `append` leaves the other vector as long as it was

No bug above was refused only because a step of the code had another name: each log shows a goal of the contract that
stays open, or a proof that fails over a value.

**Two changes that the build accepts.** In one, `drain_to_vec_and_reserve` adds without a check, so that a request near
2^64 wraps to a small one, and in the other one its `try_` form does. No contract speaks of the room on the heap, as
[SOUNDNESS.md](SOUNDNESS.md) says. A test catches the second. Nothing catches the first: the right answer to such a
request is to end the program, so no test makes it.

</details>

## Benchmarks

Nanoseconds, and the lower the better. `Rust` is `tinyvec` 1.13.3, compiled by rustc 1.97 with LTO and for a processor
with AVX2, which a Rattle program always needs. This is a `TinyVec` of `u32` with an array of 8:

| | 4 elements | Rust | 8 | Rust | 64 | Rust | 1,000 | Rust |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|
| `push` each | **8.5** | 13.2 | **14.2** | 19.1 | **190** | 221 | **2,105** | 2,160 |
| `from` a slice | 20.1 | **16.5** | 21.0 | **11.6** | **24.0** | 27.4 | **79.9** | 98.7 |
| `from` a slice, `into_iter` | 32.6 | **16.8** | 44.3 | **25.5** | 132 | **39.7** | 1,891 | **256** |
| `from` a slice, `drain` | 35.6 | **29.2** | 47.7 | **28.1** | 133 | **51.1** | 1,228 | **476** |
| `remove` the first, `insert` it | 18.4 | **9.3** | 18.2 | **10.8** | **15.8** | 16.5 | 95.1 | **88.4** |

And these have room for 64:

| | 8 elements | Rust | 64 | Rust |
|:--|--:|--:|--:|--:|
| `ArrayVec`: `push` each | 8.8 | **8.7** | **13.6** | 54.6 |
| `extend_from_slice` | 4.4 | **4.2** | 9.1 | **7.1** |
| `extend_from_slice`, `pop` all | **10.2** | 14.2 | **36.3** | 101 |
| `extend_from_slice`, `retain` | 18.1 | **16.9** | 101 | **67.5** |
| `remove` the first, `insert` it | **13.4** | 14.3 | **21.8** | 26.4 |
| `clear` | 6.1 | **1.8** | 6.1 | **1.8** |
| `SliceVec`: `push` each, and `retain` | **29.8** | 38.6 | 191 | **135** |

These are the best of three runs on a shared cloud machine (Intel Xeon at 2.2 GHz, with other work on about a third of
its processors), so small differences mean little. The Rust crate is faster at moving elements out one at a time, with
`into_iter` up to seven times and with `drain` up to three times. There the compiler doesn't find a fast loop for this
crate. For a long vector, call `into_vec()` first. `clear` is slower here because it
[writes default values](#differences-from-the-rust-crate), which the crate skips for `u32`.

`bazel run //bench` and `RUSTFLAGS="-C target-feature=+avx2" cargo run --release` in `bench/rust` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit.

### Which of the vectors should I take?

An `ArrayVec` if there is a limit and you want to know when it is reached. A `TinyVec` if most lists are short but some
aren't. A `SliceVec` if the memory belongs to somebody else. If the element type has no cheap default value, take
[arrayvec-rattle](https://github.com/jiayaoqijia/arrayvec-rattle) or
[smallvec-rattle](https://github.com/jiayaoqijia/smallvec-rattle), whose unused slots are empty.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use it there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //tinyvec:tinyvec.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/tinyvec-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

tinyvec-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface follows [`tinyvec`](https://github.com/Lokathor/tinyvec), copyright (c) 2019 Daniel "Lokathor" Gee, which
is under the [Zlib](licenses/tinyvec/LICENSE-ZLIB.md), [Apache-2.0](licenses/tinyvec/LICENSE-APACHE.md) or
[MIT](licenses/tinyvec/LICENSE-MIT.md) license. Lemmas, proofs and tests come from
[arrayvec-rattle](https://github.com/jiayaoqijia/arrayvec-rattle/tree/ce173fe52c024ae70027b28c1ee3b5da9a064dd6) and
[smallvec-rattle](https://github.com/jiayaoqijia/smallvec-rattle/tree/e98caa3e374ebb8bd132dcb5a2162407c1f32510), and a
few lemmas from Rattle's own library, copyright 2026 Anthropic PBC, under [Apache-2.0](licenses/rattle/LICENSE). The
authors of the crate and of Rattle have no part in this port.

[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
