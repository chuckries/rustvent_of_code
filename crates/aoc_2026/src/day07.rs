use std::collections::{HashMap, HashSet};

use aoc_common::{IteratorExt, Vec2i32, file_lines};

use Loc::*;

fn input() -> (HashMap<String, Vec2i32>, HashMap<String, Vec<Loc>>) {
    let mut known: HashMap<String, Vec2i32> = HashMap::new();
    let mut graph:HashMap<String, Vec<Loc>> = HashMap::new();

    for line in file_lines("inputs/day07.txt") {
        let split = line.split(' ').to_vec();
        if split[2] == "at" {
            known.insert(split[0].to_string(), Vec2i32::from_split_comma(split[3]));
        } else if split[2] == "between" {
            graph.entry(split[0].to_string()).or_default().push(Between(split[3].to_string(), split[5].to_string()));
        } else {
            graph.entry(split[0].to_string()).or_default().push(From(split[4].to_string(), Vec2i32::from_split_comma(split[2])));
        }
    }

    (known, graph)
}

#[derive(Clone, Debug, Ord, PartialOrd)]
enum Loc {
    From(String, Vec2i32),
    Between(String, String),
    Endpoint(String, String),
}

impl PartialEq for Loc {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (From(n0, d0), From(n1, d1)) => n0.eq(n1) && d0.eq(d1),
            (Between(a, b), Between(c, d)) => (a == c && b == d) || (a == d && b == c),
            (Endpoint(a, b), Endpoint(c, d)) => a == c && b == d,
            _ => false
        }
    }
}

impl Eq for Loc { }

#[test]
fn part1() {
    fn get(key: &str, nodes: &HashMap<String, Vec<Loc>>, known: &mut HashMap<String, Vec2i32>) -> Vec2i32 {
        if let Some(known) = known.get(key) {
            return *known;
        }

        let val = match &nodes[key][0] {
            From(node, delta) => {
                let node = get(node, nodes, known);
                node + *delta
            }
            Between(a, b) => {
                let a = get(a, nodes, known);
                let b = get(b, nodes, known);
                (a + b) / 2
            }
            _ => panic!()
        };

        known.insert(key.to_string(), val);
        val
    }

    let (mut known, nodes) = input();
    let answer = get("SHOVEL", &nodes,&mut known);
    assert_eq!(Vec2i32::new(11165, 19104), answer);
}

// find the first duplicate present
fn find_dupe(graph: &HashMap<String, Vec<Loc>>) -> Option<(String, String)> {
    for v in graph.values() {
        if v.len() > 1 {
            for i in 0 .. v.len() - 1 {
                for j in i + 1 .. v.len() {
                    match (&v[i], &v[j]) {
                        (From(name0, delta0), From(name1, delta1)) => {
                            if delta0 == delta1 && name0 != name1 {
                                return Some((name0.clone(), name1.clone()));
                            }
                        }
                        (Between(a, b), Between(c, d)) => {
                            if a == c && b != d{
                                return Some((b.clone(), d.clone()));
                            } else if a == d && b != c {
                                return Some((b.clone(), c.clone()));
                            } else if b == c && a != d {
                                return Some((a.clone(), d.clone()));
                            } else if b == d && a != c {
                                return Some((a.clone(), c.clone()));
                            }
                        }
                        (Endpoint(a, b), Endpoint(c, d)) => {
                            if a == c && b != d {
                                return Some((b.to_string(), d.to_string()));
                            } else if b == d && a != c {
                                return Some((a.to_string(), c.to_string()))
                            }
                        }
                        _ => (),
                    }
                }
            }
        }
    }
    
    None
}

fn apply_dupe(graph: &mut HashMap<String, Vec<Loc>>, from: &str, to: &str) {
    if let Some(old) = graph.remove(from) {
        graph.entry(to.to_string()).or_default().extend(old);
    }

    for v in graph.values_mut() {
        for loc in v.iter_mut() {
            match loc {
                From(a, _) => {
                    if *a == from {
                        *a = to.to_string();
                    }
                }
                Between(a, b) => {
                    if *a == from {
                        *a = to.to_string();
                    }
                    if *b == from {
                        *b = to.to_string();
                    }
                }
                Endpoint(a, b) => {
                    if *a == from {
                        *a = to.to_string();
                    }
                    if *b == from {
                        *b = to.to_string();
                    }
                }
            }
        } 

        v.sort();
        v.dedup();
    }
}

