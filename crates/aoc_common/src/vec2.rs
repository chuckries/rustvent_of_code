use std::{cmp::Ordering, fmt::Debug, iter::{FusedIterator, Sum}, ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign}, str::FromStr};
use num_traits::{PrimInt, Signed};

pub type Vec2us = Vec2<usize>;
pub type Vec2u8 = Vec2<u8>;
pub type Vec2u16 = Vec2<u16>;
pub type Vec2u32 = Vec2<u32>;
pub type Vec2u64 = Vec2<u64>;
pub type Vec2u128 = Vec2<u128>;
pub type Vec2is = Vec2<isize>;
pub type Vec2i8 = Vec2<i8>;
pub type Vec2i16 = Vec2<i16>;
pub type Vec2i32 = Vec2<i32>;
pub type Vec2i64 = Vec2<i64>;
pub type Vec2i128 = Vec2<i128>;

#[derive(Copy, Clone, PartialEq, Eq, Hash, Default, Debug)]
pub struct Vec2<T> {
    pub x: T,
    pub y: T,
}

impl<T: PrimInt> Vec2<T> {
    pub const fn new(x: T, y: T) -> Self {
        Self { x, y }
    }

    pub fn zero() -> Self {
        Self { x: T::zero(), y: T::zero() }
    }

    pub fn one() -> Self {
        Self { x: T::one(), y: T::one() }
    }

    pub fn unit_x() -> Self {
        Self { x: T::one(), y: T::zero() }
    }
    
    pub fn unit_y() -> Self {
        Self { x: T::zero(), y: T::one() }
    }

    pub fn is_zero(&self) -> bool {
        self.x == T::zero() && self.y == T::zero()
    }

    pub fn is_in_bounds(&self, bounds: Self) -> bool {
        self.x >= T::zero() && self.x < bounds.x && self.y >= T::zero() && self.y < bounds.y
    }

    pub fn adjacent(&self) -> AdjIter<T> {
        AdjIter::new(*self)
    }

    pub fn adjacent_non_negative(&self) -> impl Iterator<Item = Self> {
        let mut adj = Vec::with_capacity(4);

        if self.x > T::zero() { adj.push(Self { x: self.x - T::one(), y: self.y            }) }
                                adj.push(Self { x: self.x + T::one(), y: self.y            });
        if self.y > T::zero() { adj.push(Self { x: self.x           , y: self.y - T::one() }) }
                                adj.push(Self { x: self.x           , y: self.y + T::one() });

        adj.into_iter()
    }

    pub fn adjacent_bounded(&self, bounds: &Self) -> AdjBoundIter<T> {
        AdjBoundIter::new(*self, *bounds)
    }

    pub fn surrounding_unbounded(&self) -> SurrIter<T> {
        SurrIter::new(*self)
    }

    pub fn surrouding_bounded(&self, bounds: &Self) -> SurrBoundIter<T> {
        SurrBoundIter::new(*self, *bounds)
    }

    pub fn bounds_from_zero_inclusive<I: Iterator<Item = Self>>(it: I) -> Self {
        let mut bounds = Self::zero();

        for i in it {
            if i.x > bounds.x {
                bounds.x = i.x;
            }
            if i.y > bounds.y {
                bounds.y = i.y;
            }
        }

        bounds
    }

    pub fn diags(&self) -> DiagIter<T> {
        DiagIter::new(*self)
    }

    pub fn bounds_from_zero_exclusive<I: Iterator<Item = Self>>(it: I) -> Self {
        Self::bounds_from_zero_inclusive(it) + Self { x: T::one(), y: T::one() }
    }

    pub fn max_value() -> Self {
        Self { x: T::max_value(), y: T::max_value() }
    }

    pub fn min_value() -> Self {
        Self { x: T::min_value(), y: T::min_value() }
    }

    pub fn cast<U: PrimInt>(&self) -> Vec2<U> {
        Vec2 { x: U::from(self.x).unwrap(), y: U::from(self.y).unwrap() }
    }

