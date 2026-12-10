use std::collections::{HashMap, VecDeque};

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
    println!();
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

fn fill_knowns(grid: &mut Grid2) {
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
            for (adj_pos, adj) in grid.adjacent_enumerate(pos) {
                if *adj == b'.' {
                    queue.push_back(adj_pos);
                }
            }
        }
    }
}

fn cost_grid(grid: &Grid2) -> u64 {
    grid.enumerate().map(|(pos, c)| {
        let pos_factor: u64 = 1 + pos.x as u64 * 1000 + pos.y as u64;
        pos_factor * cost(*c)
    }).sum()
}

#[test]
fn part1() {
    let mut grid = input();
    
    fill_knowns(&mut grid);

    let answer = cost_grid(&grid);

    _print_grid(&grid);

    assert_eq!(7991196083, answer);
}

fn get_next_dir(current_dir: Vec2i32, c: u8) -> Vec2i32 {
    match (current_dir.x, current_dir.y, c) {
        ( 1,  0, b'J') => ( 0, -1),
        ( 1,  0, b'7') => ( 0,  1),
        ( 1,  0, b'-') => ( 1,  0),
        (-1,  0, b'F') => ( 0,  1),
        (-1,  0, b'L') => ( 0, -1),
        (-1,  0, b'-') => (-1,  0),
        ( 0,  1, b'L') => ( 1,  0),
        ( 0,  1, b'J') => (-1,  0),
        ( 0,  1, b'|') => ( 0,  1),
        ( 0, -1, b'F') => ( 1,  0),
        ( 0, -1, b'7') => (-1,  0),
        ( 0, -1, b'|') => ( 0, -1),
        _ => panic!()
    }.into()
}

fn explore_static_paths(grid: &Grid2) -> HashMap<(Vec2i32, Vec2i32), (Vec2i32, Vec2i32)> {
    let mut knowns: HashMap<(Vec2i32, Vec2i32), (Vec2i32, Vec2i32)> = HashMap::new();

    for (pos, c) in grid.enumerate() {
        let pos = pos.cast::<i32>();
        if *c != b'.' { continue; }

        for adj_pos in pos.adjacent_bounded(&grid.dims().cast()) {
            let adj_pos = adj_pos.cast::<i32>();
            if let Open = get_relation(&grid, pos.cast(), adj_pos.cast()) {
                // follow path starting at adj_idx with dir adj_idx - pos
                let mut dir = adj_pos - pos;
                let mut current = adj_pos;
                loop {
                    dir = get_next_dir(dir, grid[current]);
                    let next = current + dir;
                    
                    if grid[next] == b'.' {
                        knowns.insert((adj_pos, adj_pos - pos), (next, dir));
                        knowns.insert((current, -dir), (pos, pos - adj_pos));

                        break;
                    }
                    current = next;
                }
            }
        }
    }

    knowns
}

type Statics = HashMap<(Vec2i32, Vec2i32), (Vec2i32, Vec2i32)>;

#[test]
fn part2() {
    let mut grid = input();

    fill_knowns(&mut grid);

    let static_paths = explore_static_paths(&grid);

    let to_fill = grid.iter().filter(|c| **c == b'.').count();

    // for a starting location we can take any value in the known paths, as that will give us a valid empty space and direction 
    let (start, dir) = static_paths.values().next().unwrap().clone();

    // do the thing
    fn backtrack(grid: &mut Grid2, pos: Vec2i32, dir: Vec2i32, statics: &Statics, start: Vec2i32, remaining: usize) -> bool {
        // if we landed on the starting path of a static, move to the end
        let (pos, dir) = statics.get(&(pos, dir)).copied().unwrap_or((pos, dir));

        // if we hit the start, wee if we filled in the map
        if grid[pos] != b'.' {
            return remaining == 0 && pos == start;
        }

        // // now we should be looking at a blank, if we're not, it's an error. 
        // if grid[pos] != b'.' { panic!("unexpected closed loop"); }

        // check the valid things this cell could be
        let (l, r, u, d) = get_relations(grid, pos);

        // heler to make backtracking easier
        let mut bt = |c: u8| -> bool {
            grid[pos] = c;

            // println!("{} at {}", c as char, pos);
            // for j in pos.y - 1 ..= pos.y + 1 {
            //     if j >= 0 && j < grid.dims().y as i32 {
            //         for i in pos.x - 1 ..= pos.x + 1 {
            //             if i >= 0 && i < grid.dims().x as i32 {
            //                 print!("{}", grid[(i, j)] as char)
            //             }
            //         }
            //         println!(); 
            //     }
            // }
            // println!();

            let next_dir = get_next_dir(dir, c);
            backtrack(grid, pos + next_dir, next_dir, statics, start, remaining - 1)
        };

        let rels = (l, u, r, d);
        match (dir.x, dir.y) {
            ( 1,  0) => {
                if matches!(rels, (_, Empty | Open, Empty | Blocked, Empty | Blocked)) {
                    if bt(b'J') { return true; }
                }
                if matches!(rels, (_, Empty | Blocked, Empty | Open, Empty | Blocked)) {
                    if bt(b'-') { return true; }
                }
                if matches!(rels, (_, Empty | Blocked, Empty | Blocked, Empty | Open)) {
                    if bt(b'7') { return true; }
                }
            }
            (-1, 0) => {
                if matches!(rels, (Empty | Blocked, Empty | Open, _, Empty | Blocked)) {
                    if bt(b'L') { return true; }
                }
                if matches!(rels, (Empty | Open, Empty | Blocked, _, Empty | Blocked)) {
                    if bt(b'-') { return true; }
                }
                if matches!(rels, (Empty | Blocked, Empty | Blocked, _, Empty | Open)) {
                    if bt(b'F') { return true; }
                }
            }
            ( 0,  1) => {
                if matches!(rels, (Empty | Open, _, Empty | Blocked, Empty | Blocked)) {
                    if bt(b'J') { return true; }
                }
                if matches!(rels, (Empty | Blocked, _, Empty | Blocked, Empty | Open)) {
                    if bt(b'|') { return true; }
                }
                if matches!(rels, (Empty | Blocked, _, Empty | Open, Empty | Blocked)) {
                    if bt(b'L') { return true; }
                }
            }
            ( 0, -1) => {
                if matches!(rels, (Empty | Open, Empty | Blocked, Empty | Blocked, _)) {
                    if bt(b'7') { return true; }
                }
                if matches!(rels, (Empty | Blocked, Empty | Open, Empty | Blocked, _)) {
                    if bt(b'|') { return true; }
                }
                if matches!(rels, (Empty | Blocked, Empty | Blocked, Empty | Open, _)) {
                    if bt(b'F') { return true; }
                }
            }
            _ => panic!(),
        };

        //println!("backtracking");
        grid[pos] = b'.';
        false
    }

    let found = backtrack(&mut grid, start, dir, &static_paths, start, to_fill);

    _print_grid(&grid);

    assert!(found);

    let answer = cost_grid(&grid);

    assert_eq!(0, answer);
}