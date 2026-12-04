use aoc_common::{Grid2, Grid2Builder, Vec2us};

fn input() -> Grid2<u8> {
    Grid2Builder::from_file_as_bytes("inputs/day04.txt")
}

fn find_available(map: &Grid2<u8>) -> Vec<Vec2us> {
        map.enumerate().filter_map(|(p, c)| {
        if *c == b'@' {
            let count = map.surrounding(p).filter(|c| **c == b'@').count();
            if count < 4 {
                return Some(p);
            }
        }
        None
    }).collect()
}

#[test]
fn part1() {
    let map = input();
    let answer = find_available(&map).len();
    assert_eq!(1435, answer);
}

#[test]
fn part2() {
    let mut map = input();
    let mut total = 0;
    loop {
        let available = find_available(&map);
        if available.is_empty() {
            break;
        }
        total += available.len();
        for p in available {
            map[p] = b'.';
        }
    }

    assert_eq!(8623, total);
}