    /// returns an iterator that yields every point in the square defined by 
    /// self and p1 (inclusive). Order will be top left to bottom right, regardless
    /// of the the two points provided
    pub fn area(&self, p1: Self) -> Iter<T> {
        let mut min = *self;
        let mut max = p1;

        if min.x > max.x {
            (min.x, max.x) = (max.x, min.x);
        }

        if min.y > max.y {
            (min.y, max.y) = (max.y, min.y);
        }

        Iter::new(min, max + Self::one())
    }

    /// return an iterator that yields every point in the square between (0, 0) and the 
    /// self (exclusive). Only yields points in the first quadrant.
    pub fn iter(&self) -> Iter<T> {
        Iter::new(Self::zero(), *self)
    }

    // sorts top to bottom, left to right for standard grid coords
    pub fn grid_ordering(&self, rhs: &Self) -> Ordering {
        let mut ord = self.y.cmp(&rhs.y);
        if ord == Ordering::Equal {
            ord = self.x.cmp(&rhs.x);
        }
        ord
    }

    pub fn north_of(&self) -> Self {
        Self {
            x: self.x,
            y: self.y - T::one()
        }
    }

    pub fn south_of(&self) -> Self {
        Self {
            x: self.x,
            y: self.y + T::one()
        }
    }

    pub fn west_of(&self) -> Self {
        Self {
            x: self.x - T::one(),
            y: self.y,
        }
    }

    pub fn east_of(&self) -> Self {
        Self {
            x: self.x + T::one(),
            y: self.y,
        }
    }

    pub fn north_east_of(&self) -> Self {
        Self {
            x: self.x - T::one(),
            y: self.y - T::one(),
        }
    }

    pub fn north_west_of(&self) -> Self {
        Self {
            x: self.x + T::one(),
            y: self.y - T::one(),
        }
    }

    pub fn south_east_of(&self) -> Self {
        Self {
            x: self.x - T::one(),
            y: self.y + T::one(),
        }
    }

    pub fn south_west_of(&self) -> Self {
        Self {
            x: self.x + T::one(),
            y: self.y + T::one(),
        }
    }

    pub fn north_by(&self, dist: T) -> Self {
        Self {
            x: self.x,
            y: self.y - dist,
        }
    }

    pub fn south_by(&self, dist: T) -> Self {
        Self {
            x: self.x,
            y: self.y + dist,
        }
    }

    pub fn west_by(&self, dist: T) -> Self {
        Self {
            x: self.x - dist,
            y: self.y,
        }
    }

    pub fn east_by(&self, dist: T) -> Self {
        Self {
            x: self.x + dist,
            y: self.y,
        }
    }

    #[must_use]
    pub fn transpose(&self) -> Self {
        return Self { x: self.y, y: self.x }
    }
}

impl<T: PrimInt> PartialOrd for Vec2<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        let mut ord = self.y.cmp(&other.y);
        if ord == Ordering::Equal {
            ord = self.x.cmp(&other.x);
        }
        Some(ord)
    }
}

impl<T: PrimInt> Ord for Vec2<T> {
    fn cmp(&self, other: &Self) -> Ordering {
                let mut ord = self.y.cmp(&other.y);
        if ord == Ordering::Equal {
            ord = self.x.cmp(&other.x);
        }
        ord
    }
}

impl<T: PrimInt + FromStr> Vec2<T> 
where
    <T as FromStr>::Err: Debug
{
    pub fn from_split<S: AsRef<str>>(s: S, p: &str) -> Self {
        s.as_ref().split(p).map(|s| s.parse::<T>().unwrap()).collect()
    }

    pub fn from_split_comma<S: AsRef<str>>(s: S) -> Self {
        s.as_ref().split(',').map(|s| s.parse().unwrap()).collect()
    }
}

impl<T:PrimInt + Signed> Vec2<T> {
    pub fn abs(&self) -> Self {
        Self {
            x: self.x.abs(),
            y: self.y.abs()
        }
    }

