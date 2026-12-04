use std::cell::Cell;

use aoc_common::{file_lines, IdMap, IteratorExt};

#[derive(Clone, Copy, Default)]
enum Op {
    #[default]
    And,
    Or,
    Xor,
}

#[derive(Default)]
struct Signal {
    cached: Cell<Option<bool>>,
    a: usize,
    b: usize,
    op: Op,
}

impl Signal {
    fn from_value(val: bool) -> Self {
        Self {
            cached: Cell::new(Some(val)),
            a: 0,
            b: 0,
            op: Op::And
        }
    }

    fn from_gate(a: usize, b: usize, op: Op) -> Self {
        Self {
            cached: Cell::new(None),
            a,
            b,
            op
        }
    }

    fn resolve(&self, wires: &[Signal]) -> bool {
        if let Some(cached) = self.cached.get() {
            return cached;
        }

        let a = wires[self.a].resolve(wires);
        let b = wires[self.b].resolve(wires);
        let val = match self.op {
            Op::And => a && b,
            Op::Or => a || b,
            Op::Xor => a ^ b,
        };
        //self.cached.set(Some(val));
        val
    }
}

fn input() -> (IdMap, Vec<Signal>) {
    let mut lines = file_lines("inputs/day24.txt");

    let mut id_map = IdMap::new();
    let mut signals: Vec<Signal> = Vec::new();
    loop {
        let line = lines.next().unwrap();
        if line.is_empty() { break; }

        let mut split = line.split(": ");
        let name = split.next().unwrap();
        let val = split.next().unwrap();

        id_map.get_or_insert(name);
        signals.push(Signal::from_value(val == "1"));
    }

    for line in lines {
        let mut split = line.split(' ');
        let a = split.next().unwrap();
        let op = split.next().unwrap();
        let b = split.next().unwrap();
        split.next().unwrap();
        let c = split.next().unwrap();

        let a = id_map.get_or_insert(a);
        if a == signals.len() {
            signals.push(Signal::default());
        }

        let b = id_map.get_or_insert(b);
        if b == signals.len() {
            signals.push(Signal::default());
        }

        let c = id_map.get_or_insert(c);
        if c == signals.len() {
            signals.push(Signal::default());
        }

        let op = match op {
            "AND" => Op::And,
            "OR" => Op::Or,
            "XOR" => Op::Xor,
            _ => panic!()
        };

        signals[c] = Signal::from_gate(a, b, op);
    }

    (id_map, signals)
}

#[test]
fn part1() {
    let (id_map, signals) = input();

    let zs = id_map.iter().filter(|(name, _)| name.starts_with("z")).sorted_by_key(|(name, _)| *name).map(|(_, idx)| {
        signals[*idx].resolve(&signals)
    }).to_vec();

    let mut num: u64 = 0;
    let mut bit = 1;
    for z in zs {
        if z {
            num |= bit;
        }
        bit <<= 1;
    }

    assert_eq!(num, 55730288838374);
}