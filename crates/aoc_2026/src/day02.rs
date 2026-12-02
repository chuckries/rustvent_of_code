use std::{collections::HashMap};

use aoc_common::{IteratorExt, file_string};

fn input() -> Vec<u8> {
    file_string("inputs/day02.txt").into_bytes()
}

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
    let mut current = char_to_num(b'r');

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

            cand -= 1;
            if cand < 0 {
                cand += 6;
            }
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