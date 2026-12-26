//! Draw editor guides on a scratch copy of a top-down BGRA stage.
use super::Frame;
use vetorim_core::{HEIGHT, Point, WIDTH};

const INK: u32 = 0x122039;
const MINT: u32 = 0x50ffdb;
const GOLD: u32 = 0xffcf43;

fn pixel(data: &mut [u8], x: i64, y: i64, rgb: u32) {
    if (0..i64::from(WIDTH)).contains(&x) && (0..i64::from(HEIGHT)).contains(&y) {
        let i = (y as usize * WIDTH as usize + x as usize) * 4;
        data[i..i + 4].copy_from_slice(&(rgb | 0xff000000).to_le_bytes());
    }
}

fn disc(data: &mut [u8], x: i64, y: i64, r: i64, fill: u32) {
    for j in -r..=r {
        for i in -r..=r {
            let d = i * i + j * j;
            if d <= r * r {
                pixel(
                    data,
                    x + i,
                    y + j,
                    if d > (r - 1) * (r - 1) { INK } else { fill },
                );
            }
        }
    }
}

fn dots(data: &mut [u8], a: Point, b: Point) {
    let (x, y) = (i64::from(a.x), i64::from(a.y));
    let (dx, dy) = (i64::from(b.x) - x, i64::from(b.y) - y);
    let (start, d, limit) = if dx.abs() >= dy.abs() {
        (x, dx, WIDTH)
    } else {
        (y, dy, HEIGHT)
    };
    if d == 0 {
        return;
    }
    // Only iterate visible steps on the dominant axis, including the dot radius.
    let (lo, hi) = if d > 0 {
        (-2 - start, i64::from(limit) + 1 - start)
    } else {
        (start - i64::from(limit) - 1, start + 2)
    };
    let first = (lo.max(10) + 9) / 10;
    let last = hi.min(d.abs() - 1) / 10;
    for n in first..=last {
        let offset =
            |delta: i64| (i128::from(delta) * i128::from(n * 10) / i128::from(d.abs())) as i64;
        disc(data, x + offset(dx), y + offset(dy), 2, MINT);
    }
}

pub(super) fn compose<'a>(stage: &'a [u8], frame: &Frame, scratch: &'a mut Vec<u8>) -> &'a [u8] {
    let selected = frame.selected.and_then(|i| frame.figures.get(i));
    let path = frame.path.as_deref().unwrap_or_default();
    if selected.is_none() && path.len() < 2 {
        return stage;
    }
    scratch.clear();
    scratch.extend_from_slice(stage);
    if let Some(shape) = selected {
        let left = i64::from(shape.pos.x) - 3;
        let top = i64::from(shape.pos.y) - 3;
        let right = left + i64::from(shape.size.x) + 5;
        let bottom = top + i64::from(shape.size.y) + 5;
        let stripe = |n: i64| if n.rem_euclid(8) < 4 { 0xffffff } else { INK };
        for x in left.max(0)..=right.min(i64::from(WIDTH) - 1) {
            pixel(scratch, x, top, stripe(x));
            pixel(scratch, x, bottom, stripe(x));
        }
        for y in top.max(0)..=bottom.min(i64::from(HEIGHT) - 1) {
            pixel(scratch, left, y, stripe(y));
            pixel(scratch, right, y, stripe(y));
        }
    }
    for pair in path.windows(2) {
        dots(scratch, pair[0], pair[1]);
    }
    for p in path.iter().skip(1) {
        disc(scratch, p.x.into(), p.y.into(), 7, MINT);
    }
    if let Some(p) = frame.active_point.filter(|_| path.len() > 1) {
        disc(scratch, p.x.into(), p.y.into(), 9, GOLD);
    }
    scratch
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetorim_vector::Figure;
    fn sample(p: &[u8], x: usize, y: usize) -> &[u8] {
        let i = (y * WIDTH as usize + x) * 4;
        &p[i..i + 4]
    }
    #[test]
    fn layers_and_reuse() {
        let stage = vec![0; WIDTH as usize * HEIGHT as usize * 4];
        let mut scratch = Vec::new();
        let a = Point { x: 10, y: 30 };
        let b = Point { x: 100, y: 30 };
        let mut f = Frame {
            dirty: false,
            selected: Some(0),
            path: Some(vec![a, b, a]),
            active_point: Some(b),
            background: 0,
            figures: vec![Figure {
                transform: None,
                alpha: 255,
                shape: vetorim_core::Shape::Rect,
                pos: Point { x: 103, y: 23 },
                size: Point { x: 16, y: 40 },
                rgb: 0,
            }],
            status: String::new(),
        };
        let p = compose(&stage, &f, &mut scratch);
        assert_eq!(sample(p, 100, 30), [0x43, 0xcf, 0xff, 255]);
        assert_eq!(sample(p, 50, 30), [0xdb, 0xff, 0x50, 255]);
        assert_eq!(sample(p, 100, 40), [255; 4]);
        assert!(stage.iter().all(|&v| v == 0));
        let ptr = p.as_ptr();
        f.path = Some(vec![]);
        let q = compose(&stage, &f, &mut scratch);
        assert_eq!(ptr, q.as_ptr());
        assert_eq!(sample(q, 50, 30), [0; 4]);
        f.selected = None;
        assert!(std::ptr::eq(
            compose(&stage, &f, &mut scratch),
            stage.as_slice()
        ));
    }
    #[test]
    fn distant_paths_are_clipped() {
        let mut data = vec![0; WIDTH as usize * HEIGHT as usize * 4];
        dots(
            &mut data,
            Point { x: i32::MIN, y: 5 },
            Point { x: i32::MAX, y: 5 },
        );
        assert_eq!(sample(&data, 2, 5), [0xdb, 0xff, 0x50, 255]);
        dots(
            &mut data,
            Point { x: 899, y: 1000 },
            Point { x: 899, y: -500 },
        );
        assert_eq!(sample(&data, 899, 0), [0xdb, 0xff, 0x50, 255]);
        assert_eq!(sample(&data, 0, 1), [0; 4]);
        disc(&mut data, 0, 539, 9, GOLD);
        assert_eq!(sample(&data, 0, 539), [0x43, 0xcf, 0xff, 255]);
    }
}
