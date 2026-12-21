---
name: tinyvec-rattle
description: "Use tinyvec-rattle, proved vectors for Rattle without unsafe code: `ArrayVec<T, CAP>` in an array, `TinyVec<T, CAP>` that moves to the heap when it grows, and `SliceVec` in a borrowed slice. Use when Rattle code (.rt files) needs a vector with a fixed capacity, many short lists without allocations, or a vector over memory that belongs to the caller, when porting Rust code that uses the `tinyvec` crate, or when a proof has to say what such a vector or its unused slots hold."
license: GPL-3.0-only
---

# tinyvec-rattle

Three vectors with proved contracts. An unused slot always holds a value, so the element type needs `Default` for most
functions.

| Type | Elements are | If there is no room |
|:--|:--|:--|
| `ArrayVec<T, CAP>` | In an array | `push` panics, `try_push` gives the value back |
| `TinyVec<T, CAP>` | In an array, or on the heap | It moves to the heap |
| `SliceVec<T>` | In a slice that it borrows | `push` panics |

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `tinyvec-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/tinyvec-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "tinyvec_rattle")
   local_path_override(module_name = "tinyvec_rattle", path = "../tinyvec-rattle")
   ```

3. Add `"@tinyvec_rattle//tinyvec"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use tinyvec::{ArrayVec, SliceVec, TinyVec};

let mut v: TinyVec<u32, 4> = TinyVec::from([1, 2, 3, 4]);   // not TinyVec<[u32; 4]>
v.push(5);                                                  // now v.is_heap()
v.truncate(2);
v.shrink_to_fit();                                          // back in place

let mut a: ArrayVec<u32, 4> = ArrayVec::new();
if let Some(refused) = a.try_push(7) { }                    // None means that it went in
let slots: [u32; 4] = a.into_inner();                       // [7, 0, 0, 0]
```

They have the methods of `Vec` that the Rust crate has, such as `pop`, `insert`, `remove`, `swap_remove`, `truncate`,
`drain`, `retain`, `split_off`, `append`, `resize` and `extend_from_slice`, and each is a slice wherever one is wanted.

- **`drain` takes the range out at once**, and not when its iterator is dropped. `SliceVec` has no `drain`, `fill` or
  `resize`.
- **An `ArrayVec` never has room for more than 65535 elements**, however large the array is.
- **`try_push`, `try_insert` and `try_append` give `None` if all went well**, and give back what didn't fit.
- **Compare `as_slice()`** with an array or a slice. `==` takes only the same type.
- **Missing**: `splice`, `dedup`, `into_boxed_slice`, the macros `array_vec!` and `tiny_vec!`, Serde.

Choose `CAP` so that most lists fit. A large one makes `new` and each move of the value slower, since all slots have a
value. To go through a long `TinyVec` by value, call `into_vec()` first.

## Prove with it

`Rattle.tinyvec.specs` has the words:

| In a contract | Means |
|:--|:--|
| `a.items`, `a.spare` | The elements of an `ArrayVec`, and what its unused slots hold |
| `specs.all_slots a` | Both, which is what `into_inner` gives |
| `specs.room cap` | `min cap 65535`, the capacity |
| `specs.elements v`, `specs.on_heap v` | The elements of a `TinyVec`, and whether it is on the heap |
| `specs.outgrown cap n v` | Whether it is on the heap after a call that needs room for `n` elements |
| `s.items`, `s.spare`, `s.ends` | A `SliceVec`, and what its slice holds once it is gone |
| `specs.Frees is_default n old new` | `new` is `n` default values in front of `old` |

`push` gives `self.new.items ≡ self.old.items ++ [ value ]`, and for a `TinyVec` the same with `elements`. To show that
an `ArrayVec` doesn't panic, prove `length a.items < CAP` before each `push`, or use `try_push`.

```rattle
ghost { from Rattle.tinyvec.specs use elements, on_heap };

pub fn below(items: &[u32], limit: u32) -> TinyVec<u32, 8>
    ensures { elements result ≡ specs.below limit items.now }
{
    let mut kept = TinyVec::new();
    for &x in items {
        if x < limit { kept.push(x); }
    }
    kept
}
```

The loop's invariant, in `proofs/Invariants.antt`, says that what was kept and what will be kept make the answer:

```antt
abbrev pub below {𝓁} : below-given {𝓁, _}
below = record {
  loop-x = λ now. elements now.kept ++ expected now.limit now.x-iterator ≡ expected now.limit now.items.now;
}
```

`append-nil` and `append_assoc` in the rule set `default_tactic` then prove the rest. The example has all of its files.
No contract says how large the capacity is after `reserve`, only that the elements fit.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
