use refhaven_scene::{CanvasItem, WorldPt};

/// A newly placed image's longer edge, in world units.
const PLACED_EDGE: f64 = 400.0;
const PLACEMENT_GAP: f64 = 40.0;

const DIGITS: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
const SMALLEST_Z: &str = "A00000000000000000000000000";

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Frame {
    pub center: WorldPt,
    pub width: f64,
    pub height: f64,
}

/// Frames an image of this pixel size to the right of `items`, top-aligned with them,
/// scaled so its longer edge is `PLACED_EDGE`.
pub(crate) fn place_beside<'a>(
    items: impl IntoIterator<Item = &'a CanvasItem>,
    px_width: u32,
    px_height: u32,
) -> Frame {
    let scale = PLACED_EDGE / f64::from(px_width.max(px_height));
    let width = f64::from(px_width) * scale;
    let height = f64::from(px_height) * scale;
    let (left, top) = match top_right(items) {
        Some((top, right)) => (right + PLACEMENT_GAP, top),
        None => (0.0, 0.0),
    };
    Frame {
        center: WorldPt::new(left + width / 2.0, top + height / 2.0),
        width,
        height,
    }
}

/// The top and right edges of the box that holds every item, rotation included.
fn top_right<'a>(items: impl IntoIterator<Item = &'a CanvasItem>) -> Option<(f64, f64)> {
    items.into_iter().fold(None, |edges, item| {
        let (sin, cos) = item.rotation.0.sin_cos();
        let (sin, cos) = (sin.abs(), cos.abs());
        let half_width = (item.width * cos + item.height * sin) / 2.0;
        let half_height = (item.width * sin + item.height * cos) / 2.0;
        let top = item.center.y - half_height;
        let right = item.center.x + half_width;
        Some(match edges {
            Some((t, r)) => (top.min(t), right.max(r)),
            None => (top, right),
        })
    })
}

/// Whether `key` is a base-62 fractional index key, the format `z_above` extends.
pub(crate) fn is_z(key: &str) -> bool {
    let bytes = key.as_bytes();
    let Some(len) = bytes.first().copied().and_then(integer_len) else {
        return false;
    };
    bytes.len() >= len
        && bytes.iter().all(u8::is_ascii_alphanumeric)
        && bytes[len..].last() != Some(&b'0')
        && key != SMALLEST_Z
}

/// A key that sorts above `top`, the highest key on a canvas.
pub(crate) fn z_above(top: Option<&str>) -> String {
    let Some(top) = top else {
        return "a0".to_owned();
    };
    top.bytes()
        .next()
        .and_then(integer_len)
        .and_then(|len| top.get(..len))
        .and_then(increment_integer)
        .unwrap_or_else(|| format!("{top}V"))
}

fn integer_len(head: u8) -> Option<usize> {
    match head {
        b'a'..=b'z' => Some(usize::from(head - b'a') + 2),
        b'A'..=b'Z' => Some(usize::from(b'Z' - head) + 2),
        _ => None,
    }
}

fn increment_integer(integer: &str) -> Option<String> {
    let (&head, digits) = integer.as_bytes().split_first()?;
    let mut digits = digits.to_vec();
    let mut carry = true;
    for digit in digits.iter_mut().rev() {
        let next = DIGITS.iter().position(|d| d == digit)? + 1;
        if let Some(&d) = DIGITS.get(next) {
            *digit = d;
            carry = false;
            break;
        }
        *digit = b'0';
    }
    let head = match (carry, head) {
        (false, head) => head,
        (true, b'Z') => return Some("a0".to_owned()),
        (true, b'z') => return None,
        (true, head) => {
            let head = head + 1;
            if head > b'a' {
                digits.push(b'0');
            } else {
                digits.pop();
            }
            head
        }
    };
    let mut key = vec![head];
    key.extend(digits);
    String::from_utf8(key).ok()
}

#[cfg(test)]
mod tests {
    use refhaven_scene::{CanvasItemKind, ItemId, NoteColor, Radians};

    use super::*;

    #[test]
    fn z_above_sorts_above_and_stays_valid() {
        assert_eq!(z_above(None), "a0");
        for (top, expected) in [
            ("a0", "a1"),
            ("a9", "aA"),
            ("az", "b00"),
            ("a0V", "a1"),
            ("Zz", "a0"),
            ("Yzz", "Z0"),
            ("bzz", "c000"),
        ] {
            let above = z_above(Some(top));
            assert_eq!(above, expected, "above {top}");
            assert!(above.as_str() > top && is_z(&above), "{above} above {top}");
        }
    }

    #[test]
    fn is_z_rejects_malformed_keys() {
        for bad in ["", "a", "a00", "a0 ", "-0", "b0", SMALLEST_Z] {
            assert!(!is_z(bad), "{bad:?} should be rejected");
        }
        for good in ["a0", "a0V", "Zz", "b00"] {
            assert!(is_z(good), "{good:?} should be accepted");
        }
    }

    #[test]
    fn place_beside_clears_rotated_items() {
        let note = CanvasItem {
            id: ItemId::new(),
            parent: None,
            center: WorldPt::new(0.0, 0.0),
            width: 100.0,
            height: 20.0,
            rotation: Radians::from_degrees(90.0),
            z: "a0".to_owned(),
            kind: CanvasItemKind::Note {
                text: String::new(),
                color: NoteColor::Sand,
            },
        };
        let frame = place_beside([&note], 800, 400);
        assert_eq!((frame.width, frame.height), (400.0, 200.0));
        assert!((frame.center.x - (10.0 + 40.0 + 200.0)).abs() < 1e-9);
        assert!((frame.center.y - (-50.0 + 100.0)).abs() < 1e-9);
        assert_eq!(place_beside([], 10, 20).center, WorldPt::new(100.0, 200.0));
    }
}
