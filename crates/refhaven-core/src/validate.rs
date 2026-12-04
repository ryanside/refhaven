use refhaven_scene::order::is_valid_key;
use refhaven_scene::{Camera, CanvasItem, CanvasItemKind, NormalizedRect};

use crate::CoreError;
use crate::error::invalid;

pub(crate) const MAX_NAME_CHARS: usize = 255;
const MAX_TAG_CHARS: usize = 50;
const MAX_URL_BYTES: usize = 2048;

pub(crate) fn name(field: &'static str, raw: &str) -> Result<String, CoreError> {
    let name = raw.trim();
    if (1..=MAX_NAME_CHARS).contains(&name.chars().count()) {
        Ok(name.to_owned())
    } else {
        Err(invalid(field, "must be 1 to 255 characters"))
    }
}

pub(crate) fn note(raw: Option<String>) -> Option<String> {
    raw.map(|note| note.trim().to_owned())
        .filter(|note| !note.is_empty())
}

pub(crate) fn source_url(raw: Option<&str>) -> Result<Option<String>, CoreError> {
    let Some(url) = raw.map(str::trim).filter(|url| !url.is_empty()) else {
        return Ok(None);
    };
    let lower = url.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"));
    match rest {
        Some(rest)
            if !rest.is_empty()
                && !rest.starts_with('/')
                && !url.contains(char::is_whitespace)
                && url.len() <= MAX_URL_BYTES =>
        {
            Ok(Some(url.to_owned()))
        }
        _ => Err(invalid("source_url", "must be an http:// or https:// URL")),
    }
}

/// Collapses runs of whitespace to one space, trims, and lowercases.
pub(crate) fn tag(raw: &str) -> Result<String, CoreError> {
    let tag = raw
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    if (1..=MAX_TAG_CHARS).contains(&tag.chars().count()) {
        Ok(tag)
    } else {
        Err(invalid("tag", "must be 1 to 50 characters"))
    }
}

pub(crate) fn camera(camera: Camera) -> Result<Camera, CoreError> {
    let finite = camera.origin.x.is_finite() && camera.origin.y.is_finite();
    if finite && camera.zoom.is_finite() && camera.zoom > 0.0 {
        Ok(camera)
    } else {
        Err(invalid("camera", "must be finite with a positive zoom"))
    }
}

pub(crate) fn canvas_item(item: &CanvasItem) -> Result<(), CoreError> {
    let geometry = [
        item.center.x,
        item.center.y,
        item.width,
        item.height,
        item.rotation.0,
    ];
    if !geometry.iter().all(|value| value.is_finite()) || item.width <= 0.0 || item.height <= 0.0 {
        return Err(invalid(
            "canvas item",
            "must be finite with a positive size",
        ));
    }
    if !is_valid_key(&item.z) {
        return Err(invalid("z", "must be a fractional index key"));
    }
    if let CanvasItemKind::Image { opacity, crop, .. } = item.kind {
        if !(0.0..=1.0).contains(&opacity) {
            return Err(invalid("opacity", "must be between 0 and 1"));
        }
        if let Some(crop) = crop
            && NormalizedRect::new(crop.x, crop.y, crop.w, crop.h).is_err()
        {
            return Err(invalid(
                "crop",
                "must be a finite rectangle inside the image",
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_collapse_whitespace_and_lowercase() {
        assert_eq!(tag("  Golden \t  HOUR \n").unwrap(), "golden hour");
        assert_eq!(tag(&"x".repeat(50)).unwrap().len(), 50);
        assert!(tag("   ").is_err());
        assert!(tag(&"x".repeat(51)).is_err());
    }

    #[test]
    fn source_urls_accept_only_http_and_https() {
        assert_eq!(
            source_url(Some(" https://example.com/a.png "))
                .unwrap()
                .as_deref(),
            Some("https://example.com/a.png")
        );
        assert_eq!(
            source_url(Some("HTTP://example.com")).unwrap().as_deref(),
            Some("HTTP://example.com")
        );
        assert_eq!(source_url(Some("  ")).unwrap(), None);
        for bad in [
            "ftp://example.com",
            "https://",
            "https:///path",
            "example.com",
            "https://a b.com",
        ] {
            assert!(source_url(Some(bad)).is_err(), "{bad} should be rejected");
        }
    }
}