    pub fn abs_sub(&self, other: Self) -> Self {
        Self {
            x: self.x.abs_sub(&other.x),
            y: self.y.abs_sub(&other.y),
        }
    }

    pub fn signum(&self) -> Self {
        Self { x: self.x.signum(), y: self.y.signum() }
    }

    pub fn unit_dirs() -> impl Iterator<Item = Self> {
        Self::zero().adjacent().into_iter()
    }

    pub fn unit_dirs_and_diags() -> impl Iterator<Item = Self> {
        Self::zero().surrounding_unbounded().into_iter()
    }
}

impl<T: PrimInt + FromStr> Vec2<T>
where 
    <T as FromStr>::Err: Debug
{
    pub fn parse<S: AsRef<str>>(x: S, y: S) -> Self {
        Self {
            x: x.as_ref().parse::<T>().unwrap(),
            y: y.as_ref().parse::<T>().unwrap()
        }
    }
}

macro_rules! manhattan_unsigned {
    ($unsigned:ty) => {
        impl Vec2<$unsigned> {
            pub fn abs_diff(&self, other: Self) -> Self {
                Self {
                    x: self.x.abs_diff(other.x),
                    y: self.y.abs_diff(other.y),
                }
            }

            pub fn manhattan(&self) -> $unsigned {
                self.x + self.y
            }

            pub fn manhattan_from(&self, other: Self) -> $unsigned {
                <$unsigned>::abs_diff(self.x, other.x) + <$unsigned>::abs_diff(self.y, other.y)
            }
        }
    };
}

macro_rules! manhattan_signed {
    ($signed:ty) => {
        impl Vec2<$signed> {
            pub fn manhattan(&self) -> $signed {
                <$signed>::abs(self.x) + <$signed>::abs(self.y)
            }

            pub fn manhattan_from(&self, other: Self) -> $signed {
                <$signed>::abs(self.x - other.x) + <$signed>::abs(self.y - other.y)
            }
        }
    };
}

manhattan_unsigned!(usize);
manhattan_unsigned!(u8);
manhattan_unsigned!(u16);
manhattan_unsigned!(u32);
manhattan_unsigned!(u64);
manhattan_unsigned!(u128);
manhattan_signed!(isize);
manhattan_signed!(i8);
manhattan_signed!(i16);
manhattan_signed!(i32);
manhattan_signed!(i64);
manhattan_signed!(i128);

impl <T: PrimInt + std::fmt::Display> std::fmt::Display for Vec2<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl <T: PrimInt + Neg<Output = T>> Vec2<T> {
    #[must_use]
    pub fn rotated_left(&self) -> Self {
        Self { x: self.y, y: -self.x }
    }

    #[must_use]
    pub fn rotated_right(&self) -> Self {
        Self { x: -self.y, y: self. x }
    }

    pub fn rotate_left(&mut self) {
        (self.x, self.y) = (self.y, -self.x);
    }

    pub fn rotate_right(&mut self) {
        (self.x, self.y) = (-self.y, self.x);
    }
}

impl<T: PrimInt + Neg<Output = T>> Neg for Vec2<T> {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self { x: -self.x, y: -self.y }
    }
}

impl <T: PrimInt> Add for Vec2<T> {
    type Output = Vec2<T>;

    fn add(self, rhs: Self) -> Self::Output {
        Self { x: self.x + rhs.x, y: self.y + rhs.y }
    }
}

impl <T: PrimInt> Add for &Vec2<T> {
    type Output = Vec2<T>;

    fn add(self, rhs: Self) -> Self::Output {
        Vec2 { x: self.x + rhs.x, y: self.y + rhs.y }
    }
}

impl <T: PrimInt> Add<&Self> for Vec2<T> {
    type Output = Vec2<T>;

    fn add(self, rhs: &Self) -> Self::Output {
        Vec2 { x: self.x + rhs.x, y: self.y + rhs.y }
    }
}

