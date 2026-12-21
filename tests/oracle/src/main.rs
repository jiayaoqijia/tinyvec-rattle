// Copyright 2026 The tinyvec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes random runs of calls on the vectors of the Rust crate, with what they have after each call.
//
// A line is `CALL A B ITEMS = ANSWER HEAP CONTENTS SPARE`. Lists are numbers with commas between them, and `-` is an
// empty list or no answer. `new_KIND N` starts a run with an empty vector whose array has N slots, where KIND is
// `array`, `tiny` or `slice`, and N is 0, 1, 4 or 8. SPARE is what the unused slots hold, for `array` and `slice`.
//
// The elements have a destructor. For others, the crate skips the default value in a slot that `truncate` or a drain
// leaves, although its documentation says that there is one.
//
// After `SliceVec::retain`, the crate has the default values behind the other unused slots, and this library has them
// in front. The documentation says nothing of it, so this program turns them round.

use std::fmt::Write;
use tinyvec::{ArrayVec, SliceVec, TinyVec};

#[derive(Clone, Default, Debug, PartialEq)]
struct Item(u32);

impl Drop for Item {
    fn drop(&mut self) {}
}

struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % limit as u64) as usize
    }

    // Few different values, so that some are equal, and none is the default.
    fn item(&mut self) -> usize {
        1 + self.below(6)
    }

    fn items(&mut self, most: usize) -> Vec<Item> {
        let count = self.below(most + 1);
        (0..count).map(|_| Item(self.item() as u32)).collect()
    }
}

fn shown(items: &[Item]) -> String {
    if items.is_empty() {
        return "-".to_string();
    }
    let words: Vec<String> = items.iter().map(|x| x.0.to_string()).collect();
    words.join(",")
}

#[derive(Default)]
struct Call {
    name: &'static str,
    a: usize,
    b: usize,
    items: Vec<Item>,
    answer: Vec<Item>,
}

fn write(out: &mut String, call: &Call, heap: bool, left: &[Item], spare: &[Item]) {
    let Call { name, a, b, items, answer } = call;
    let (items, answer) = (shown(items), shown(answer));
    writeln!(out, "{name} {a} {b} {items} = {answer} {} {} {}", heap as u8, shown(left), shown(spare)).unwrap();
}

fn array<const N: usize>() -> [Item; N] {
    std::array::from_fn(|i| Item(10 + i as u32))
}

fn run_array<const N: usize>(random: &mut Random, calls: usize, out: &mut String) {
    let mut v: ArrayVec<[Item; N]> = ArrayVec::new();
    let start = Call { name: "new_array", a: N, ..Default::default() };
    write(out, &start, false, &v, v.grab_spare_slice());
    for _ in 0..calls {
        let (len, room) = (v.len(), N - v.len());
        let mut c = Call::default();
        c.name = match random.below(24) {
            0..=3 if room > 0 => {
                c.a = random.item();
                v.push(Item(c.a as u32));
                "push"
            }
            4 | 5 => {
                c.a = random.item();
                c.answer.extend(v.try_push(Item(c.a as u32)));
                "try_push"
            }
            6 => {
                c.answer.extend(v.pop());
                "pop"
            }
            7 if room > 0 => {
                (c.a, c.b) = (random.below(len + 1), random.item());
                v.insert(c.a, Item(c.b as u32));
                "insert"
            }
            8 => {
                (c.a, c.b) = (random.below(len + 1), random.item());
                c.answer.extend(v.try_insert(c.a, Item(c.b as u32)));
                "try_insert"
            }
            9 if len > 0 => {
                c.a = random.below(len);
                c.answer.push(v.remove(c.a));
                "remove"
            }
            10 if len > 0 => {
                c.a = random.below(len);
                c.answer.push(v.swap_remove(c.a));
                "swap_remove"
            }
            11 => {
                c.a = random.below(len + 3);
                v.truncate(c.a);
                "truncate"
            }
            12 => {
                c.items = random.items(room);
                v.extend_from_slice(&c.items);
                "extend_from_slice"
            }
            13 => {
                (c.a, c.b) = (random.below(N + 1), random.item());
                v.resize(c.a, Item(c.b as u32));
                "resize"
            }
            14 => {
                c.a = random.item();
                v.retain(|x| x.0 as usize != c.a);
                "retain"
            }
            15 => {
                c.a = random.item();
                v.retain_mut(|x| {
                    x.0 += 1;
                    x.0 as usize != c.a
                });
                "retain_mut"
            }
            16 | 17 => {
                c.items = random.items(N);
                let mut other: ArrayVec<[Item; N]> = c.items.iter().cloned().collect();
                if v.try_append(&mut other).is_some() {
                    c.answer.push(Item(1));
                    assert!(other.len() == c.items.len());
                } else {
                    assert!(other.is_empty());
                }
                "try_append"
            }
            18 => {
                c.a = random.below(len + 1);
                c.b = c.a + random.below(len - c.a + 1);
                c.answer.extend(v.drain(c.a..c.b));
                "drain"
            }
            19 => {
                c.a = random.below(len + 1);
                c.answer.extend(v.split_off(c.a));
                "split_off"
            }
            20 => {
                c.items = random.items(6);
                c.answer.extend(v.fill(c.items.iter().cloned()));
                "fill"
            }
            21 => {
                c.a = random.below(N + 1);
                v.set_len(c.a);
                "set_len"
            }
            22 => {
                c.a = random.below(N + 2);
                match ArrayVec::try_from_array_len(array::<N>(), c.a) {
                    Ok(made) => v = made,
                    Err(same) => c.answer.extend(same),
                }
                "try_from_array_len"
            }
            _ => {
                c.answer.extend(v.clone().into_inner());
                "into_inner"
            }
        };
        write(out, &c, false, &v, v.grab_spare_slice());
    }
}

