use std::collections::HashSet;

use aoc_common::{Grid2, Grid2Builder, Vec2i32};

#[derive(Clone, Copy)]
struct Cart {
    pos: Vec2i32,
    dir: Vec2i32,
    turn: usize,
}

impl Cart {
    fn new(pos: Vec2i32, dir: Vec2i32) -> Self {
        Self {
            pos,
            dir,
            turn: 0,
        }
    }

    fn tick(&mut self, map: &Grid2<u8>) {
        let next_pos = self.pos + self.dir;
        let c = map[next_pos];

        let next_dir = match (self.dir.into(), c) {
            ((0, 1), b'/') | ((-1, 0), b'\\') | ((0, -1), b'/') | ((1, 0), b'\\') => self.dir.rotated_right(),
            ((0, 1), b'\\') | ((-1, 0), b'/') | ((0, -1), b'\\') | ((1, 0), b'/') => self.dir.rotated_left(),
            (_, b'+') => {
                let turn = self.turn;
                self.turn = (self.turn + 1) % 3;
                match turn {
                    0 => self.dir.rotated_left(),
                    1 => self.dir,
                    2 => self.dir.rotated_right(),
                    _ => panic!(),
                }
            }
            (_, b'-') | (_, b'|') => self.dir,
            _ => panic!("oob"),
        };

        self.pos = next_pos;
        self.dir = next_dir;
    }
}

fn input() -> (Grid2<u8>, Vec<Cart>) {
    let mut grid = Grid2Builder::from_file_as_bytes("inputs/day13.txt");
    let mut carts: Vec<Cart> = Vec::new();

    for p in grid.dims().cast::<i32>().iter() {
        let c = grid[p];

        match c {
            b'>' => {
                carts.push(Cart::new(p, Vec2i32::unit_x()));
                grid[p] = b'-';
            }
            b'<' => {
                carts.push(Cart::new(p, -Vec2i32::unit_x()));
                grid[p] = b'-';
            }
            b'^' => {
                carts.push(Cart::new(p, -Vec2i32::unit_y()));
                grid[p] = b'|';
            }
            b'v' => {
                carts.push(Cart::new(p, Vec2i32::unit_y()));
                grid[p] = b'|';
            }
            _ => (),
        };
    }

    (grid, carts)
}

#[test]
fn part1() {
    let (map, mut carts) = input();

    let mut positions: HashSet<Vec2i32> = HashSet::new();
    let answer;
    'outer: loop {
        carts.sort_by_key(|c| c.pos);

        for cart in carts.iter_mut() {
            positions.remove(&cart.pos);
            cart.tick(&map);
            if !positions.insert(cart.pos) {
                answer = cart.pos;
                break 'outer;
            }
        }
    }

    assert_eq!(Vec2i32::new(119, 41), answer);
}

#[test]
fn part2() {
    let (map, carts) = input();
    let mut carts: Vec<Option<Cart>> = carts.into_iter().map(|c| Some(c)).collect();
    let mut count = carts.len();

    let answer;
    loop {
        if count == 1 {
            answer = carts.iter().filter_map(|c| *c).next().unwrap().pos;
            break;
        }

        carts.sort_by_key(|p| p.and_then(|c| Some(c.pos)));

        for i in carts.len() - count .. carts.len() {
            if let Some(c) = &mut carts[i] {
                c.tick(&map);
            }

            for j in carts.len() - count .. carts.len() {
                if i != j {
                    if let (Some(carti), Some(cartj)) = (carts[i], carts[j]) {
                        if carti.pos == cartj.pos {
                            carts[i] = None;
                            carts[j] = None;
                            count -= 2;
                        }
                    }
                }
            }
        }
    }

    assert_eq!(Vec2i32::new(45, 136), answer);
}