use std::{backtrace, collections::HashMap, hash::Hash};

use aoc_common::{IteratorExt, file_string};

fn char_to_num(c: u8) -> i32 {
    match c {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!()
    }
}

fn input() -> Vec<u8> {
    file_string("inputs/day02.txt").into_bytes()
}

#[test]
fn part1() {
    let mut total = 0;
    let mut current = char_to_num(b'r');

    for c in input() {
        let num = char_to_num(c);
        let mut delta = num - current;
        if delta <= 0 {
            delta += 6;
        }
        total += delta;
        current = num;
    }

    assert_eq!(3958, total);
}

fn next(c: u8) -> u8 {
    match c {
        b'r' => b'v',
        b'o' => b'r',
        b'y' => b'o',
        b'g' => b'y',
        b'b' => b'g',
        b'v' => b'b',
        _ => panic!(),
    }
}

#[test]
fn part2() {
    let mut counts: HashMap<u8, i32> = input().into_iter().counts();
    let mut current = b'r';

    let mut total = 0;
    'outer: loop {
        let mut cand = current;
        let mut delta = 6;
        loop {
            if let Some(count) = counts.get_mut(&cand) {
                if *count > 0 {
                    *count -= 1;
                    break;
                }
            }

            cand = next(cand);
            delta -= 1;

            if cand == current {
                break 'outer;
            }
        }

        total += delta;
        current = cand;
    }

    assert_eq!(6511, total);
}