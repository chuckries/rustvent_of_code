use std::collections::VecDeque;

use aoc_common::{Grid2, Grid2Builder, IteratorExt, Vec2i32};

type Map = Grid2;

fn input() -> Map {
    Grid2Builder::from_file("inputs/day23.txt")
}

#[test]
fn part1() {
    let map = input();

    let start = Vec2i32::new(1, 0);
    let dir = Vec2i32::unit_y();

    let target = Vec2i32::new(map.width() as i32 - 2, map.height() as i32 - 1);

    let mut queue: VecDeque<(Vec2i32, Vec2i32, usize)> = VecDeque::new();
    queue.push_back((start, dir, 0));

    let mut answer = 0;
    while let Some((p, dir, len)) = queue.pop_front() {       
        if p == target {
            if len > answer {
                answer = len;
            }
            continue;
        }

        for dir in [dir, dir.rotated_left(), dir.rotated_right()] {
            let adj = p + dir;

            let c = map[adj];
            if c == b'.' || 
                (c == b'<' && dir == -Vec2i32::unit_x()) ||
                (c == b'>' && dir == Vec2i32::unit_x()) ||
                (c == b'^' && dir == -Vec2i32::unit_y()) ||
                (c == b'v' && dir == Vec2i32::unit_y()) {
                    queue.push_back((adj, dir, len + 1));
                }
        }
    }

    assert_eq!(2246, answer);
}

#[test]
fn part2() {
    let mut input = input();
    for c in input.iter_mut() {
        if *c != b'#' {
            *c = b'.';
        }
    }
    let input = input;

    let start = Vec2i32::new(1, 0);
    let end = Vec2i32::new(input.width() as i32 - 2, input.height() as i32 - 1);

    let mut intersections: Vec<Vec2i32> = Vec::new();
    for (p, c) in input.enumerate() {
        if *c == b'.' {
            if input.adjacent(p).filter(|adj| **adj == b'.').count() > 2 {
                intersections.push(p.cast());
            }
        }
    }

    fn bfs(p: Vec2i32, map: &Map, intersections: &[Vec2i32]) -> Vec<(usize, i32)> {
        let bounds = map.dims().cast::<i32>();
        let mut queue: VecDeque<(Vec2i32, Vec2i32, usize)> = VecDeque::new();
        
        for (adj_p, adj) in map.adjacent_enumerate(p) {
            if *adj == b'.' {
                let adj = adj_p.cast();
                queue.push_back((adj, adj - p, 1));
            }
        }

        let mut edges: Vec<(usize, i32)> = Vec::new();
        while let Some((current, dir, len)) = queue.pop_front() {
            if let Some(idx) = intersections.iter().enumerate().find_map(|(idx, p)| {
                if *p == current {
                    Some(idx)
                } else {
                    None
                } 
            }) {
                edges.push((idx, len as i32));
            } else {
                for next_dir in [dir, dir.rotated_left(), dir.rotated_right()] {
                    let next = current + next_dir;
                    if next.is_in_bounds(bounds) && map[next] == b'.' {
                        queue.push_back((next, next_dir, len + 1));
                    }
                }
            }
        }

        edges
    }

    let edges = intersections.iter().map(|int| bfs(*int, &input, &intersections)).to_vec();

    let (start_idx, start_len) = bfs(start, &input, &intersections)[0];
    let (end_idx, end_len) = bfs(end, &input, &intersections)[0];

    fn dfs_max(start: usize, end: usize, graph: &Vec<Vec<(usize, i32)>>) -> i32 {
        let mut stack: Vec<(usize, u64, i32)> = Vec::new();
        stack.push((start, 1 << start, 0));
        let mut max = 0;

        while let Some((current, state, len)) = stack.pop() {
            if current == end {
                if len > max {
                    max = len;
                }
            } else {
                for (adj, delta) in graph[current].iter().cloned() {
                    let flag = 1 << adj;
                    if (state & flag) == 0 {
                        stack.push((adj, state | flag, len + delta));
                    }
                }
            }
        }

        max
    }

    let max = dfs_max(start_idx, end_idx, &edges);
    let answer = max + start_len + end_len;
    assert_eq!(6622, answer);
}