fn run_tiny<const N: usize>(random: &mut Random, calls: usize, out: &mut String) {
    let mut v: TinyVec<[Item; N]> = TinyVec::new();
    write(out, &Call { name: "new_tiny", a: N, ..Default::default() }, false, &v, &[]);
    for _ in 0..calls {
        let len = v.len();
        let mut c = Call::default();
        c.name = match random.below(28) {
            0..=4 => {
                c.a = random.item();
                v.push(Item(c.a as u32));
                "push"
            }
            5 => {
                c.answer.extend(v.pop());
                "pop"
            }
            6 | 7 => {
                (c.a, c.b) = (random.below(len + 1), random.item());
                v.insert(c.a, Item(c.b as u32));
                "insert"
            }
            8 if len > 0 => {
                c.a = random.below(len);
                c.answer.push(v.remove(c.a));
                "remove"
            }
            9 if len > 0 => {
                c.a = random.below(len);
                c.answer.push(v.swap_remove(c.a));
                "swap_remove"
            }
            10 => {
                c.a = random.below(len + 3);
                v.truncate(c.a);
                "truncate"
            }
            11 => {
                c.items = random.items(5);
                v.extend_from_slice(&c.items);
                "extend_from_slice"
            }
            12 | 13 => {
                (c.a, c.b) = (random.below(12), random.item());
                v.resize(c.a, Item(c.b as u32));
                "resize"
            }
            14 => {
                c.a = random.item();
                v.retain(|x| x.0 as usize != c.a);
                "retain"
            }
            15 => {
                c.a = random.item();
                v.retain_mut(|x| {
                    x.0 += 1;
                    x.0 as usize != c.a
                });
                "retain_mut"
            }
            16 => {
                c.a = random.below(10);
                v.reserve(c.a);
                "reserve"
            }
            17 => {
                c.a = random.below(10);
                v.try_reserve_exact(c.a).unwrap();
                "try_reserve_exact"
            }
            18 | 19 => {
                v.shrink_to_fit();
                "shrink_to_fit"
            }
            20 => {
                c.items = random.items(6);
                let mut other: TinyVec<[Item; N]> = TinyVec::from(&c.items[..]);
                v.append(&mut other);
                assert!(other.is_empty());
                "append"
            }
            21 => {
                c.a = random.below(len + 1);
                c.b = c.a + random.below(len - c.a + 1);
                c.answer.extend(v.drain(c.a..c.b));
                "drain"
            }
            22 => {
                c.a = random.below(len + 1);
                let rest = v.split_off(c.a);
                c.b = rest.is_heap() as usize;
                c.answer.extend(rest);
                "split_off"
            }
            23 => {
                c.answer.extend(v.clone().into_iter().rev());
                "into_iter_rev"
            }
            24 => {
                c.answer = v.clone().into_vec();
                "into_vec"
            }
            25 => {
                c.items = random.items(9);
                v = TinyVec::from(&c.items[..]);
                "from_slice"
            }
            26 => {
                c.a = random.below(10);
                v = TinyVec::with_initial_len(c.a);
                "with_initial_len"
            }
            _ => {
                c.a = random.below(10);
                v = TinyVec::with_capacity(c.a);
                "with_capacity"
            }
        };
        write(out, &c, v.is_heap(), &v, &[]);
    }
}

