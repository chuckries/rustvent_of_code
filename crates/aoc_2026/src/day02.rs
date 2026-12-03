use std::{cmp::Reverse, collections::HashMap};

use aoc_common::{IteratorExt, file_string};

fn input() -> Vec<u8> {
    file_string("inputs/day02.txt").into_bytes()
}

fn char_to_num(c: u8) -> i32 {
    match c {
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        b'r' => 6,
        _ => panic!()
    }
}

#[test]
fn part1() {
    let answer = input()
        .into_iter()
        .fold((0, char_to_num(b'r')), |(total, prev), curr| {
            let idx = char_to_num(curr);
            let mut delta = idx - prev;
            if delta <= 0 {
                delta += 6;
            }
            (total + delta, idx)
        })
        .0;

    assert_eq!(3958, answer);
}

#[test]
fn part2() {
    let mut counts: HashMap<i32, i32> = input().into_iter().map(char_to_num).counts();
    let mut total = 0;
    let mut previous = 6;

    for (k, v) in counts.drain().sorted_by_key(|(k, _)| Reverse(*k)) {
        total += k - previous + 6;
        if v > 1 {
            total += 6 * (v - 1);
        }
        previous = k;
    }

    assert_eq!(6511, total);
}