impl <T: PrimInt> Add<&Self> for &Vec2<T> {
    type Output = Vec2<T>;

    fn add(self, rhs: &Self) -> Self::Output {
        Vec2 { x: self.x + rhs.x, y: self.y + rhs.y }
    }
}

impl <T: PrimInt> AddAssign for Vec2<T> {
    fn add_assign(&mut self, rhs: Self) {
        self.x = self.x + rhs.x;
        self.y = self.y + rhs.y;
    }
}

impl <T: PrimInt> AddAssign for &mut Vec2<T> {
    fn add_assign(&mut self, rhs: Self) {
        self.x = self.x + rhs.x;
        self.y = self.y + rhs.y;
    }
}

impl <T: PrimInt> AddAssign<&Self> for Vec2<T> {
    fn add_assign(&mut self, rhs: &Self) {
        self.x = self.x + rhs.x;
        self.y = self.y + rhs.y;
    }
}

impl <T: PrimInt> AddAssign<&Self> for &mut Vec2<T> {
    fn add_assign(&mut self, rhs: &Self) {
        self.x = self.x + rhs.x;
        self.y = self.y + rhs.y;
    }
}

impl <T: PrimInt> Sub for Vec2<T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self { x: self.x - rhs.x, y: self.y - rhs.y }
    }
}

impl <T: PrimInt> SubAssign for Vec2<T> {
    fn sub_assign(&mut self, rhs: Self) {
        self.x = self.x - rhs.x;
        self.y = self.y - rhs.y;
    }
}

impl <T: PrimInt> Mul<T> for Vec2<T> {
    type Output = Self;

    fn mul(self, rhs: T) -> Self::Output {
        Self { x: self.x * rhs, y: self.y * rhs }
    }
}

impl <T: PrimInt> MulAssign<T> for Vec2<T> {
    fn mul_assign(&mut self, rhs: T) {
        self.x = self.x * rhs;
        self.y = self.y * rhs;
    }
}

impl <T: PrimInt> Mul<Vec2<T>> for Vec2<T> {
    type Output = Self;

    fn mul(self, rhs: Vec2<T>) -> Self::Output {
        Self { x: self.x * rhs.x, y: self.y * rhs.y }
    }
}

impl <T: PrimInt> Div<T> for Vec2<T> {
    type Output = Self;

    fn div(self, rhs: T) -> Self::Output {
        Self { x: self.x / rhs, y: self.y / rhs }
    }
}

impl <T: PrimInt> DivAssign<T> for Vec2<T> {
    fn div_assign(&mut self, rhs: T) {
        self.x = self.x / rhs;
        self.y = self.y / rhs;
    }
}

impl<T: PrimInt> Sum for Vec2<T> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::zero(), |acc, v| acc + v)
    }
}

impl<'a, T: PrimInt> Sum<&'a Self> for Vec2<T> {
    fn sum<I: Iterator<Item = &'a Self>>(iter: I) -> Self {
        iter.fold(Self::zero(), |acc, v| acc + v)
    }
}

impl<T: PrimInt> From<(T, T)> for Vec2<T> {
    fn from(v: (T, T)) -> Self {
        Vec2 { x: v.0, y: v.1 }
    }
}

impl<T: PrimInt> From<Vec2<T>> for (T, T) {
    fn from(v: Vec2<T>) -> Self {
        (v.x, v.y)
    }
}

impl<T: PrimInt> FromIterator<T> for Vec2<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut iter = iter.into_iter();
        Self {
            x: iter.next().unwrap(),
            y: iter.next().unwrap(),
        }
    }
}
pub struct Iter<T: PrimInt> {
    x_start: T,
    x_end: T,
    front: Vec2<T>,
    back: Vec2<T>,
}

