//! Fractional z-order keys: strings that sort by plain byte comparison, with a key between any
//! two, so restacking one item never rewrites another.
//!
//! This is the `fractional-indexing` algorithm (David Greenspan, CC0) over base-62 digits, the one
//! the web canvas used, so keys it saved order and extend the same way here. A key is an integer
//! part, whose head letter gives its length (`a`..`z` for 2 to 27 characters counting up, `Z`..`A`
//! counting down below `a0`), then a fraction that never ends in `0`. Appending at either end
//! increments the integer part, so a key grows by one character only every 62^k moves.

use thiserror::Error;

const DIGITS: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
const ZERO: u8 = DIGITS[0];
const LAST: u8 = DIGITS[61];
/// The smallest integer part. A key equal to it has no key before it, so it is invalid.
const SMALLEST_INTEGER: &str = "A00000000000000000000000000";

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum OrderError {
    #[error("invalid order key: {0:?}")]
    InvalidKey(String),
    #[error("order keys out of order: {0:?} >= {1:?}")]
    OutOfOrder(String, String),
    #[error("order key space exhausted")]
    Exhausted,
}

/// Whether `key` is one that this module can order around.
pub fn is_valid_key(key: &str) -> bool {
    validate(key).is_ok()
}

/// A key that sorts after `prev`, or the first key when there is none.
pub fn key_after(prev: Option<&str>) -> Result<String, OrderError> {
    key_between(prev, None)
}

/// A key that sorts before `next`, or the first key when there is none.
pub fn key_before(next: Option<&str>) -> Result<String, OrderError> {
    key_between(None, next)
}

/// A key strictly between `a` and `b`. `None` is the open end on that side.
pub fn key_between(a: Option<&str>, b: Option<&str>) -> Result<String, OrderError> {
    if let Some(a) = a {
        validate(a)?;
    }
    if let Some(b) = b {
        validate(b)?;
    }
    match (a, b) {
        (None, None) => Ok("a0".to_owned()),
        (Some(a), Some(b)) if a >= b => Err(OrderError::OutOfOrder(a.to_owned(), b.to_owned())),
        (None, Some(b)) => {
            let (ib, fb) = split(b);
            if ib == SMALLEST_INTEGER {
                return Ok(concat(ib.as_bytes(), &midpoint(b"", Some(fb.as_bytes()))));
            }
            if ib.len() < b.len() {
                return Ok(ib.to_owned());
            }
            let below = decrement_integer(ib.as_bytes()).ok_or(OrderError::Exhausted)?;
            // The reference library hands back the smallest integer here, a key with nothing
            // before it. Extend it with a fraction instead, which still sorts below `b`.
            if below == SMALLEST_INTEGER.as_bytes() {
                return Ok(concat(&below, &midpoint(b"", None)));
            }
            Ok(into_string(below))
        }
        (Some(a), None) => {
            let (ia, fa) = split(a);
            Ok(match increment_integer(ia.as_bytes()) {
                Some(next) => into_string(next),
                None => concat(ia.as_bytes(), &midpoint(fa.as_bytes(), None)),
            })
        }
        (Some(a), Some(b)) => {
            let (ia, fa) = split(a);
            let (ib, fb) = split(b);
            if ia == ib {
                return Ok(concat(
                    ia.as_bytes(),
                    &midpoint(fa.as_bytes(), Some(fb.as_bytes())),
                ));
            }
            let next = increment_integer(ia.as_bytes()).ok_or(OrderError::Exhausted)?;
            Ok(if next.as_slice() < b.as_bytes() {
                into_string(next)
            } else {
                concat(ia.as_bytes(), &midpoint(fa.as_bytes(), None))
            })
        }
    }
}

/// `n` distinct keys in ascending order, all strictly between `a` and `b`.
pub fn n_keys_between(
    a: Option<&str>,
    b: Option<&str>,
    n: usize,
) -> Result<Vec<String>, OrderError> {
    match (n, a, b) {
        (0, _, _) => Ok(Vec::new()),
        (1, _, _) => Ok(vec![key_between(a, b)?]),
        (_, _, None) => {
            let mut keys = Vec::with_capacity(n);
            let mut prev = a.map(str::to_owned);
            for _ in 0..n {
                let key = key_between(prev.as_deref(), None)?;
                keys.push(key.clone());
                prev = Some(key);
            }
            Ok(keys)
        }
        (_, None, _) => {
            let mut keys = Vec::with_capacity(n);
            let mut next = b.map(str::to_owned);
            for _ in 0..n {
                let key = key_between(None, next.as_deref())?;
                keys.push(key.clone());
                next = Some(key);
            }
            keys.reverse();
            Ok(keys)
        }
        _ => {
            let mid = n / 2;
            let c = key_between(a, b)?;
            let mut keys = n_keys_between(a, Some(&c), mid)?;
            let after = n_keys_between(Some(&c), b, n - mid - 1)?;
            keys.push(c);
            keys.extend(after);
            Ok(keys)
        }
    }
}

