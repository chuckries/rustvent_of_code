use aoc_common::{IteratorExt, file_lines};

fn input() -> (String, usize, usize) {
    let mut lines = file_lines("inputs/day08.txt");
    let seed = lines.next().unwrap().split_ascii_whitespace().skip(1).next().unwrap().to_string();
    let start = lines.next().unwrap().split_ascii_whitespace().skip(2).next().unwrap().parse().unwrap();
    let length = lines.next().unwrap().split_ascii_whitespace().skip(2).next().unwrap().parse().unwrap();

    (seed, start, length)
}

#[test]
fn part1() {
    let (seed, start, length) = input();

    let mut n = 0;
    let mut string = seed.into_bytes();

    'outer: loop {
        for i in (n .. n + n + 1).rev() {
            string.push(string[i]);
            if string.len() == start + length {
                break 'outer;
            }
        }
        n += 1;
    }

    let answer = String::from_utf8(string[start - 1 .. start + length - 1].to_vec()).unwrap();
    assert_eq!("dfkhtpfbdhtpvkpf", answer);
}

#[test]
fn part2() {
    fn n_to_start_idx(n: usize) -> usize {
        (n * (n - 1)) / 2
    }

    // this is the result of solving ((n * (n - 1)) / 2 ) <= idx (or close to that, I played with the inequality/ceil/floor until it did what I wanted)
    fn idx_to_n(idx: usize) -> usize {
        f64::floor((1.0 + f64::sqrt(1.0 + 8.0 * idx as f64)) / 2.0) as usize
    }

    let (seed, start, length) = input();
    let start = start + 100000000000000;
    let seed = seed.into_bytes();

    let mut answer: Vec<u8> = Vec::with_capacity(length);
    for mut idx in start - 1 .. start + length - 1 {
        while idx >= seed.len() {
            let n = idx_to_n(idx - seed.len());
            let start_idx = n_to_start_idx(n) + seed.len();
            let delta = idx - start_idx;
            idx = n - 1 + n - 1 - delta;
        }

        answer.push(seed[idx]);
    }

    let answer = String::from_utf8(answer).unwrap();
    assert_eq!("kfpvdhtpvkbdhtfp", answer);
}