use std::{cmp::Ordering, collections::HashMap};

use aoc_common::{IteratorExt, file_lines_as};

fn input() -> HashMap<i32, i32> {
    file_lines_as("inputs/day01.txt").counts()
}

fn solve(cmp: fn(&i32, &i32) -> Ordering) -> i32 {
    input()
        .into_iter()
        .sorted_by(|(_, lhs), (_, rhs)| cmp(lhs, rhs))
        .map(|(k, _)| k)
        .take(3)
        .product()
}

#[test]
fn part1() {
    let answer = solve(|lhs, rhs| rhs.cmp(lhs));
    assert_eq!(118738980, answer);
}

#[test]
fn part2() {
    let answer = solve(i32::cmp);
    assert_eq!(151461720, answer);
}