impl<T: PrimInt> Iter<T> {
    fn new(start: Vec2<T>, end: Vec2<T>) -> Self {
        if start.x >= end.x || start.y >= end.y {
            panic!();
        }

        Self {
            x_start: start.x,
            x_end: end.x,
            front: start,
            back: Vec2::new(start.x, end.y),
        }
    }
}

impl<T: PrimInt> Iterator for Iter<T> {
    type Item = Vec2<T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.front == self.back {
            return None;
        }

        let p = self.front;
        self.front.x = self.front.x + T::one();
        if self.front.x == self.x_end {
            self.front.y = self.front.y + T::one();
            self.front.x = self.x_start;
        }

        Some(p)
    }
}

#[cfg(test)]
mod test {
    use crate::Vec2us;

    #[test]
    fn test() {
        for p in Vec2us::new(3, 2).iter().rev() {
            println!("{}", p);
        }
    }
}

impl<T:  PrimInt> DoubleEndedIterator for Iter<T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.front == self.back {
            return None;
        }

        if self.back.x == self.x_start {
            self.back.y = self.back.y - T::one();
            self.back.x = self.x_end;
        }
        self.back.x = self.back.x - T::one();

        Some(self.back)
    }
}

impl<T: PrimInt> FusedIterator for Iter<T> { }

pub struct AdjIter<T>
{
    p: Vec2<T>,
    state: usize,
}

impl<T> AdjIter<T>
{
    fn new(p: Vec2<T>) -> Self {
        Self {
            p,
            state: 0
        }
    }
}

impl<T: PrimInt> Iterator for AdjIter<T> {
    type Item = Vec2<T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.state > 3 {
            return None;
        }

        let state = self.state;
        self.state = state + 1;
        match state {
            0 => Some(Vec2 { x: self.p.x - T::one(), y: self.p.y            }),
            1 => Some(Vec2 { x: self.p.x + T::one(), y: self.p.y            }),
            2 => Some(Vec2 { x: self.p.x           , y: self.p.y - T::one() }),
            3 => Some(Vec2 { x: self.p.x           , y: self.p.y + T::one() }),
            _ => panic!(),
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (4 - self.state, Some(4 - self.state))
    }
}

impl<T: PrimInt> ExactSizeIterator for AdjIter<T> { }

pub struct AdjBoundIter<T> {
    p: Vec2<T>,
    b: Vec2<T>,
    state: usize,
}

impl<T> AdjBoundIter<T> {
    fn new(p: Vec2<T>, b: Vec2<T>) -> Self {
        Self {
            p,
            b,
            state: 0,
        }
    }
}

impl<T: PrimInt> Iterator for AdjBoundIter<T> {
    type Item = Vec2<T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.state > 3 {
            return None;
        }

        let mut state = self.state;
        while state < 4 {
            match state {
                0 if self.p.x > T:: zero() => break,
                1 if self.p.x < self.b.x - T::one() => break,
                2 if self.p.y > T::zero() => break,
                3 if self.p.y < self.b.y - T::one() => break,
                _ => state += 1,
            }
        }

        self.state = state + 1;

        match state {
            0 => Some(Vec2 { x: self.p.x - T::one(), y: self.p.y            }),
            1 => Some(Vec2 { x: self.p.x + T::one(), y: self.p.y            }),
            2 => Some(Vec2 { x: self.p.x           , y: self.p.y - T::one() }),
            3 => Some(Vec2 { x: self.p.x           , y: self.p.y + T::one() }),
            _ => None,
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(8 - self.state))
    }
}

pub struct DiagIter<T>
{
    p: Vec2<T>,
    state: usize,
}

impl<T> DiagIter<T>
{
    fn new(p: Vec2<T>) -> Self {
        Self {
            p,
            state: 0
        }
    }
}

impl<T: PrimInt> Iterator for DiagIter<T> {
    type Item = Vec2<T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.state > 3 {
            return None;
        }

