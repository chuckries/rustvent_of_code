use std::{cell::RefCell, collections::{HashMap, HashSet}, hash::Hash};

use aoc_common::{IteratorExt, Vec2i32, file_lines};

use Loc::*;

fn input() -> HashMap<String, Loc> {
    let mut graph = HashMap::new();
    for line in file_lines("inputs/day07.txt") {
        let split = line.split(' ').to_vec();
        if split[2] == "at" {
            graph.insert(split[0].to_string(), At(Vec2i32::from_split_comma(split[3])));
        } else if split[2] == "between" {
            graph.insert(split[0].to_string(), Between(split[3].to_string(), split[5].to_string()));
        } else {
            graph.insert(split[0].to_string(), From(split[4].to_string(), Vec2i32::from_split_comma(split[2])));
        }
    }

    graph
}

#[derive(Clone, Debug)]
enum Loc {
    At(Vec2i32),
    From(String, Vec2i32),
    Between(String, String),
    EndPoint(String, String),
}

#[test]
fn part1() {
    let mut input = input();

    fn get(key: &str, graph: &mut HashMap<String, Loc>) -> Vec2i32 {
        let val = match graph[key].clone() {
            At(p) => p,
            From(anchor, delta) => get(&anchor, graph) + delta,
            Between(a, b) => {
                let a = get(&a, graph);
                let b = get(&b, graph);
                (a + b) / 2
            }
            _ => panic!(),
        };
        *graph.get_mut(key).unwrap() = At(val);
        val
    }

    let answer = get("SHOVEL", &mut input);
    assert_eq!(Vec2i32::new(11165, 19104), answer);
}

#[test]
fn part2() {
    let mut graph: HashMap<String, Vec<Loc>> = HashMap::new();
    for line in file_lines("inputs/day07.txt") {
        let split = line.split(' ').to_vec();
        if split[2] == "at" {
            graph.entry(split[0].to_string()).or_default().push(At(Vec2i32::from_split_comma(split[3])));
        } else if split[2] == "between" {
            graph.entry(split[0].to_string()).or_default().push(Between(split[3].to_string(), split[5].to_string()));
        } else {
            graph.entry(split[0].to_string()).or_default().push(From(split[4].to_string(), Vec2i32::from_split_comma(split[2])));
        }
    }

    let mut graph2: HashMap<String, Vec<Loc>> = HashMap::new();
    for (k, v) in graph.iter() {
        for loc in v.iter() {
            graph2.entry(k.to_string()).or_default().push(loc.clone());
        }
    }

    for (k, v) in graph.iter() {
        for loc in v.iter() {
            match loc {
                From(node, delta) => {
                    graph2.entry(node.clone()).or_default().push(From(k.clone(), -*delta));
                }
                Between(a, b) => {
                    graph2.entry(a.clone()).or_default().push(EndPoint(k.clone(), b.clone()));
                    graph2.entry(b.clone()).or_default().push(EndPoint(k.clone(), a.clone()));
                }
                _ => (),
            }
        }
    }

    println!("{:?}", graph2["HVQP"]);

    fn get2(key: &str, graph2: &mut HashMap<String, Vec<Loc>>, visited: &mut HashSet<String>) -> Option<Vec2i32> {
        if visited.contains(key) {
            return None;
        }
        visited.insert(key.to_string());

        let mut found: Option<Vec2i32> = None;
        for loc in graph2[key].clone() {
            match loc {
                At(val) => found = Some(val),
                From(anchor, delta) => {
                    if let Some(resolved) = get2(&anchor, graph2, visited) {
                        found = Some(resolved + delta)
                    }
                }
                Between(a, b) => {
                    if let Some(a) = get2(&a, graph2, visited) {
                        if let Some(b) = get2(&b, graph2, visited) {
                            found = Some((a + b) / 2)
                        }
                    }
                }
                EndPoint(middle, end) => {
                    if let Some(middle) = get2(&middle, graph2, visited) {
                        if let Some(end) = get2(&end, graph2, visited) {
                            let delta = middle - end;
                            found = Some(middle + delta)
                        }
                    }
                }
            }

            if found.is_some() {
                break;
            }
        }

        if let Some(val) = found {
            *graph2.get_mut(key).unwrap() = vec![At(val)];
        }

        visited.remove(key);
        found
    }

    let mut visited: HashSet<String> = HashSet::new();
    let answer = get2("X", &mut graph2, &mut visited).unwrap();

    assert_eq!(Vec2i32::zero(), answer);
}