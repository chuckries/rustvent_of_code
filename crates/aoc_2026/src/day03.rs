
use aoc_common::{Grid2, Grid2Builder, Vec2i32};

fn input() -> (Grid2<u8>, Vec<Vec2i32>) {
    let mut points: Vec<Vec2i32> = Vec::new();
    let map: Grid2<_> = Grid2Builder::from_file_as_bytes("inputs/day03.txt");

    for (p, c) in map.enumerate() {
        if *c == b'#' {
            points.push(p.cast());
        }
    }

    (map, points)
}

#[test]
fn part1() {
    let (map, points) = input();

    let mut total = 0;
    for i in 0 .. points.len() - 1 {
        for j in i + 1 .. points.len() {
            let a = points[i];
            let b = points[j];

            if a.y != b.y {
                break;
            }

            let side = b.x - a.x;

            if a.y + side < map.height() as i32 {
                if map[(a.x, a.y + side)] == b'#' && map[(b.x, b.y + side)] == b'#' {
                    total += 1;
                }
            }
        }
    }

    assert_eq!(288, total);
}

#[test]
fn part2() {
    let (map, points) = input();

    let mut total = 0;
    for i in 0 .. points.len() - 1 {
        for j in i + 1 .. points.len() {
            let a = points[i];
            let b = points[j];

            if b.x <= a.x {
                continue;
            }

            let mut delta = b - a;
            delta.rotate_right();
            let c = b + delta;
            if !map.get(c).is_some_and(|c| *c == b'#') {
                continue;
            }

            delta.rotate_right();
            let d = c + delta;
            if !map.get(d).is_some_and(|c| *c == b'#') {
                continue;
            }
                
            total += 1;
        }
    }

    assert_eq!(1164, total);
}