fn validate(key: &str) -> Result<(), OrderError> {
    let invalid = || OrderError::InvalidKey(key.to_owned());
    if key == SMALLEST_INTEGER || !key.bytes().all(|b| DIGITS.contains(&b)) {
        return Err(invalid());
    }
    let len = key
        .bytes()
        .next()
        .and_then(integer_len)
        .ok_or_else(invalid)?;
    if len > key.len() || key[len..].ends_with(char::from(ZERO)) {
        return Err(invalid());
    }
    Ok(())
}

/// The length of the integer part that starts with `head`.
fn integer_len(head: u8) -> Option<usize> {
    match head {
        b'a'..=b'z' => Some(usize::from(head - b'a') + 2),
        b'A'..=b'Z' => Some(usize::from(b'Z' - head) + 2),
        _ => None,
    }
}

/// A valid key split into its integer part and its fraction.
fn split(key: &str) -> (&str, &str) {
    let len = integer_len(key.as_bytes()[0]).expect("validated key");
    key.split_at(len)
}

fn digit(byte: u8) -> usize {
    DIGITS
        .iter()
        .position(|&d| d == byte)
        .expect("validated key")
}

/// A fraction strictly between `a` and `b` (`None` for 1). Neither ends in `0`, and `a < b`.
fn midpoint(a: &[u8], b: Option<&[u8]>) -> Vec<u8> {
    if let Some(b) = b {
        let common = b
            .iter()
            .enumerate()
            .take_while(|&(i, &d)| a.get(i).copied().unwrap_or(ZERO) == d)
            .count();
        if common > 0 {
            let rest = midpoint(a.get(common..).unwrap_or_default(), Some(&b[common..]));
            return concat_bytes(&b[..common], &rest);
        }
    }
    let digit_a = a.first().map_or(0, |&d| digit(d));
    let digit_b = b.map_or(DIGITS.len(), |b| digit(b[0]));
    if digit_b > digit_a + 1 {
        return vec![DIGITS[(digit_a + digit_b).div_ceil(2)]];
    }
    match b {
        Some(b) if b.len() > 1 => vec![b[0]],
        _ => concat_bytes(
            &[DIGITS[digit_a]],
            &midpoint(a.get(1..).unwrap_or_default(), None),
        ),
    }
}

/// The next integer part, or `None` past the largest.
fn increment_integer(int: &[u8]) -> Option<Vec<u8>> {
    let (head, digits) = (int[0], &int[1..]);
    let mut digits = digits.to_vec();
    for d in digits.iter_mut().rev() {
        if *d != LAST {
            *d = DIGITS[digit(*d) + 1];
            return Some(concat_bytes(&[head], &digits));
        }
        *d = ZERO;
    }
    match head {
        b'Z' => Some(b"a0".to_vec()),
        b'z' => None,
        _ => {
            let head = head + 1;
            if head > b'a' {
                digits.push(ZERO);
            } else {
                digits.pop();
            }
            Some(concat_bytes(&[head], &digits))
        }
    }
}

/// The previous integer part, or `None` below the smallest.
fn decrement_integer(int: &[u8]) -> Option<Vec<u8>> {
    let (head, digits) = (int[0], &int[1..]);
    let mut digits = digits.to_vec();
    for d in digits.iter_mut().rev() {
        if *d != ZERO {
            *d = DIGITS[digit(*d) - 1];
            return Some(concat_bytes(&[head], &digits));
        }
        *d = LAST;
    }
    match head {
        b'a' => Some(vec![b'Z', LAST]),
        b'A' => None,
        _ => {
            let head = head - 1;
            if head < b'Z' {
                digits.push(LAST);
            } else {
                digits.pop();
            }
            Some(concat_bytes(&[head], &digits))
        }
    }
}

fn concat_bytes(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    out.extend_from_slice(a);
    out.extend_from_slice(b);
    out
}

fn concat(a: &[u8], b: &[u8]) -> String {
    into_string(concat_bytes(a, b))
}

fn into_string(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).expect("keys are ASCII digits")
}
