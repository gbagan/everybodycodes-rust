use crate::util::math::*;
use std::{cmp::Ordering, ops::{Add, Div, Mul, Sub}};

#[derive(Debug, Clone, Copy)]
pub struct Frac {
    num: i64,
    den: i64,
}

impl Frac {
    pub fn new(num: i64, den: i64) -> Self {
        let sign = if den < 0 { -1 } else { 1 };
        let gcd = num.gcd(den);

        Self {
            num: sign * num / gcd,
            den: den.abs() / gcd,
        }
    }

    pub fn num(&self) -> i64 {
        self.num
    }

    pub fn denom(&self) -> i64 {
        self.den
    }
}

impl Add for Frac {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(
            self.num * other.den + other.num * self.den,
            self.den * other.den,
        )
    }
}

impl Sub for Frac {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(
            self.num * other.den - other.num * self.den,
            self.den * other.den,
        )
    }
}

impl Mul for Frac {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        Self::new(
            self.num * other.num,
            self.den * other.den,
        )
    }
}

impl Div for Frac {
    type Output = Self;

    fn div(self, other: Self) -> Self {
        Self::new(
            self.num * other.den,
            self.den * other.num,
        )
    }
}

impl PartialEq for Frac {
    fn eq(&self, other: &Self) -> bool {
        self.num * other.den == other.num * self.den
    }
}

impl Eq for Frac {}

impl PartialOrd for Frac {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Frac {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.num * other.den).cmp(&(other.num * self.den))
    }
}