// Each call makes a new vector in the same slice, so that it also shows what the last one left there.
fn run_slice<const N: usize>(random: &mut Random, calls: usize, out: &mut String) {
    let mut slots: [Item; N] = array();
    let mut len = 0;
    write(out, &Call { name: "new_slice", a: N, ..Default::default() }, false, &[], &slots);
    for _ in 0..calls {
        let room = N - len;
        // `append` wants this to live as long as `slots`.
        let mut others = random.items(room);
        let mut v = SliceVec::from_slice_len(&mut slots, len);
        let mut c = Call::default();
        c.name = match random.below(15) {
            0..=3 if room > 0 => {
                c.a = random.item();
                v.push(Item(c.a as u32));
                "push"
            }
            4 => {
                c.answer.extend(v.pop());
                "pop"
            }
            5 | 6 if room > 0 => {
                (c.a, c.b) = (random.below(len + 1), random.item());
                v.insert(c.a, Item(c.b as u32));
                "insert"
            }
            7 if len > 0 => {
                c.a = random.below(len);
                c.answer.push(v.remove(c.a));
                "remove"
            }
            8 if len > 0 => {
                c.a = random.below(len);
                c.answer.push(v.swap_remove(c.a));
                "swap_remove"
            }
            9 => {
                c.a = random.below(len + 3);
                v.truncate(c.a);
                "truncate"
            }
            10 => {
                c.items = random.items(room);
                v.extend_from_slice(&c.items);
                "extend_from_slice"
            }
            11 => {
                c.a = random.item();
                v.retain(|x| x.0 as usize != c.a);
                let gone = len - v.len();
                v.grab_spare_slice_mut().rotate_right(gone);
                "retain"
            }
            12 => {
                c.items = others.clone();
                let mut other = SliceVec::from(&mut others[..]);
                v.append(&mut other);
                assert!(other.is_empty());
                "append"
            }
            13 => {
                c.a = random.below(N + 1);
                v.set_len(c.a);
                "set_len"
            }
            _ => {
                // The new vector gets the rest, and this one stays full.
                c.a = random.below(len + 1);
                let rest = v.split_off(c.a);
                c.answer.extend(rest.iter().cloned());
                c.b = rest.capacity();
                assert!(v.is_full());
                "split_off"
            }
        };
        len = v.len();
        write(out, &c, false, &slots[..len], &slots[len..]);
    }
}

fn main() {
    let mut random = Random(0x9E37_79B9_7F4A_7C15);
    let mut out = String::new();
    for _ in 0..700 {
        run_array::<0>(&mut random, 40, &mut out);
        run_array::<1>(&mut random, 40, &mut out);
        run_array::<4>(&mut random, 40, &mut out);
        run_array::<8>(&mut random, 40, &mut out);
        run_tiny::<0>(&mut random, 40, &mut out);
        run_tiny::<1>(&mut random, 40, &mut out);
        run_tiny::<4>(&mut random, 40, &mut out);
        run_tiny::<8>(&mut random, 40, &mut out);
        run_slice::<0>(&mut random, 40, &mut out);
        run_slice::<1>(&mut random, 40, &mut out);
        run_slice::<4>(&mut random, 40, &mut out);
        run_slice::<8>(&mut random, 40, &mut out);
    }
    print!("{out}");
}
