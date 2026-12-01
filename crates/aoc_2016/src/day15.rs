use std::collections::VecDeque;

use aoc_common::{Vec2i32};

const INPUT: &'static str = "bwnlcvfs";
const TARGET: Vec2i32 = Vec2i32::new(3, 3);
const BOUNDS: Vec2i32 = Vec2i32::new(4, 4);
const DIRS: [(Vec2i32, u8); 4] = [
    (Vec2i32::new( 0, -1), b'U'),
    (Vec2i32::new( 0,  1), b'D'),
    (Vec2i32::new(-1,  0), b'L'),
    (Vec2i32::new( 1,  0), b'R'),
];

struct State {
    path: Vec<u8>,
    pos: Vec2i32,
}

fn get_door_status(path: &[u8]) -> [bool; 4] {
    let mut context = md5::Context::new();
    context.consume(INPUT);
    context.consume(path);
    let hash = context.compute().0;

    [
        (hash[0] >> 4) > 10,
        (hash[0] & 0xf) > 10,
        (hash[1] >> 4) > 10,
        (hash[1] & 0xf) > 10,
    ]
}

#[test]
fn part1() {
    let mut queue: VecDeque<State> = VecDeque::new();
    queue.push_back(State { 
        path: Vec::new(),
        pos: (0, 0).into()
    });

    let mut answer = String::new();
    while let Some(current) = queue.pop_front() {
        if current.pos == TARGET {
            answer = String::from_utf8(current.path).unwrap();
            break;
        }

        let door_status = get_door_status(&current.path);
        for (dir, open) in DIRS.iter().zip(door_status) {
            if open {
                let pos = current.pos + dir.0;
                if pos.is_in_bounds(BOUNDS) {
                    let mut path = current.path.clone();
                    path.push(dir.1);
                    queue.push_back(State {
                        pos,
                        path
                    });
                }
            }
        }
    }

    assert_eq!("DDURRLRRDD", answer);
}

#[test]
fn part2() {
    fn backtrack(pos: Vec2i32, path: &mut Vec<u8>, len: usize, max: &mut usize) {
        if pos == TARGET {
            if len > *max {
                *max = len;
            }
            return;
        }

        let door_status = get_door_status(path);
        for i in 0..4 {
            if door_status[i] {
                let dir = DIRS[i];
                let cand = pos + dir.0;
                if cand.is_in_bounds(BOUNDS) {
                    path.push(dir.1);
                    backtrack(cand, path, len + 1, max);
                    path.pop();
                }
            }
        }
    }

    let mut path = Vec::new();
    let mut max = 0;
    backtrack((0, 0).into(), &mut path, 0, &mut max);

    assert_eq!(436, max);
}