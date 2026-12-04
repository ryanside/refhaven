use refhaven_scene::order::is_valid_key;
use refhaven_scene::*;

fn key(field: &str) -> Option<&str> {
    (field != "-").then_some(field)
}

/// Every vector was produced by the `fractional-indexing` package the web canvas saved keys with.
#[test]
fn matches_the_reference_library() {
    let vectors = include_str!("fixtures/order_vectors.tsv");
    let mut checked = 0;
    for line in vectors.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<&str> = line.split('\t').collect();
        match fields.as_slice() {
            ["between", a, b, expected] => {
                let actual = key_between(key(a), key(b));
                if *expected == "!" {
                    assert!(actual.is_err(), "{a} .. {b} gave {actual:?}");
                } else {
                    assert_eq!(actual.as_deref(), Ok(*expected), "{a} .. {b}");
                }
            }
            ["n", a, b, n, expected] => {
                let actual = n_keys_between(key(a), key(b), n.parse().unwrap()).unwrap();
                assert_eq!(actual.join(","), *expected, "{n} keys in {a} .. {b}");
            }
            _ => panic!("bad vector line: {line}"),
        }
        checked += 1;
    }
    assert!(checked > 600, "only {checked} vectors");
}

#[test]
fn rejects_keys_outside_base_62() {
    for bad in [
        "",
        "a",
        "a0!",
        "a 1",
        "a0é",
        "a00",
        "0",
        "A00000000000000000000000000",
    ] {
        assert!(!is_valid_key(bad), "{bad:?}");
        assert_eq!(
            key_after(Some(bad)),
            Err(OrderError::InvalidKey(bad.to_owned()))
        );
    }
    assert!(matches!(
        key_between(Some("a1"), Some("a0")),
        Err(OrderError::OutOfOrder(..))
    ));
    assert!(matches!(
        key_between(Some("a1"), Some("a1")),
        Err(OrderError::OutOfOrder(..))
    ));
}

#[test]
fn ends_and_middles_stay_ordered_and_short() {
    let mut keys = vec![key_after(None).unwrap()];
    for i in 0..500 {
        let next = match i % 3 {
            0 => key_after(keys.last().map(String::as_str)).unwrap(),
            1 => key_before(keys.first().map(String::as_str)).unwrap(),
            _ => {
                let mid = keys.len() / 2;
                key_between(Some(&keys[mid - 1]), Some(&keys[mid])).unwrap()
            }
        };
        keys.push(next);
        keys.sort();
        assert!(
            keys.windows(2).all(|w| w[0] < w[1]),
            "duplicate key after step {i}"
        );
    }
    assert!(
        keys.iter()
            .all(|k| is_valid_key(k) && k.bytes().all(|b| b.is_ascii_alphanumeric()))
    );
    let appended = n_keys_between(Some("a0"), None, 10_000).unwrap();
    assert!(appended.windows(2).all(|w| w[0] < w[1]));
    assert!(
        appended.iter().all(|k| k.len() <= 4),
        "appending grows keys by integer, not fraction"
    );
}

/// The integer part just above the reserved minimum, `A00000000000000000000000000`.
const JUST_ABOVE_SMALLEST: &str = "A00000000000000000000000001";

#[test]
fn keys_before_the_one_above_the_smallest_stay_valid() {
    let before = key_before(Some(JUST_ABOVE_SMALLEST)).unwrap();
    assert!(is_valid_key(&before), "{before:?} is a valid key");
    assert!(before.as_str() < JUST_ABOVE_SMALLEST);

    let keys = n_keys_between(None, Some(JUST_ABOVE_SMALLEST), 5).unwrap();
    assert_eq!(keys.len(), 5);
    assert!(keys.iter().all(|key| is_valid_key(key)), "{keys:?}");
    assert!(keys.windows(2).all(|w| w[0] < w[1]), "{keys:?}");
    assert!(keys.last().unwrap().as_str() < JUST_ABOVE_SMALLEST);
}
