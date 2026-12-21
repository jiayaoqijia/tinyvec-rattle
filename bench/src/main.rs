// Copyright 2026 The tinyvec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

type Array = tinyvec::ArrayVec<u32, 64>;
type Tiny = tinyvec::TinyVec<u32, 8>;

fn main() {
    times::all();
}
