use std::collections::{HashSet, VecDeque};

use aoc_common::{IteratorExt, file_string};

use Op::*;

#[derive(Clone, Copy)]
enum Op {
    Append(i32),
    Mul(i32),
    Div(i32),
    Repl(u8, u8),
    Oct,
    Bksp
}

impl Op {
    fn run(&self, input: i32) -> i32 {
        match *self {
            Append(n) => input * 10 + n,
            Mul(n) => input * n,
            Div(n) => input / n,
            Repl(a, b) => {
                let mut bytes = input.to_string().into_bytes();
                for c in bytes.iter_mut() {
                    if *c == a { *c = b }
                }
                String::from_utf8(bytes).unwrap().parse().unwrap()
            }
            Oct => {
                let mut input = input;
                let mut s: Vec<u8> = Vec::new();
                loop {
                    let digit = input % 8;
                    s.push(digit as u8 + b'0');
                    input /= 8;
                    if input == 0 { break; }
                }
                s.reverse();
                String::from_utf8(s).unwrap().parse().unwrap()
            }
            Bksp => input / 10,
        }
    }
}

fn input() -> Vec<Op> {
    file_string("inputs/day05.txt").split(' ').map(|s| {
        let s = s.trim_matches(&['[', ']']);

        if s == "bksp" {
            Bksp
        } else if s == "oct" {
            Oct
        } else if s.as_bytes()[0] == b'*' {
            Mul(s[1..].parse().unwrap())
        } else if s.as_bytes()[0] == b'/' {
            Div(s[1..].parse().unwrap())
        } else {
            let split = s.split("->").to_vec();
            if split.len() == 1 {
                Append(split[0].parse().unwrap())
            } else {
                Repl(split[0].as_bytes()[0], split[1].as_bytes()[0])
            }
        }
    }).collect()
}

#[test]
fn part1() {
    fn backtrack(num: i32, ops: &[Op], depth: i32, set: &mut HashSet<i32>) {
        if depth == 3 {
            set.insert(num);
            return;
        }

        for op in ops {
            backtrack(op.run(num), ops, depth + 1, set);
        }
    }

    let ops = input();
    let mut set: HashSet<i32> = HashSet::new();
    backtrack(0, &ops, 0, &mut set);
    let answer = set.iter().sum();

    assert_eq!(19096, answer);
}

#[test]
fn part2() {
    let ops = input();
    let mut visited: HashSet<i32> = HashSet::new();
    let mut queue: VecDeque<i32> = VecDeque::new();
    queue.push_back(0);

    while let Some(current) = queue.pop_front() {
        visited.insert(current);

        for op in ops.iter() {
            let next = op.run(current);
            if next < 10000 && !visited.contains(&next) {
                queue.push_back(next);
            }
        }
    }

    let answer = visited.iter().sum();
    assert_eq!(40829482, answer);
}