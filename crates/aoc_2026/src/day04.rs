use aoc_common::{file_lines};

fn input() -> Vec<Vec<u8>> {
    file_lines("inputs/day04.txt").map(|l| l.into_bytes()).collect()
}

fn check_code(cand: &mut [u8], target: &[u8]) -> bool {
    let mut idx = 0;
    'outer: loop {
        for c in cand.iter_mut() {
            if idx == target.len() {
                break 'outer;
            }

            if *c != target[idx] {
                if *c == b'?' {
                    *c = target[idx];
                } else if target[idx] != b'?' {
                    return false;
                }
            }

            idx += 1;
        }
    }

    true
}

fn solve(codes: &[Vec<u8>]) -> usize {
    let mut buffer: Vec<u8> = Vec::new();
    codes.iter().map(|c| {
        buffer.resize(c.len(), 0);
        for i in 1 .. c.len() {
            buffer.clear();
            buffer.extend_from_slice(&c[0..i]);
            if check_code(&mut buffer, &c) {
                return i;
            }
        }

        c.len()
    }).sum()
}

#[test]
fn part1() {
    let answer = solve(&input());
    assert_eq!(8078, answer);
}

#[test]
fn part2() {
    let code = input().into_iter().flatten().collect();
    let answer = solve(&[code]);
    assert_eq!(1857, answer);
}