use aoc_common::file_lines;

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

struct Portion {
    string_idx: usize,
    len: usize,
}

#[test]
fn part2() {
    let (seed, start, length) = input();
    let start = start + 100000000000000;
    let seed = seed.into_bytes();

    let mut len = seed.len();
    let mut n = 0;
    let mut portions: Vec<Portion> = Vec::new();

    while len < start + length {
        portions.push(Portion { string_idx: len, len: n + 1 });
        len += n + 1;
        n += 1;
    }

    let mut password: Vec<u8> = Vec::new();
    for i in start - 1 .. start + length - 1 {
        let mut target_idx = i;
        loop {
            if target_idx < seed.len() {
                password.push(seed[target_idx]);
                break;
            }

            for portion in portions.iter() {
                if target_idx >= portion.string_idx && target_idx < portion.string_idx + portion.len {
                    let delta = target_idx - portion.string_idx;
                    let originating_idx = portion.len - 1;
                    target_idx = originating_idx + portion.len - delta - 1;
                    break;
                }
            }
        }
    }

    let answer = String::from_utf8(password).unwrap();
    assert_eq!("kfpvdhtpvkbdhtfp", answer);
}