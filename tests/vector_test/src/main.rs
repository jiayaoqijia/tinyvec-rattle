// Copyright 2026 The tinyvec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Replays the runs of calls in the files named on the command line, which tests/oracle wrote. It compares
// what each call gives and leaves with what the Rust crate's vectors gave and had.

use tinyvec::{ArrayVec, SliceVec, TinyVec};
use std::rc::Rc;

struct Call<'a> {
    name: &'a [u8],
    a: usize,
    b: usize,
    items: Vec<u32>,
    answer: Vec<u32>,
    heap: bool,
    left: Vec<u32>,
    spare: Vec<u32>,
}

fn number(shown: &[u8]) -> usize {
    let mut n = 0;
    for &c in shown {
        n = n * 10 + (c - b'0') as usize;
    }
    n
}

fn numbers(shown: &[u8]) -> Vec<u32> {
    let mut all: Vec<u32> = Vec::new();
    if shown == b"-" {
        return all;
    }
    let mut start = 0;
    let mut i = 0;
    while i <= shown.len() {
        if i == shown.len() || shown[i] == b',' {
            all.push(number(&shown[start..i]) as u32);
            start = i + 1;
        }
        i += 1;
    }
    all
}

// The words of a line.
fn words(line: &[u8]) -> Vec<&[u8]> {
    let mut all: Vec<&[u8]> = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i <= line.len() {
        if i == line.len() || line[i] == b' ' {
            all.push(&line[start..i]);
            start = i + 1;
        }
        i += 1;
    }
    all
}

fn call_of<'a>(line: &'a [u8]) -> Call<'a> {
    let w = words(line);
    Call {
        name: w[0],
        a: number(w[1]),
        b: number(w[2]),
        items: numbers(w[3]),
        answer: numbers(w[5]),
        heap: w[6] == b"1",
        left: numbers(w[7]),
        spare: numbers(w[8]),
    }
}

fn array<const N: usize>() -> [u32; N] {
    let mut made = [0; N];
    for i in 0..N {
        made[i] = 10 + i as u32;
    }
    made
}

fn on_array<const N: usize>(v: &mut ArrayVec<u32, N>, call: &Call) -> Vec<u32> {
    let mut answer: Vec<u32> = Vec::new();
    let (name, a, b) = (call.name, call.a, call.b);
    if name == b"new_array" {
        *v = ArrayVec::new();
    } else if name == b"push" {
        v.push(a as u32);
    } else if name == b"try_push" {
        if let Some(x) = v.try_push(a as u32) {
            answer.push(x);
        }
    } else if name == b"pop" {
        if let Some(x) = v.pop() {
            answer.push(x);
        }
    } else if name == b"insert" {
        v.insert(a, b as u32);
    } else if name == b"try_insert" {
        if let Some(x) = v.try_insert(a, b as u32) {
            answer.push(x);
        }
    } else if name == b"remove" {
        answer.push(v.remove(a));
    } else if name == b"swap_remove" {
        answer.push(v.swap_remove(a));
    } else if name == b"truncate" {
        v.truncate(a);
    } else if name == b"extend_from_slice" {
        v.extend_from_slice(&call.items);
    } else if name == b"resize" {
        v.resize(a, b as u32);
    } else if name == b"retain" {
        v.retain(|x: &u32| *x as usize != a);
    } else if name == b"retain_mut" {
        v.retain_mut(|x: &mut u32| {
            *x += 1;
            *x as usize != a
        });
    } else if name == b"try_append" {
        let mut other: ArrayVec<u32, N> = ArrayVec::new();
        other.extend(call.items.clone());
        if v.try_append(&mut other).is_some() {
            answer.push(1);
            assert!(other.len() == call.items.len());
        } else {
            assert!(other.is_empty());
        }
    } else if name == b"drain" {
        for x in v.drain(a..b) {
            answer.push(x);
        }
    } else if name == b"split_off" {
        for x in v.split_off(a) {
            answer.push(x);
        }
    } else if name == b"fill" {
        let mut left = v.fill(call.items.clone());
        while let Some(x) = left.next() {
            answer.push(x);
        }
    } else if name == b"set_len" {
        v.set_len(a);
    } else if name == b"try_from_array_len" {
        match ArrayVec::try_from_array_len(array::<N>(), a) {
            Ok(made) => *v = made,
            Err(same) => {
                for x in same {
                    answer.push(x);
                }
            }
        }
    } else if name == b"into_inner" {
        for x in v.clone().into_inner() {
            answer.push(x);
        }
    } else {
        panic!("no such call");
    }
    answer
}

