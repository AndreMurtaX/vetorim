//! Lower small opaque BMPs to ordinary display objects at authoring time.
use super::{Object, Point, Shape};

pub(super) const LIMIT: u64 = 54 + 64 * 64 * 3;

fn rectangle(id: String, pos: Point, size: Point, color: String) -> Object {
    Object {
        video_frame_ms: None,
        pcm8: Vec::new(),
        id,
        pos,
        size,
        color,
        shape: Shape::Rect,
        angle: 0,
        scale_x_percent: 100,
        scale_y_percent: 100,
        opacity: 100,
        gradient: None,
        parent: None,
        motion: None,
        on_click: None,
        key: None,
        code: None,
    }
}

pub(super) fn decode(bytes: &[u8], existing: &[Object]) -> Result<Vec<Object>, String> {
    if bytes.len() < 54 || bytes.len() > LIMIT as usize || !bytes.starts_with(b"BM") {
        return Err("Expected a small BMP file".into());
    }
    // All fixed header offsets are within the first 54 bytes.
    let field = |i: usize| i32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
    let w = field(18);
    let h = field(22);
    if field(2) != bytes.len() as i32
        || field(6) != 0
        || field(10) != 54
        || field(14) != 40
        || !(1..=64).contains(&w)
        || h == 0
        || !(-64..=64).contains(&h)
        || field(26) != (24 << 16 | 1)
        || field(30) != 0
        || field(46) != 0
        || field(50) != 0
    {
        return Err(
            "Expected 1 to 64 pixels per side, 24-bit uncompressed BMP without a palette".into(),
        );
    }
    let height = h.abs();
    let stride = (w * 3 + 3) & !3;
    let len = stride * height;
    if len + 54 != bytes.len() as i32 || (field(34) != 0 && field(34) != len) {
        return Err("Incorrect BMP pixel length".into());
    }
    let id = (1..)
        .map(|n| format!("image{n}"))
        .find(|id| {
            !existing
                .iter()
                .any(|o| o.id == *id || o.id.starts_with(&format!("{id}Run")))
        })
        .unwrap();
    let unit = 252 / w.max(height);
    let size = Point {
        x: w * unit,
        y: height * unit,
    };
    let mut root = rectangle(
        id.clone(),
        Point {
            x: 450 - size.x / 2,
            y: 270 - size.y / 2,
        },
        size,
        "#FFFFFF".into(),
    );
    root.shape = Shape::Group;
    let mut objects = vec![root];
    for y in 0..height {
        let row = if h < 0 { y } else { height - 1 - y };
        let pixel = |x: i32| {
            let start = (54 + row * stride + x * 3) as usize;
            &bytes[start..start + 3]
        };
        let mut x = 0;
        while x < w {
            if existing.len() + objects.len() >= 512 {
                return Err("Image exceeds the 512 object scene limit".into());
            }
            let bgr = pixel(x);
            let start = x;
            x += 1;
            while x < w && pixel(x) == bgr {
                x += 1;
            }
            let mut run = rectangle(
                format!("{id}Run{}", objects.len()),
                Point {
                    x: start * unit,
                    y: y * unit,
                },
                Point {
                    x: (x - start) * unit,
                    y: unit,
                },
                format!("#{:02X}{:02X}{:02X}", bgr[2], bgr[1], bgr[0]),
            );
            run.parent = Some(id.clone());
            objects.push(run);
        }
    }
    Ok(objects)
}

#[cfg(test)]
mod tests {
    use super::*;
    const BMP: &[u8] = include_bytes!("../../../examples/lagoon.bmp");
    #[test]
    fn image_row_order_padding_and_budget() {
        let objects = decode(BMP, &[]).unwrap();
        assert_eq!(objects[1].size.x, 252);
        assert_eq!(objects[1].color, "#152E4A");
        assert_eq!(objects.last().unwrap().color, "#25516D");
        let mut top = BMP[..54].to_vec();
        top[22..26].copy_from_slice(&(-9i32).to_le_bytes());
        for row in BMP[54..].as_chunks::<28>().0.iter().rev() {
            top.extend_from_slice(row);
        }
        assert!(objects == decode(&top, &[]).unwrap());
        assert_eq!(decode(BMP, &objects).unwrap()[0].id, "image2");
        let mut full = vec![objects[0].clone(); 512 - objects.len()];
        assert!(decode(BMP, &full).is_ok());
        full.push(objects[0].clone());
        assert!(decode(BMP, &full).is_err());
    }
    #[test]
    fn image_rejects_truncated_or_unsupported_data() {
        for end in 0..BMP.len() {
            assert!(decode(&BMP[..end], &[]).is_err());
        }
        for offset in [0, 2, 6, 10, 14, 18, 25, 26, 28, 30, 34, 46, 50] {
            let mut bad = BMP.to_vec();
            bad[offset] = 255;
            assert!(decode(&bad, &[]).is_err());
        }
        assert!(decode(&vec![0; LIMIT as usize + 1], &[]).is_err());
    }
}
