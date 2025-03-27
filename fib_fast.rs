use num_bigint::BigInt;
use num_traits::{One, Zero};
use std::ops::{Add, Mul};

fn mat_mul(x: [[BigInt; 2]; 2], z: [[BigInt; 2]; 2]) -> [[BigInt; 2]; 2] {
    [
        [
            x[0][0].clone() * z[0][0].clone() + x[0][1].clone() * z[1][0].clone(),
            x[0][0].clone() * z[0][1].clone() + x[0][1].clone() * z[1][1].clone(),
        ],
        [
            x[1][0].clone() * z[0][0].clone() + x[1][1].clone() * z[1][0].clone(),
            x[1][0].clone() * z[0][1].clone() + x[1][1].clone() * z[1][1].clone(),
        ],
    ]
}

fn pure_fib_mat(mut n: u64) -> BigInt {
    let mut step = [
        [BigInt::zero(), BigInt::one()],
        [BigInt::one(), BigInt::one()],
    ];
    let mut fib = [
        [BigInt::one(), BigInt::zero()],
        [BigInt::zero(), BigInt::one()],
    ];

    while n > 0 {
        if n & 1 == 1 {
            fib = mat_mul(fib, step);
        }
        step = mat_mul(step, step);
        n >>= 1;
    }
    fib[0][1].clone()
}

fn main() {
    let n = 100;
    println!("Fibonacci({}) = {}", n, pure_fib_mat(n));
}
