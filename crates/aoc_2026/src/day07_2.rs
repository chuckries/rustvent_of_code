use std::collections::HashMap;

use aoc_common::{IteratorExt, Vec2i32, file_lines};

use Loc::*;
use z3::{SatResult, Solver, ast::Int};

fn input() -> Vec<Loc> {
    file_lines("inputs/day07.txt").map(|l| {
        let split = l.split(' ').to_vec();
        if split[2] == "at" {
            At(split[0].to_string(), Vec2i32::from_split_comma(split[3]))
        } else if split[2] == "between" {
            Between(split[3].to_string(), split[0].to_string(), split[5].to_string())
        } else {
            From(split[0].to_string(), split[4].to_string(), Vec2i32::from_split_comma(split[2]))
        }
    }).collect()
}

#[derive(Debug, Clone, Hash)]
enum Loc {
    At(String, Vec2i32),
    From(String, String, Vec2i32),
    Between(String, String, String),
}

fn find_dupe_name(rules: &[Loc]) -> Option<(String, String)> {
    for i in 0 .. rules.len() - 1 {
        for j in i + 1 .. rules.len() {
            match (&rules[i], &rules[j]) {
                (From(a, b, delta0), From(c, d, delta1)) => {
                    if *delta0 == *delta1 {
                        if a == c && b != d {
                            return Some((b.to_string(), d.to_string()))
                        } else if b == d && a != c {
                            return Some((a.to_string(), c.to_string()))
                        }
                    } else if *delta0 == -*delta1 {
                        if a == d && b != c {
                            return Some((b.to_string(), c.to_string()));
                        } else if b == c && a != d {
                            return Some((a.to_string(), d.to_string()));
                        }
                    }
                }
                (Between(a, b, c), Between(d, e, f)) => {
                    if a == d && b == e && c != f {
                        return Some((c.to_string(), f.to_string()))
                    } else if b == e && c == f && a != d {
                        return Some((a.to_string(), d.to_string()))
                    } else if a == d && c == f && b != e {
                        return Some((b.to_string(), e.to_string()))
                    } else if a == f && c == d && b != e {
                        return Some((b.to_string(), e.to_string()))
                    } else if a == f && b == e && c != d {
                        return Some((c.to_string(), d.to_string()))
                    } else if c == d && b == e && a != f {
                        return Some((a.to_string(), f.to_string()))
                    }
                }
                _ => ()
            }
        }
    }

    None
}

fn apply_name_transform(rules: &mut[Loc], from: &str, to: &str) {
    let apply = |s: &mut String| {
        if s == from {
            *s = to.to_string()
        }
    };

    for loc in rules.iter_mut() {
        match loc {
            At(s, _) => {
                apply(s);
            }
            From(s0, s1, _) => {
                apply(s0);
                apply(s1);
            }
            Between(s0, s1, s2) => {
                apply(s0);
                apply(s1);
                apply(s2);
            }
        }
    }
}

#[test]
fn part2() {
    let mut locs = input();

    while let Some((mut from, mut to)) = find_dupe_name(&locs) {
        if matches!(from.as_str(), "X" | "SHOVEL") {
            (from, to) = (to, from);
        }

        apply_name_transform(&mut locs, &from, &to);
    }

    let mut dict: HashMap<String, (Int, Int)> = HashMap::new();
    let mut get_int = |s: &str| -> (Int, Int) {
        dict.entry(s.to_string()).or_insert_with(|| {
            let x = Int::fresh_const(&format!("{}_x", s));
            let y = Int::fresh_const(&format!("{}_y", s));
            (x, y)
        }).clone()
    };

    let solver = Solver::new();

    for loc in locs.iter() {
        match loc {
            At(s, p) => {
                let (s_x, s_y)= get_int(s);
                solver.assert((&s_x - p.x).eq(0));
                solver.assert((&s_y - p.y).eq(0));
            }
            From(dst, src, delta)  => {
                let (dst_x, dst_y) = get_int(dst);
                let (src_x, src_y) = get_int(src);
                solver.assert((&src_x + delta.x - &dst_x).eq(0));
                solver.assert((&src_y + delta.y - &dst_y).eq(0));
            }
            Between(a, mid, b) => {
                let (mid_x, mid_y) = get_int(mid);
                let (a_x, a_y) = get_int(a);
                let (b_x, b_y) = get_int(b);

                solver.assert((&a_x + &b_x - (&mid_x * 2)).eq(0));
                solver.assert((&a_y + &b_y - (&mid_y * 2)).eq(0));
            }
        }
    }

    for i in 0 .. locs.len() - 1 {
        for j in i + 1 .. locs.len() {
            match(&locs[i], &locs[j]) {
                (Between(a, b, c), Between(d, e, f)) if b == e => {
                    let a = get_int(a);
                    let c = get_int(c);
                    let d = get_int(d);
                    let f = get_int(f);

                    solver.assert((&a.0 - &d.0 - &f.0 + &c.0).eq(0));
                    solver.assert((&a.1 - &d.1 - &f.1 + &c.1).eq(0));

                    solver.assert((&a.0 - &f.0 - &d.0 + &c.0).eq(0));
                    solver.assert((&a.1 - &f.1 - &d.1 + &c.1).eq(0));
                }
                (From(a, b, delta), Between(c, d, e)) => {
                    if a == c && b == d ||
                        a == d && b == e ||
                        a == e && b == d ||
                        a == d && b == c ||
                        a == c && b == e ||
                        a == e && b == c {
                            println!("from/between crossover");
                        }
                }
                _ => ()
            }
        }
    }

    assert_eq!(SatResult::Sat, solver.check());

    let (x_x, x_y) = get_int("SHOVEL");
    for sln in solver.solutions(&[x_x, x_y], false) {
        let answer: Vec<i32> = sln.iter().map(|n| n.as_i64().unwrap() as i32).collect();
        println!("{:?}", answer);
    }
}