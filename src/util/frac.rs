use crate::util::math::*;
use std::ops::{Add, Sub, Mul, Div};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
