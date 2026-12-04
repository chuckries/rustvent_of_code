use aoc_common::{file_lines};

fn input() -> Vec<Vec<u8>> {
    file_lines("inputs/day04.txt").map(|l| l.into_bytes()).collect()
}

fn check_code(cand: &[u8], target: &[u8]) -> Option<Vec<u8>> {
    let mut cand = cand.to_vec();
    let mut idx = 0;
    'outer: loop {
        for c in cand.iter_mut() {
            if idx == target.len() {
                break 'outer;
            }

            if *c != target[idx] {
                if *c == b'?' {
                    *c = target[idx]
                } else if target[idx] != b'?' {
                    return None
                }
            }

            idx += 1;
        }
    }

    Some(cand)
}

fn solve(codes: &[Vec<u8>]) -> usize {
    codes.iter().map(|c| {
        for i in 1 .. c.len() {
            if check_code(&c[0..i], &c).is_some() {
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