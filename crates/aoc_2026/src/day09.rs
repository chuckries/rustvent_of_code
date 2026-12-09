use std::collections::VecDeque;

use aoc_common::{Grid2, Grid2Builder, Vec2i32};

use Relation::*;

fn input() -> Grid2 {
    Grid2Builder::from_file("inputs/day09.txt")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Relation {
    Blocked,
    Open,
    Empty,
}

fn get_relation(grid: &Grid2, p_idx: Vec2i32, adj_idx: Vec2i32) -> Relation {
    if grid[p_idx] != b'.' { panic!("bad get_relation"); }

    if let Some(adj) = grid.get(adj_idx).copied() {
        if adj == b'#' {
            return Blocked
        } else if adj == b'.' {
            return Empty
        }

        let delta = adj_idx - p_idx;
        match (delta.x, delta.y, adj) {
            ( 1,  0, b'7' | b'J' | b'-') => Open,
            (-1,  0, b'F' | b'L' | b'-') => Open,
            ( 0, -1, b'F' | b'7' | b'|') => Open,
            ( 0,  1, b'J' | b'L' | b'|') => Open,
            _ => Blocked,
        }
    } else {
        Blocked
    }
}

fn get_relations(grid: &Grid2, pos: Vec2i32) -> (Relation, Relation, Relation, Relation) {
    let mut iter = pos.adjacent().map(|adj| get_relation(grid, pos, adj));
    (iter.next().unwrap(), iter.next().unwrap(), iter.next().unwrap(), iter.next().unwrap())
}

fn _print_grid(grid: &Grid2) {
    for row in grid.rows() {
        for c in row.iter() {
            print!("{}", *c as char);
        }
        println!();
    }
}

fn cost(c: u8) -> u64 {
    match c {
        b'.' | b'#' => 0,
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => panic!(),
    }
}

#[test]
fn part1() {
    let mut grid = input();

    let mut queue: VecDeque<Vec2i32> = grid.dims().cast::<i32>().iter().collect();
    while let Some(pos) = queue.pop_front() {
        if grid[pos] != b'.' {
            continue;
        }

        let relations = get_relations(&grid, pos);

        // for sanity
        let (l, r, u, d) = relations;

        let resolved = match (l, u, r, d) {
            (Blocked, Blocked, Empty | Open, Empty | Open) => Some(b'F'),
            (Empty | Blocked, Empty | Blocked, Open, Open) => Some(b'F'),

            (Open, Empty | Blocked, Empty | Blocked, Open) => Some(b'7'),
            (Empty | Open, Blocked, Blocked, Empty | Open) => Some(b'7'),

            (Open, Open, Empty | Blocked, Empty | Blocked) => Some(b'J'),
            (Empty | Open, Empty | Open, Blocked, Blocked) => Some(b'J'),
            
            (Blocked, Empty | Open, Empty | Open, Blocked) => Some(b'L'),
            (Empty | Blocked, Open, Open, Empty | Blocked) => Some(b'L'),

            (Open, Empty | Blocked, Open, Empty | Blocked) => Some(b'-'),
            (Empty | Open, Blocked, Empty | Open, Blocked) => Some(b'-'),

            (Blocked, Empty | Open, Blocked, Empty | Open) => Some(b'|'),
            (Empty | Blocked, Open, Empty | Blocked, Open) => Some(b'|'),

            _ => None,
        };

        if let Some(resolved) = resolved {
            grid[pos] = resolved;
            for adj in pos.adjacent_bounded(&grid.dims().cast()) {
                if grid[adj] == b'.' {
                    queue.push_back(adj);
                }
            }
        }
    }

    let answer: u64 = grid.enumerate().map(|(pos, c)| {
        let pos_factor: u64 = 1 + pos.x as u64 * 1000 + pos.y as u64;
        pos_factor * cost(*c)
    }).sum();

    _print_grid(&grid);

    assert_eq!(7991196083, answer);
}