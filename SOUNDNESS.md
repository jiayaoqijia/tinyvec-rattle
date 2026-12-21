# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

All of this holds for every type of element, every capacity and every sequence of calls.

**Each function gives and leaves the elements that its contract says.** The contracts are in
[`tinyvec/src`](tinyvec/src), and use the words of Rattle's own `Vec`.

**What the unused slots hold.** After a call that removes elements, as many more slots have a default value, and the
others are as they were. `into_inner` gives the elements and then the unused slots. `set_len` can still make any slot an
element or the other way round, as in the Rust crate.

**When a `TinyVec` is on the heap.** Each contract says it exactly, before and after the call, except those of `Extend`
and `FromIterator`.

**What a borrowed slice holds after its `SliceVec`.** The elements, and then the unused slots.

**Every call ends, and panics only where the contract says so.** The other way round, a function that returns had room
and an index inside, and the contracts say that too. So it panics exactly in the other cases, or if a method of your own
type does. The proof assumes that the methods of your own type end. `Debug`, and adding from an iterator that may not
end, are left out of that. The contracts of `Extend`, `FromIterator` and `From` an array don't say when they panic: that
is if there is no room. Running out of memory or stack isn't a panic, and ends the program.

**Elements that go are dropped.** `truncate` and `clear` have this in their contracts.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code, and the library forbids `unsafe`. None sets `proved = False`, lists
  modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Has a vector on the heap room for what `reserve` or `with_capacity` was asked for? | The contract of Rattle's `Vec` doesn't say it, so none here does. The tests check it |
| Does it do the same as the Rust crate? | 344,400 random calls give the same answers and leave the same elements and slots. The contracts say nothing of the crate, and [some differences](README.md#differences-from-the-rust-crate) are deliberate |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| How much memory does it use? | Nothing |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check was of a fresh clone, but with Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
