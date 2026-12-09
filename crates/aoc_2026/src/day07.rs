use std::{cell::RefCell, collections::HashMap};

use aoc_common::{IteratorExt, Vec2i32, file_lines};

use Loc::*;
use z3::{Solver, ast::Int};

fn input() -> HashMap<String, Vec<Loc>> {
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

    graph
}

enum Loc {
    At(Vec2i32),
    From(String, Vec2i32),
    Between(String, String),
}

#[test]
fn part1() {
    let input = input();

    fn get(key: &str, graph: &HashMap<String, Vec<Loc>>) -> Vec2i32 {
        match &graph[key][0] {
            At(p) => *p,
            From(anchor, delta) => {
                get(anchor, graph) + delta
            }
            Between(a, b) => {
                let a = get(a, graph);
                let b = get(b, graph);
                (a + b) / 2
            }
        }
    }

    let answer = get("SHOVEL", &input);
    assert_eq!(Vec2i32::new(11165, 19104), answer);
}

#[test]
fn part2_z3() {
    let nodes = input();

    let mut dict: HashMap<String, (Int, Int)> = HashMap::new();
    let mut get_int = |s: &str| -> (Int, Int) {
        dict.entry(s.to_string()).or_insert_with(|| {
            let x = Int::new_const(format!("{}_x", s));
            let y = Int::new_const(format!("{}_y", s));
            (x, y)
        }).clone()
    };

    let solver = Solver::new();

    for (k, v) in nodes {
        // if v.len() > 1 {
        //     for i in 0 .. v.len() - 1 {
        //         for j in i + 1 .. v.len() {
        //             match (&v[i], &v[j]) {
        //                 (Between(a, b), Between(c, d)) => {
        //                     if a == c {
        //                         let b = get_int(b);
        //                         let d = get_int(d);
        //                         solver.assert(b.0.eq(&d.0));
        //                         solver.assert(b.1.eq(&d.1));
        //                     } else if a == d {
        //                         let b = get_int(b);
        //                         let c = get_int(c);
        //                         solver.assert(b.0.eq(&c.0));
        //                         solver.assert(b.1.eq(&c.1));
        //                     } else if b == c {
        //                         let a = get_int(a);
        //                         let d = get_int(d);
        //                         solver.assert(a.0.eq(&d.0));
        //                         solver.assert(a.1.eq(&d.1));
        //                     } else if b == d {
        //                         let a = get_int(a);
        //                         let c = get_int(c);
        //                         solver.assert(a.0.eq(&c.0));
        //                         solver.assert(a.1.eq(&c.1));
        //                     }
        //                 }
        //                 (From(n0, d0), From(n1, d1)) => {
        //                     if d0 == d1 {
        //                         let n0 = get_int(n0);
        //                         let n1 = get_int(n1);
        //                         solver.assert(n0.0.eq(&n1.0));
        //                         solver.assert(n0.1.eq(&n1.1));
        //                     }
        //                 }
        //                 _ => ()
        //             }
        //         }
        //     }
        // }

        let (k_x, k_y) = get_int(&k);
        for loc in v {
            match loc {
                At(p) => {
                    solver.assert(k_x.eq(p.x));
                    solver.assert(k_y.eq(p.y));
                }
                From(node, delta)  => {
                    let (node_x, node_y) = get_int(&node);
                    solver.assert((&node_x + delta.x).eq(&k_x));
                    solver.assert((&node_y + delta.y).eq(&k_y));
                }
                Between(a, b) => {
                    let (a_x, a_y) = get_int(&a);
                    let (b_x, b_y) = get_int(&b);
                    solver.assert((&k_x - a_x + &k_x - &b_x).eq(0));
                    solver.assert((&k_y - a_y + &k_y - &b_y).eq(0));
                    // solver.assert(((&a_x + &b_x) / 2).eq(&k_x));
                    // solver.assert(((&a_y + &b_y) / 2).eq(&k_y));
                }
            }
        }
    }

    let x = get_int("SHOVEL");
    for solution in solver.solutions(&[x.0, x.1], true).take(100) {
        let solution: Vec<i32> = solution.iter().map(Int::as_i64).map(Option::unwrap).map(|n| n as i32).collect();
        println!("{:?}", solution);
    }

    // let result = solver.check();
    // assert_eq!(SatResult::Sat, result);

    // let model = solver.get_model().unwrap();
    // let x = get_int("X");
    // let x_x = model.eval(&x.0, true).unwrap().as_i64().unwrap() as i32;
    // let x_y = model.eval(&x.1, true).unwrap().as_i64().unwrap() as i32;
    // let x = Vec2i32::new(x_x, x_y);

    // assert_eq!(Vec2i32::zero(), x);
}