use aoc_common::{file_lines};

fn input() -> Vec<Vec<u8>> {
    file_lines("inputs/day04.txt").map(|l| l.into_bytes()).collect()
}

fn check_instruction(cand: &[u8], target: &[u8]) -> Option<Vec<u8>> {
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

#[test]
fn part1() {
    let mut total = 0;
    for s in input() {
        for i in 1 ..= s.len() {
            let cand = &s[0..i];
            if check_instruction(cand, &s).is_some() {
                total += i;
                break;
            }
        }
    }

    assert_eq!(8078, total);
}

#[test]
fn part2() {
    let s = input().into_iter().reduce(|mut acc, v| {
        acc.extend(v.into_iter());
        acc
    }).unwrap();

    let mut answer = 0;
    for i in 1..=s.len() {
        if check_instruction(&s[0..i], &s).is_some() {
            answer = i;
            break;
        }
    }

    assert_eq!(1857, answer);
}