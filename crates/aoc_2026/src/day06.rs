use std::collections::{HashMap, HashSet};

use aoc_common::{Vec2i32, Vec2us, file_lines};

fn input() -> HashMap<usize, HashSet<usize>> {
    let mut graph: HashMap<usize, HashSet<usize>> = HashMap::new();
    for l in file_lines("inputs/day06.txt") {
        let mut split = l.split(['-', ',']);

        let src: usize = split.next().unwrap().parse().unwrap();
        for dst in split.map(|d| d.parse::<usize>().unwrap()) {
            graph.entry(src).or_default().insert(dst);
            graph.entry(dst).or_default().insert(src);
        }
    }

    graph
}

#[test]
fn part1() {
    let mut graph = input();
    let mut grid: Vec<Vec<usize>> = Vec::new();

    // find the first corner, just pick the first node that only has two edges
    let mut row: Vec<usize> = Vec::new();
    for (k, v) in graph.iter() {
        if v.len() == 2 {
            row.push(*k);
            break;
        }
    }

    // fill top row, looking for a node connected to the previous (left) node that has three edges. stop when we find ther corner
    let mut previous = row[0];
    while let Some(next) = graph[&previous].iter().copied().filter(|adj| matches!(graph[adj].len(), 2 | 3)).next() {
        row.push(next);

        graph.get_mut(&previous).unwrap().remove(&next);
        graph.get_mut(&next).unwrap().remove(&previous);

        // we hit a corner
        if graph[&next].len() == 1 { break; }

        previous = next;
    }

    let width = row.len();
    grid.push(row);

    let mut j = 1;
    'outer: loop {
        let mut row: Vec<usize> = Vec::with_capacity(width);
        for i in 0 .. width {
            let above_node = grid[j - 1][i];
            let above = graph.get_mut(&above_node).unwrap();
            if above.len() == 0 {
                break 'outer;
            }

            let current = above.drain().next().unwrap();
            row.push(current);
            graph.get_mut(&current).unwrap().remove(&above_node);

            if i > 0 {
                graph.get_mut(&current).unwrap().remove(&row[i - 1]);
                graph.get_mut(&row[i - 1]).unwrap().remove(&current);
            }
        }

        grid.push(row);
        j += 1;
    }

    let mid_col = &grid[grid.len() / 2];
    let answer = mid_col[mid_col.len() / 2];
    assert_eq!(1009, answer);
}

// as stated by problem
const EXPECTED_1: Vec2i32 = Vec2i32::new(47, 30);
const EXPECTED_DELTA_1_2: Vec2i32 = Vec2i32::new(47 - 29, 30 - 59);

#[test]
fn part2() {
    let mut graph = input();
    let mut grid: Vec<Vec<usize>> = Vec::new();

    // find the first corner, just pick the first node that only has two edges
    let mut row: Vec<usize> = Vec::new();
    for (k, v) in graph.iter() {
        if v.len() == 2 {
            row.push(*k);
            break;
        }
    }

    // fill top row, looking for a node connected to the previous (left) node that has three edges. stop when we find ther corner
    let mut previous = row[0];
    while let Some(next) = graph[&previous].iter().copied().filter(|adj| matches!(graph[adj].len(), 2 | 3)).next() {
        row.push(next);

        graph.get_mut(&previous).unwrap().remove(&next);
        graph.get_mut(&next).unwrap().remove(&previous);

        // we hit a corner
        if graph[&next].len() == 1 { break; }

        previous = next;
    }

    let width = row.len();
    grid.push(row);

    let mut j = 1;
    'outer: loop {
        let mut row: Vec<usize> = Vec::with_capacity(width);
        for i in 0 .. width {
            let above_node = grid[j - 1][i];
            let above = graph.get_mut(&above_node).unwrap();
            if above.len() == 0 {
                break 'outer;
            }

            let current = above.drain().next().unwrap();
            row.push(current);
            graph.get_mut(&current).unwrap().remove(&above_node);

            if i > 0 {
                graph.get_mut(&current).unwrap().remove(&row[i - 1]);
                graph.get_mut(&row[i - 1]).unwrap().remove(&current);
            }
        }

        grid.push(row);
        j += 1;
    }

    let mut pos_1 = Vec2us::zero();
    let mut pos_2 = Vec2us::zero();
    let mut pos_2026 = Vec2us::zero();

    for j in 0 .. grid.len() {
        for i in 0 .. grid[j].len() {
            match grid[j][i] {
                1 => pos_1 = (i, j).into(),
                2 => pos_2 = (i, j).into(),
                2026 => pos_2026 = (i, j).into(),
                _ => (),
            };
        }
    }

    let actual_delta_1_2: Vec2i32 = pos_1.cast() - pos_2.cast();
    let actual_delta_1_2026: Vec2i32 = pos_1.cast() - pos_2026.cast();

    let one_neg_one = Vec2i32::new(1, -1);
    let neg_one_one = Vec2i32::new(-1, 1);

    let expected_delta_1_2026 = if actual_delta_1_2 == EXPECTED_DELTA_1_2 {
        actual_delta_1_2026
    } else if actual_delta_1_2 == EXPECTED_DELTA_1_2.transpose() {
        actual_delta_1_2026.transpose()
    } else if actual_delta_1_2 == EXPECTED_DELTA_1_2 * -1 {
        actual_delta_1_2026 * -1
    } else if actual_delta_1_2 == EXPECTED_DELTA_1_2.transpose() * - 1 {
        actual_delta_1_2026.transpose() * - 1
    } else if actual_delta_1_2 == EXPECTED_DELTA_1_2 * one_neg_one {
        actual_delta_1_2026 * one_neg_one
    } else if actual_delta_1_2 == EXPECTED_DELTA_1_2 * neg_one_one {
        actual_delta_1_2026 * neg_one_one 
    } else if actual_delta_1_2 == (EXPECTED_DELTA_1_2 * one_neg_one).transpose() {
        (actual_delta_1_2026 * neg_one_one).transpose()
    } else if actual_delta_1_2 == (EXPECTED_DELTA_1_2 * neg_one_one).transpose() {
        (actual_delta_1_2026 * one_neg_one).transpose()
    } else {
        panic!();
    };

    let expected_2026 = EXPECTED_1 - expected_delta_1_2026;
    assert_eq!(expected_2026, Vec2i32::new(32, 40));
}