# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `tinyvec`

Copyright (c) 2019 Daniel "Lokathor" Gee, under the [Zlib](licenses/tinyvec/LICENSE-ZLIB.md),
[Apache-2.0](licenses/tinyvec/LICENSE-APACHE.md) or [MIT](licenses/tinyvec/LICENSE-MIT.md) license, as you choose.

`tinyvec/src` follows the interface of version 1.13.3: the names, the signatures and what each function does
according to the documentation. Most panic messages are the crate's. The code inside is new.

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## arrayvec-rattle and smallvec-rattle

Both are under the same license as this repository, and by the same author.

| Files | Come from |
|:--|:--|
| Lemmas in `tinyvec/proofs/Ranges.antt`, the loops over iterators in `Growing.antt`, `Moving.antt` and `Slices.antt`, `Impls.antt`, `tests/vector_test`, `bench/src/times.rs`, `example` | [smallvec-rattle](https://github.com/jiayaoqijia/smallvec-rattle/tree/e98caa3e374ebb8bd132dcb5a2162407c1f32510) at commit `e98caa3e374ebb8bd132dcb5a2162407c1f32510`, changed |
| How `Extend` and `FromIterator` may panic, and the wording of several contracts | [arrayvec-rattle](https://github.com/jiayaoqijia/arrayvec-rattle/tree/ce173fe52c024ae70027b28c1ee3b5da9a064dd6) at commit `ce173fe52c024ae70027b28c1ee3b5da9a064dd6` |

## Rattle's library

Copyright 2026 Anthropic PBC, under [Apache-2.0](licenses/rattle/LICENSE).

| Files | Come from |
|:--|:--|
| The first lemmas in `tinyvec/proofs/Filling.antt` | The proof of `VecDeque::resize`, with other names. A comment marks them |

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