fn on_tiny<const N: usize>(v: &mut TinyVec<u32, N>, call: &Call) -> Vec<u32> {
    let mut answer: Vec<u32> = Vec::new();
    let (name, a, b) = (call.name, call.a, call.b);
    if name == b"new_tiny" {
        *v = TinyVec::new();
    } else if name == b"push" {
        v.push(a as u32);
    } else if name == b"pop" {
        if let Some(x) = v.pop() {
            answer.push(x);
        }
    } else if name == b"insert" {
        v.insert(a, b as u32);
    } else if name == b"remove" {
        answer.push(v.remove(a));
    } else if name == b"swap_remove" {
        answer.push(v.swap_remove(a));
    } else if name == b"truncate" {
        v.truncate(a);
    } else if name == b"extend_from_slice" {
        v.extend_from_slice(&call.items);
    } else if name == b"resize" {
        v.resize(a, b as u32);
    } else if name == b"retain" {
        v.retain(|x: &u32| *x as usize != a);
    } else if name == b"retain_mut" {
        v.retain_mut(|x: &mut u32| {
            *x += 1;
            *x as usize != a
        });
    } else if name == b"reserve" {
        v.reserve(a);
        assert!(v.capacity() >= v.len() + a);
    } else if name == b"try_reserve_exact" {
        assert!(v.try_reserve_exact(a).is_ok());
        assert!(v.capacity() >= v.len() + a);
    } else if name == b"shrink_to_fit" {
        v.shrink_to_fit();
    } else if name == b"append" {
        let mut other: TinyVec<u32, N> = TinyVec::from(call.items.as_slice());
        v.append(&mut other);
        assert!(other.is_empty());
    } else if name == b"drain" {
        for x in v.drain(a..b) {
            answer.push(x);
        }
    } else if name == b"split_off" {
        let rest = v.split_off(a);
        assert!(rest.is_heap() == (b == 1));
        for x in rest {
            answer.push(x);
        }
    } else if name == b"into_iter_rev" {
        let mut left = v.clone().into_iter();
        while let Some(x) = left.next_back() {
            answer.push(x);
        }
    } else if name == b"into_vec" {
        answer = v.clone().into_vec();
    } else if name == b"from_slice" {
        *v = TinyVec::from(call.items.as_slice());
    } else if name == b"with_initial_len" {
        *v = TinyVec::with_initial_len(a);
    } else if name == b"with_capacity" {
        *v = TinyVec::with_capacity(a);
        assert!(v.capacity() >= a);
    } else {
        panic!("no such call");
    }
    answer
}

// Each call makes a new vector in the same slice, as in tests/oracle. It gives the length too.
fn on_slice<const N: usize>(slots: &mut [u32; N], len: usize, call: &Call) -> (Vec<u32>, usize) {
    let mut answer: Vec<u32> = Vec::new();
    let (name, a, b) = (call.name, call.a, call.b);
    if name == b"new_slice" {
        *slots = array();
        return (answer, 0);
    }
    let mut v = SliceVec::from_slice_len(slots, len);
    if name == b"push" {
        v.push(a as u32);
    } else if name == b"pop" {
        if let Some(x) = v.pop() {
            answer.push(x);
        }
    } else if name == b"insert" {
        v.insert(a, b as u32);
    } else if name == b"remove" {
        answer.push(v.remove(a));
    } else if name == b"swap_remove" {
        answer.push(v.swap_remove(a));
    } else if name == b"truncate" {
        v.truncate(a);
    } else if name == b"extend_from_slice" {
        v.extend_from_slice(&call.items);
    } else if name == b"retain" {
        v.retain(|x: &u32| *x as usize != a);
    } else if name == b"append" {
        let mut others = call.items.clone();
        let mut other = SliceVec::from(others.as_mut_slice());
        v.append(&mut other);
        assert!(other.is_empty());
    } else if name == b"set_len" {
        v.set_len(a);
    } else if name == b"split_off" {
        let rest = v.split_off(a);
        assert!(v.is_full() && rest.capacity() == b);
        for x in &rest {
            answer.push(*x);
        }
    } else {
        panic!("no such call");
    }
    let left = v.len();
    (answer, left)
}

struct Vectors<const N: usize> {
    array: ArrayVec<u32, N>,
    tiny: TinyVec<u32, N>,
    slots: [u32; N],
    len: usize,
}

fn vectors<const N: usize>() -> Vectors<N> {
    Vectors { array: ArrayVec::new(), tiny: TinyVec::new(), slots: [0; N], len: 0 }
}

fn passes<const N: usize>(all: &mut Vectors<N>, kind: u8, call: &Call) -> bool {
    if kind == b'a' {
        let v = &mut all.array;
        let answer = on_array(v, call);
        return answer == call.answer
            && v.as_slice() == call.left.as_slice()
            && v.grab_spare_slice() == call.spare.as_slice()
            && v.len() == call.left.len()
            && v.capacity() == N;
    }
    if kind == b's' {
        let (answer, len) = on_slice(&mut all.slots, all.len, call);
        all.len = len;
        return answer == call.answer
            && &all.slots[..len] == call.left.as_slice()
            && &all.slots[len..] == call.spare.as_slice();
    }
    let v = &mut all.tiny;
    let answer = on_tiny(v, call);
    let mut seen: Vec<u32> = Vec::new();
    for x in &*v {
        seen.push(*x);
    }
    answer == call.answer
        && v.as_slice() == call.left.as_slice()
        && seen == call.left
        && v.len() == call.left.len()
        && v.is_heap() == call.heap
        && v.capacity() >= v.len()
        && (v.is_heap() || v.capacity() == N)
}

