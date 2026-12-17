//! Provided code: the arithmetic that RSA needs. You do not need to edit this file.

/// Return the greatest common divisor of `a` and `b`.
pub fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

/// Return the smallest number greater than 2 that shares no factor with `m`.
pub fn coprime(m: u64) -> u64 {
    let mut e = 3;
    while gcd(e, m) != 1 {
        e += 2;
    }
    e
}

/// Return `x` raised to the power `key`, modulo `c`. Use it to encrypt with (E, C) or decrypt with (D, C).
pub fn endecrypt(x: u64, key: u64, c: u64) -> u64 {
    let mut result: u128 = 1;
    let mut base: u128 = (x % c) as u128;
    let mut power = key;
    while power > 0 {
        if power % 2 == 1 {
            result = result * base % c as u128;
        }
        base = base * base % c as u128;
        power /= 2;
    }
    result as u64
}

/// Return the modular inverse of `e` modulo `m`: the number `d` such that `e * d` leaves remainder 1 when divided by `m`.
pub fn mod_inverse(e: u64, m: u64) -> u64 {
    let (mut old_r, mut r) = (e as i128, m as i128);
    let (mut old_s, mut s) = (1i128, 0i128);
    while r != 0 {
        let q = old_r / r;
        (old_r, r) = (r, old_r - q * r);
        (old_s, s) = (s, old_s - q * s);
    }
    (((old_s % m as i128) + m as i128) % m as i128) as u64
}
