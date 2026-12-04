//! Writes PureRef 1.x boards the way `FyorDev/PureRef-format` documents them: as much of the
//! format as a board of upright images, each shown whole, and texts needs.

fn u32(out: &mut Vec<u8>, value: u32) {
    out.extend(value.to_be_bytes());
}

fn f64(out: &mut Vec<u8>, value: f64) {
    out.extend(value.to_be_bytes());
}

fn qstring(out: &mut Vec<u8>, text: Option<&str>) {
    let Some(text) = text else {
        return u32(out, u32::MAX);
    };
    let units: Vec<u8> = text.encode_utf16().flat_map(u16::to_be_bytes).collect();
    u32(out, units.len() as u32);
    out.extend(units);
}

/// A `QTransform` that scales by `scale` and then moves by `(x, y)`.
fn transform(out: &mut Vec<u8>, scale: f64, (x, y): (f64, f64)) {
    for value in [scale, 0.0, 0.0, 0.0, scale, 0.0, x, y, 1.0] {
        f64(out, value);
    }
}

/// An opaque `QColor`.
fn color(out: &mut Vec<u8>, [r, g, b]: [u8; 3]) {
    out.push(1);
    for channel in [255, r, g, b] {
        out.extend((u16::from(channel) * 257).to_be_bytes());
    }
    out.extend([0, 0]);
}

fn header(total_items: u16, num_images: u16) -> Vec<u8> {
    let mut out = Vec::new();
    qstring(&mut out, Some("1.10"));
    out.extend(total_items.to_be_bytes());
    out.extend(num_images.to_be_bytes());
    out.extend(0u64.to_be_bytes());
    qstring(&mut out, Some("1.11.1"));
    qstring(&mut out, Some(&"0".repeat(32)));
    u32(&mut out, 0);
    for value in [-1e4, -1e4, 1e4, 1e4, 1.0] {
        f64(&mut out, value);
    }
    out.extend([0; 24]);
    f64(&mut out, 1.0);
    out.extend([0; 24]);
    f64(&mut out, 1.0);
    out.extend([0; 8]);
    out
}

/// Appends an item, which starts with the address in the file its fields end at.
fn item(out: &mut Vec<u8>, fields: Vec<u8>) {
    out.extend(((out.len() + 8 + fields.len()) as u64).to_be_bytes());
    out.extend(fields);
}

/// An encoded image `size` pixels big, shown whole at that size about `center`.
pub struct Picture<'a> {
    pub name: &'a str,
    pub bytes: Vec<u8>,
    pub size: (f64, f64),
    pub center: (f64, f64),
}

/// A text from `top_left`, `scale` times PureRef's own size.
pub struct Text<'a> {
    pub text: &'a str,
    pub top_left: (f64, f64),
    pub scale: f64,
    pub background: [u8; 3],
}

/// A board of `pictures`, bottom first, under `texts`.
pub fn board(pictures: &[Picture], texts: &[Text]) -> Vec<u8> {
    let mut out = header((pictures.len() + texts.len()) as u16, pictures.len() as u16);
    let mut stored = Vec::new();
    for picture in pictures {
        stored.push((out.len(), out.len() + picture.bytes.len()));
        out.extend(&picture.bytes);
    }
    for (id, picture) in pictures.iter().enumerate() {
        let (w, h) = picture.size;
        let mut f = Vec::new();
        qstring(&mut f, Some("GraphicsImageItem"));
        qstring(&mut f, None);
        qstring(&mut f, Some(picture.name));
        f64(&mut f, 1.0);
        transform(&mut f, 1.0, picture.center);
        u32(&mut f, id as u32);
        f64(&mut f, id as f64);
        transform(&mut f, 1.0, (-w / 2.0, -h / 2.0));
        let (x, y) = (w / 2.0, h / 2.0);
        let crop = [(-x, -y), (x, -y), (x, y), (-x, y), (-x, -y)];
        u32(&mut f, crop.len() as u32);
        for (corner, (x, y)) in crop.into_iter().enumerate() {
            u32(&mut f, u32::from(corner > 0));
            f64(&mut f, x);
            f64(&mut f, y);
        }
        f64(&mut f, 0.0);
        u32(&mut f, 1);
        f.push(0);
        f.extend((-1i64).to_be_bytes());
        u32(&mut f, 0);
        item(&mut out, f);
    }
    for (index, text) in texts.iter().enumerate() {
        let id = pictures.len() + index;
        let mut f = Vec::new();
        qstring(&mut f, Some("GraphicsTextItem"));
        qstring(&mut f, Some(text.text));
        transform(&mut f, text.scale, text.top_left);
        u32(&mut f, id as u32);
        f64(&mut f, id as f64);
        color(&mut f, [255; 3]);
        color(&mut f, text.background);
        u32(&mut f, 0);
        item(&mut out, f);
    }
    qstring(&mut out, Some("C:/refs"));
    let table_at = out.len() as u64;
    out[16..24].copy_from_slice(&table_at.to_be_bytes());
    for (id, (start, end)) in stored.into_iter().enumerate() {
        u32(&mut out, id as u32);
        out.extend((start as u64).to_be_bytes());
        out.extend((end as u64).to_be_bytes());
    }
    out
}