fn replay(data: &[u8]) -> (usize, usize) {
    let mut v0 = vectors::<0>();
    let mut v1 = vectors::<1>();
    let mut v4 = vectors::<4>();
    let mut v8 = vectors::<8>();
    let (mut size, mut kind, mut passed, mut failed) = (0, b'a', 0, 0);
    let mut start = 0;
    let mut i = 0;
    while i < data.len() {
        if data[i] == b'\n' {
            let line = &data[start..i];
            let call = call_of(line);
            if call.name.starts_with(b"new_") {
                size = call.a;
                kind = call.name[4];
            }
            let ok = match size {
                0 => passes(&mut v0, kind, &call),
                1 => passes(&mut v1, kind, &call),
                4 => passes(&mut v4, kind, &call),
                _ => passes(&mut v8, kind, &call),
            };
            if ok {
                passed += 1;
            } else {
                failed += 1;
                if failed <= 10 {
                    println!("failed: {}", String::from_utf8_lossy(line));
                }
            }
            start = i + 1;
        }
        i += 1;
    }
    (passed, failed)
}

// Counts the clones of an `Rc` that are alive, so a value that is dropped twice or never shows. An unused slot holds
// `None`.
fn counts<const N: usize>() {
    let one = Rc::new(7u32);
    {
        let mut v: TinyVec<Option<Rc<u32>>, N> = TinyVec::new();
        for _ in 0..10 {
            v.push(Some(one.clone()));
        }
        assert!(Rc::strong_count(&one) == 11);
        v.truncate(8);
        assert!(Rc::strong_count(&one) == 9);
        drop(v.remove(2));
        drop(v.swap_remove(0));
        assert!(Rc::strong_count(&one) == 7);
        v.insert(3, Some(one.clone()));
        let copy = v.clone();
        assert!(Rc::strong_count(&one) == 15);
        drop(copy);
        assert!(Rc::strong_count(&one) == 8);

        let mut left = v.drain(1..6);
        assert!(v.len() == 2);
        drop(left.next());
        drop(left.next_back());
        assert!(Rc::strong_count(&one) == 6);
        drop(left);
        assert!(Rc::strong_count(&one) == 3);

        v.resize(5, Some(one.clone()));
        v.shrink_to_fit();
        assert!(Rc::strong_count(&one) == 6);
        let mut index = 0;
        v.retain(|_: &Option<Rc<u32>>| {
            index += 1;
            index % 2 == 0
        });
        assert!(v.len() == 2);
        assert!(Rc::strong_count(&one) == 3);
        let mut all = v.into_iter();
        assert!(all.next().is_some());
        assert!(all.next().is_some() && all.next().is_none());
    }
    assert!(Rc::strong_count(&one) == 1);
}

fn literals() {
    // The example in README.md.
    let mut v: TinyVec<u32, 4> = TinyVec::from([1, 2, 3, 4]);
    assert!(v.is_inline());
    v.push(5);
    assert!(v.is_heap() && v.as_slice() == &[1, 2, 3, 4, 5]);
    v.truncate(2);
    v.shrink_to_fit();
    assert!(v.is_inline() && v.as_slice() == &[1, 2]);

    let mut a: ArrayVec<u32, 4> = ArrayVec::new();
    a.extend([7, 8, 9]);
    assert!(a.pop() == Some(9));
    assert!(a.into_inner() == [7, 8, 0, 0]);

    let mut slots = [1, 2, 3, 0, 0];
    {
        let mut s = SliceVec::from_slice_len(&mut slots, 3);
        s.insert(1, 4);
        assert!(s.remove(0) == 1);
    }
    assert!(slots == [4, 2, 3, 0, 0]);

    let b: TinyVec<u32, 2> = [1, 2, 3].iter().copied().collect();
    let c: TinyVec<u32, 2> = [1, 2, 4].iter().copied().collect();
    assert!(b < c && b != c && b == b.clone() && b[1] == 2);

    // A request past the largest number is refused. The Rust crate adds without a check here.
    let mut d: TinyVec<u32, 4> = TinyVec::from([1, 2, 3, 4]);
    assert!(d.try_reserve(usize::MAX).is_err());
    assert!(d.is_inline() && d.as_slice() == &[1, 2, 3, 4]);

    // The crate counts an array's elements with 16 bits.
    let mut e: ArrayVec<u8, 70000> = ArrayVec::new();
    assert!(e.capacity() == 65535);
    e.resize(65535, 1);
    assert!(e.try_push(2) == Some(2) && e.len() == 65535);
}

fn main() {
    counts::<0>();
    counts::<1>();
    counts::<4>();
    counts::<6>();
    counts::<16>();
    literals();

    let (mut passed, mut failed) = (0, 0);
    for path in std::env::args().skip(1) {
        let data = std::fs::read(&path).unwrap();
        let (p, f) = replay(&data);
        passed += p;
        failed += f;
    }
    println!("vector_test: {passed} passed, {failed} failed");
    if failed > 0 {
        std::process::exit(1);
    }
}
