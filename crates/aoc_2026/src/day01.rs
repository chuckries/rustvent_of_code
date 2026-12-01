use std::{cmp::Reverse, collections::HashMap};

use aoc_common::{IteratorExt, PriorityQueue, file_lines_as};

fn input() -> HashMap<i32, i32> {
    file_lines_as("inputs/day01.txt").counts()
}

fn solve<F, TOrd>(map: F) -> i32 
    where F: Fn(i32) -> TOrd, TOrd: Ord
{
    input()
        .into_iter()
        .map(|(k, v)| (k, map(v)))
        .collect::<PriorityQueue<_, _>>()
        .into_iter_sorted()
        .take(3)
        .map(|(k, _)| k)
        .product()
}

#[test]
fn part1() {
    let answer = solve(|v| Reverse(v));
    assert_eq!(118738980, answer);
}

#[test]
fn part2() {
    let answer = solve(|v| v);
    assert_eq!(151461720, answer);
}