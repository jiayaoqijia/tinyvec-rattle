// Copyright 2026 The tinyvec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times a `TinyVec` with room for eight numbers in place, an `ArrayVec` with 64 slots and a `SliceVec`. This file also
// compiles against the Rust crate `tinyvec`, with which it compares: see README.md.

use crate::Array;
use crate::Tiny;
use std::hint::black_box;
use std::time::Instant;
use tinyvec::SliceVec;

fn report(kind: &str, name: &str, size: usize, rounds: usize, start: Instant) {
    let nanos = start.elapsed().as_nanos() as u64;
    let tenths = nanos * 10 / rounds as u64;
    println!("{:<9} {:<26} {:>5} elements {:>7}.{} ns", kind, name, size, tenths / 10, tenths % 10);
}

fn numbers(size: usize) -> Vec<u32> {
    let mut items: Vec<u32> = Vec::new();
    for i in 0..size {
        items.push((i * 7 % 13) as u32);
    }
    items
}

fn tiny(size: usize) {
    let items = numbers(size);
    let rounds = 100000000 / (size + 20);
    // Rattle checks a `+` here and a Rust release build doesn't, so the loops add without a check.
    let mut sum: usize = 0;

    let start = Instant::now();
    for _ in 0..rounds {
        let mut v: Tiny = Tiny::new();
        for &x in black_box(&items) {
            v.push(x);
        }
        sum += black_box(&v).len();
    }
    report("TinyVec", "push each", size, rounds, start);

    let start = Instant::now();
    for _ in 0..rounds {
        let v: Tiny = Tiny::from(black_box(&items).as_slice());
        sum += black_box(&v).len();
    }
    report("TinyVec", "from a slice", size, rounds, start);

    let start = Instant::now();
    for _ in 0..rounds {
        let v: Tiny = Tiny::from(black_box(&items).as_slice());
        for x in v {
            sum = sum.wrapping_add(x as usize);
        }
    }
    report("TinyVec", "from a slice, into_iter", size, rounds, start);

    let mut v: Tiny = Tiny::from(items.as_slice());
    let start = Instant::now();
    for _ in 0..rounds {
        let x = v.remove(black_box(0));
        v.insert(black_box(size / 2), x);
    }
    sum += v.len();
    report("TinyVec", "remove, insert", size, rounds, start);

    let start = Instant::now();
    for _ in 0..rounds {
        let mut v: Tiny = Tiny::from(black_box(&items).as_slice());
        for x in v.drain(1..size / 2) {
            sum = sum.wrapping_add(x as usize);
        }
        sum += black_box(&v).len();
    }
    report("TinyVec", "from a slice, drain", size, rounds, start);
    black_box(sum);
}

fn array(size: usize) {
    let items = numbers(size);
    let rounds = 100000000 / (size + 20);
    let mut sum: usize = 0;
    let mut v: Array = Array::new();

    let start = Instant::now();
    for _ in 0..rounds {
        v.set_len(0);
        for &x in black_box(&items) {
            v.push(x);
        }
        sum += black_box(&v).len();
    }
    report("ArrayVec", "push each", size, rounds, start);

    let start = Instant::now();
    for _ in 0..rounds {
        v.set_len(0);
        v.extend_from_slice(black_box(&items));
        sum += black_box(&v).len();
    }
    report("ArrayVec", "extend_from_slice", size, rounds, start);

    let start = Instant::now();
    for _ in 0..rounds {
        v.set_len(black_box(size));
        v.clear();
        sum += black_box(&v).len();
    }
    report("ArrayVec", "clear", size, rounds, start);

    let start = Instant::now();
    for _ in 0..rounds {
        v.set_len(0);
        v.extend_from_slice(black_box(&items));
        while let Some(x) = v.pop() {
            sum = sum.wrapping_add(x as usize);
        }
    }
    report("ArrayVec", "extend_from_slice, pop all", size, rounds, start);

    v.set_len(0);
    v.extend_from_slice(&items);
    let start = Instant::now();
    for _ in 0..rounds {
        let x = v.remove(black_box(0));
        v.insert(black_box(size / 2), x);
    }
    sum += v.len();
    report("ArrayVec", "remove, insert", size, rounds, start);

    let start = Instant::now();
    for _ in 0..rounds {
        v.set_len(0);
        v.extend_from_slice(black_box(&items));
        v.retain(|x: &u32| *x % 2 == 0);
        sum += black_box(&v).len();
    }
    report("ArrayVec", "extend_from_slice, retain", size, rounds, start);

    let mut slots = [0u32; 64];
    let start = Instant::now();
    for _ in 0..rounds {
        let mut v = SliceVec::from_slice_len(&mut slots, 0);
        for &x in black_box(&items) {
            v.push(x);
        }
        v.retain(|x: &u32| *x % 2 == 0);
        sum += black_box(&v).len();
    }
    report("SliceVec", "push each, retain", size, rounds, start);
    black_box(sum);
}

pub fn all() {
    for size in [4, 8, 64, 1000] {
        tiny(size);
    }
    for size in [8, 64] {
        array(size);
    }
}