#[test]
fn part2() {
    let (mut known, mut nodes) = input();

    for (k, v) in nodes.drain().to_vec() {
        for loc in v {
            match &loc {
                From(s, d) => {
                    nodes.entry(s.clone()).or_default().push(From(k.clone(), -*d));
                }
                Between(a, b) => {
                    nodes.entry(a.clone()).or_default().push(Endpoint(k.clone(), b.clone()));
                    nodes.entry(b.clone()).or_default().push(Endpoint(k.clone(), b.clone()));
                }
                _ => panic!()
            }
            nodes.entry(k.clone()).or_default().push(loc);
        }
    }

    while let Some((mut from, mut to)) = find_dupe(&nodes) {
        if from == "X" {
            (from, to) = (to, from);
        }

        println!("dupe of {} to {}", to, from);

        if let Some(old) = known.get(&from) {
            known.insert(to.clone(), *old);
        }

        apply_dupe(&mut nodes, &from, &to);
    }

    println!("{:?}", nodes["X"]);

    fn get2(key: &str, graph2: &HashMap<String, Vec<Loc>>, known: &mut HashMap<String, Vec2i32>, visited: &mut HashSet<String>) -> Option<Vec2i32> {
        if let Some(known) = known.get(key) {
            return Some(*known);
        }

        if visited.contains(key) {
            return None;
        }
        visited.insert(key.to_string());

        let mut found: Option<Vec2i32> = None;
        for loc in graph2[key].clone() {
            match loc {
                From(anchor, delta) => {
                    if let Some(resolved) = get2(&anchor, graph2, known, visited) {
                        found = Some(resolved + delta)
                    }
                }
                Between(a, b) => {
                    if let Some(a) = get2(&a, graph2, known, visited) {
                        if let Some(b) = get2(&b, graph2, known, visited) {
                            found = Some((a + b) / 2)
                        }
                    }
                }
                Endpoint(middle, end) => {
                    if let Some(middle) = get2(&middle, graph2, known, visited) {
                        if let Some(end) = get2(&end, graph2, known, visited) {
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
        
        if let Some(found) = &found {
            known.insert(key.to_string(), *found);
        }

        visited.remove(key);
        found
    }

    loop {
        if known.contains_key("X") { break; }

        for (k, v) in nodes.iter() {
            if known.contains_key(k) {
                continue;
            }

            for loc in v.iter() {
                match loc {
                    From(n, d) => {
                        if let Some(found) = known.get(n) {
                            known.insert(k.to_string(), *found + *d);
                            break;
                        }
                    }
                    Between(a, b) => {
                        if let Some(a) = known.get(a).cloned() {
                            if let Some(b) = known.get(b).cloned() {
                                known.insert(k.to_string(), (a + b) / 2);
                                break;
                            }
                        }
                    }
                    Endpoint(mid, other) => {
                        if let Some(mid) = known.get(mid).cloned() {
                            if let Some(other) = known.get(other).cloned() {
                                known.insert(k.to_string(), mid + (mid - other));
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    let answer = *known.get("X").unwrap();

    assert_eq!(Vec2i32::zero(), answer);
}

// use std::{collections::{HashMap, HashSet}, hash::Hash};

// use aoc_common::{IteratorExt, Vec2i32, file_lines};

// use Loc::*;

// fn input() -> HashMap<String, Loc> {
//     let mut graph = HashMap::new();
//     for line in file_lines("inputs/day07.txt") {
//         let split = line.split(' ').to_vec();
//         if split[2] == "at" {
//             graph.insert(split[0].to_string(), At(Vec2i32::from_split_comma(split[3])));
//         } else if split[2] == "between" {
//             graph.insert(split[0].to_string(), Between(split[3].to_string(), split[5].to_string()));
//         } else {
//             graph.insert(split[0].to_string(), From(split[4].to_string(), Vec2i32::from_split_comma(split[2])));
//         }
//     }

//     graph
// }

// #[derive(Clone, Debug)]
// enum Loc {
//     At(Vec2i32),
//     From(String, Vec2i32),
//     Between(String, String),
//     EndPoint(String, String),
//     Dupe(String),
// }

// impl PartialEq for Loc {
//     fn eq(&self, other: &Self) -> bool {
//         match (self, other) {
//             (At(a), At(b)) => a.eq(b),
//             (From(n0, d0), From(n1, d1)) => n0.eq(n1) && d0.eq(d1),
//             (Between(a, b), Between(c, d)) => (a == c && b == d) || (a == d && b == d),
//             (EndPoint(a, b), EndPoint(c, d)) => a == c && b == d,
//             _ => false
//         }
//     }
// }

// #[test]
// fn part1() {
//     let mut input = input();

//     fn get(key: &str, graph: &mut HashMap<String, Loc>) -> Vec2i32 {
//         let val = match graph[key].clone() {
//             At(p) => p,
//             From(anchor, delta) => get(&anchor, graph) + delta,
//             Between(a, b) => {
//                 let a = get(&a, graph);
//                 let b = get(&b, graph);
//                 (a + b) / 2
//             }
//             _ => panic!(),
//         };
//         *graph.get_mut(key).unwrap() = At(val);
//         val
//     }

//     let answer = get("SHOVEL", &mut input);
//     assert_eq!(Vec2i32::new(11165, 19104), answer);
// }

// // find the first duplicate present
// fn find_dupe(graph: &HashMap<String, Vec<Loc>>) -> Option<(String, String)> {
//     for v in graph.values() {
//         if v.len() > 1 {
//             for i in 0 .. v.len() - 1 {
//                 for j in i + 1 .. v.len() {
//                     match (&v[i], &v[j]) {
//                         (From(name0, delta0), From(name1, delta1)) => {
//                             if delta0 == delta1 && name0 != name1 {
//                                 return Some((name0.clone(), name1.clone()));
//                             }
//                         }
//                         (Between(a, b), Between(c, d)) => {
//                             if a == c && b != d{
//                                 return Some((b.clone(), d.clone()));
//                             } else if a == d && b != c {
//                                 return Some((b.clone(), c.clone()));
//                             } else if b == c && a != d {
//                                 return Some((a.clone(), d.clone()));
//                             } else if b == d && a != c {
//                                 return Some((a.clone(), c.clone()));
//                             }
//                         }
//                         (EndPoint(a, b), EndPoint(c, d)) => {
//                             if a == c && b != d {
//                                 return Some((b.to_string(), d.to_string()));
//                             } else if b == d && a != c {
//                                 return Some((a.to_string(), c.to_string()))
//                             }
//                         }
//                         _ => (),
//                     }
//                 }
//             }
//         }
//     }

//     None
// }

// fn apply_dupe(graph: &mut HashMap<String, Vec<Loc>>, from: &str, to: &str) {
//     if let Some(old) = graph.remove(from) {
//         graph.entry(to.to_string()).or_default().extend(old);
//     }

//     for v in graph.values_mut() {
//         for loc in v.iter_mut() {
//             match loc {
//                 From(a, _) => {
//                     if *a == from {
//                         *a = to.to_string();
//                     }
//                 }
//                 Between(a, b) => {
//                     if *a == from {
//                         *a = to.to_string();
//                     }
//                     if *b == from {
//                         *b = to.to_string();
//                     }
//                 }
//                 EndPoint(a, b) => {
//                     if *a == from {
//                         *a = to.to_string();
//                     }
//                     if *b == from {
//                         *b = to.to_string();
//                     }
//                 }
//                 _ => (),
//             }
//         } 

//         v.dedup();
//         v.sort_by(|lhs, rhs| {
//             if let At(_) = lhs {
//                 std::cmp::Ordering::Less
//             } else if let At(_) =  rhs {
//                 std::cmp::Ordering::Greater
//             } else {
//                 std::cmp::Ordering::Equal
//             }
//         });
//     }
// }

// #[test]
// fn part2() {
//     let mut graph: HashMap<String, Vec<Loc>> = HashMap::new();
//     for line in file_lines("inputs/day07.txt") {
//         let split = line.split(' ').to_vec();
//         if split[2] == "at" {
//             graph.entry(split[0].to_string()).or_default().push(At(Vec2i32::from_split_comma(split[3])));
//         } else if split[2] == "between" {
//             graph.entry(split[0].to_string()).or_default().push(Between(split[3].to_string(), split[5].to_string()));
//         } else {
//             graph.entry(split[0].to_string()).or_default().push(From(split[4].to_string(), Vec2i32::from_split_comma(split[2])));
//         }
//     }

//     let mut graph2: HashMap<String, Vec<Loc>> = HashMap::new();
//     for (k, v) in graph.iter() {
//         for loc in v.iter() {
//             graph2.entry(k.to_string()).or_default().push(loc.clone());
//         }
//     }

//     for (k, v) in graph.iter() {
//         for loc in v.iter() {
//             match loc {
//                 From(node, delta) => {
//                     graph2.entry(node.clone()).or_default().push(From(k.clone(), -*delta));
//                 }
//                 Between(a, b) => {
//                     graph2.entry(a.clone()).or_default().push(EndPoint(k.clone(), b.clone()));
//                     graph2.entry(b.clone()).or_default().push(EndPoint(k.clone(), a.clone()));
//                 }
//                 _ => (),
//             }
//         }
//     }

//     while let Some((mut from, mut to)) = find_dupe(&graph2) {
//         if from == "X" || matches!(graph.get(&from).and_then(|v| Some(&v[0])), Some(At(_))) {
//             (to, from) = (from, to);
//         }

//         apply_dupe(&mut graph2, &from, &to);
//     }

//     for v in graph2.values() {
//         for i in 0 .. v.len() - 1 {
//             for j in i + 1 .. v.len() {
//                 match (&v[i], &v[j]) {
//                     (From(a, _), Between(b, c)) => {
//                         if a == b || a == c {
//                             println!("this tells us something")
//                         }
//                     }
//                     (Between(a, b), From(c, _)) => {
//                         if a == c || b == c {
//                             println!("this tells us something")
//                         }
//                     }
//                     _ => ()
//                 }
//             }
//         }
//     }

//     fn get2(key: &str, graph2: &mut HashMap<String, Vec<Loc>>, visited: &mut HashSet<String>) -> Option<Vec2i32> {
//         if visited.contains(key) {
//             return None;
//         }
//         visited.insert(key.to_string());

//         let mut found: Option<Vec2i32> = None;
//         for loc in graph2[key].clone() {
//             match loc {
//                 At(val) => found = Some(val),
//                 From(anchor, delta) => {
//                     if let Some(resolved) = get2(&anchor, graph2, visited) {
//                         found = Some(resolved + delta)
//                     }
//                 }
//                 Between(a, b) => {
//                     if let Some(a) = get2(&a, graph2, visited) {
//                         if let Some(b) = get2(&b, graph2, visited) {
//                             found = Some((a + b) / 2)
//                         }
//                     }
//                 }
//                 EndPoint(middle, end) => {
//                     if let Some(middle) = get2(&middle, graph2, visited) {
//                         if let Some(end) = get2(&end, graph2, visited) {
//                             let delta = middle - end;
//                             found = Some(middle + delta)
//                         }
//                     }
//                 }
//                 Dupe(dupe) => {
//                     if let Some(val) = get2(&dupe, graph2, visited) {
//                         found = Some(val)
//                     }
//                 }
//             }

//             if found.is_some() {
//                 break;
//             }
//         }

//         // if let Some(val) = found {
//         //     *graph2.get_mut(key).unwrap() = vec![At(val)];
//         // }

//         visited.remove(key);
//         found
//     }

//     let mut visited: HashSet<String> = HashSet::new();
//     let answer = get2("X", &mut graph2, &mut visited).unwrap();

//     assert_eq!(Vec2i32::zero(), answer);
// }