use std::{cell::RefCell, collections::HashMap};

use aoc_common::{IteratorExt, Vec2i32, file_lines};

use Loc::*;

fn input() -> HashMap<String, Loc> {
    let mut graph = HashMap::new();
    for line in file_lines("inputs/day07.txt") {
        let split = line.split(' ').to_vec();
        if split[2] == "at" {
            graph.insert(split[0].to_string(), At(Vec2i32::from_split_comma(split[3])));
        } else if split[2] == "between" {
            graph.insert(split[0].to_string(), Between(split[3].to_string(), split[5].to_string(), RefCell::new(None)));
        } else {
            graph.insert(split[0].to_string(), From(split[4].to_string(), Vec2i32::from_split_comma(split[2]), RefCell::new(None)));
        }
    }

    graph
}

enum Loc {
    At(Vec2i32),
    From(String, Vec2i32, RefCell<Option<Vec2i32>>),
    Between(String, String, RefCell<Option<Vec2i32>>),
}

#[test]
fn part1() {
    let input = input();

    fn get(key: &str, graph: &HashMap<String, Loc>) -> Vec2i32 {
        match &graph[key] {
            At(p) => *p,
            From(anchor, delta, cached) => {
                if let Some(cached) = cached.borrow().as_ref() {
                    *cached
                } else {
                    let val = get(anchor, graph) + delta;
                    *cached.borrow_mut() = Some(val);
                    val
                }
            }
            Between(a, b, cached) => {
                if let Some(cached) = cached.borrow().as_ref() {
                    *cached
                } else {
                    let a = get(a, graph);
                    let b = get(b, graph);
                    let val = (a + b) / 2;
                    *cached.borrow_mut() = Some(val);
                    val
                }
            }
        }
    }

    let answer = get("SHOVEL", &input);
    assert_eq!(Vec2i32::new(11165, 19104), answer);
}