        let state = self.state;
        self.state = state + 1;
        match state {
            0 => Some(Vec2 { x: self.p.x - T::one(), y: self.p.y - T::one() }),
            1 => Some(Vec2 { x: self.p.x + T::one(), y: self.p.y - T::one() }),
            2 => Some(Vec2 { x: self.p.x - T::one(), y: self.p.y + T::one() }),
            3 => Some(Vec2 { x: self.p.x + T::one(), y: self.p.y + T::one() }),
            _ => panic!(),
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (4 - self.state, Some(4 - self.state))
    }
}

impl<T: PrimInt> ExactSizeIterator for DiagIter<T> { }

pub struct SurrIter<T>
{
    p: Vec2<T>,
    state: usize,
}

impl<T> SurrIter<T>
{
    fn new(p: Vec2<T>) -> Self {
        Self {
            p,
            state: 0,
        }
    }
}

impl <T: PrimInt> Iterator for SurrIter<T> {
    type Item = Vec2<T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.state > 7 {
            return None;
        }

        let state = self.state;
        self.state = state + 1;
        match state {
            0 => Some(Vec2 { x: self.p.x - T::one(), y: self.p.y - T::one() }),
            1 => Some(Vec2 { x: self.p.x - T::one(), y: self.p.y            }),
            2 => Some(Vec2 { x: self.p.x - T::one(), y: self.p.y + T::one() }),
            3 => Some(Vec2 { x: self.p.x           , y: self.p.y - T::one() }),
            4 => Some(Vec2 { x: self.p.x           , y: self.p.y + T::one() }),
            5 => Some(Vec2 { x: self.p.x + T::one(), y: self.p.y - T::one() }),
            6 => Some(Vec2 { x: self.p.x + T::one(), y: self.p.y            }),
            7 => Some(Vec2 { x: self.p.x + T::one(), y: self.p.y + T::one() }),
            _ => panic!(),
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (8 - self.state, Some(8 - self.state))
    }
}

impl<T:PrimInt> ExactSizeIterator for SurrIter<T> { }

pub struct SurrBoundIter<T> {
    p: Vec2<T>,
    b: Vec2<T>,
    state: usize,
}

impl<T> SurrBoundIter<T> {
    fn new(p: Vec2<T>, b: Vec2<T>) -> Self {
        Self {
            p,
            b,
            state: 0,
        }
    }
}

impl<T: PrimInt> Iterator for SurrBoundIter<T> {
    type Item = Vec2<T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.state > 7 {
            return None;
        }

        let mut state = self.state;
        while state < 8 {
            match state {
                0 if self.p.x > T::zero() && self.p.y > T::zero()                       => break,
                1 if self.p.x > T::zero()                                               => break,
                2 if self.p.x > T::zero() && self.p.y < self.b.y - T::one()             => break,
                3 if self.p.y > T::zero()                                               => break,
                4 if self.p.y < self.b.y - T::one()                                     => break,
                5 if self.p.x < self.b.x - T::one() && self.p.y > T::zero()             => break,
                6 if self.p.x < self.b.x - T::one()                                     => break,
                7 if self.p.x < self.b.x - T::one() && self.p.y < self.b.y - T::one()   => break,
                _ => state += 1,
            }
        }

        self.state = state + 1;

        match state {
            0 => Some(Vec2 { x: self.p.x - T::one(), y: self.p.y - T::one() }),
            1 => Some(Vec2 { x: self.p.x - T::one(), y: self.p.y            }),
            2 => Some(Vec2 { x: self.p.x - T::one(), y: self.p.y + T::one() }),
            3 => Some(Vec2 { x: self.p.x           , y: self.p.y - T::one() }),
            4 => Some(Vec2 { x: self.p.x           , y: self.p.y + T::one() }),
            5 => Some(Vec2 { x: self.p.x + T::one(), y: self.p.y - T::one() }),
            6 => Some(Vec2 { x: self.p.x + T::one(), y: self.p.y            }),
            7 => Some(Vec2 { x: self.p.x + T::one(), y: self.p.y + T::one() }),
            _ => None,
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(8 - self.state))
    }
}