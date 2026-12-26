//! Software fallback for transformed or translucent layers when the Windows GPU path fails.
use vetorim_core::{HEIGHT, WIDTH};
use vetorim_vector::{Figure, tessellate};

pub(super) fn composite(background: u32, figures: &[Figure]) -> Result<Vec<u8>, String> {
    let mesh = tessellate(figures)?;
    let mut pixels = (background | 0xff000000)
        .to_le_bytes()
        .repeat((WIDTH * HEIGHT) as usize);
    // Half-open spans assign shared edges to exactly one triangle.
    let bound = |x: f64, max: i32| ((x - 0.5).ceil() as i32).clamp(0, max);
    for tri in mesh.indices.as_chunks::<3>().0 {
        let vertices = tri.map(|i| mesh.vertices[i as usize]);
        let [b, g, r, a] = vertices[0].1.to_le_bytes();
        if a == 0 {
            continue;
        }
        let mut points = vertices.map(|(p, _)| p.map(f64::from));
        // Preserve vertex order for the color plane before sorting the scan edges.
        let [p, q, s] = points;
        let area = (q[0] - p[0]) * (s[1] - p[1]) - (s[0] - p[0]) * (q[1] - p[1]);
        if area == 0. {
            continue;
        }
        let varying = vertices[0].1 != vertices[1].1 || vertices[0].1 != vertices[2].1;
        let colors = vertices.map(|v| v.1.to_le_bytes().map(f64::from));
        points.sort_by(|p, q| p[1].total_cmp(&q[1]));
        let [top, mid, bot] = points;
        for y in bound(top[1], HEIGHT)..bound(bot[1], HEIGHT) {
            let scan = f64::from(y) + 0.5;
            let at = |p: [f64; 2], q: [f64; 2]| {
                bound(p[0] + (scan - p[1]) * (q[0] - p[0]) / (q[1] - p[1]), WIDTH)
            };
            let x = at(top, bot);
            let end = if scan < mid[1] {
                at(top, mid)
            } else {
                at(mid, bot)
            };
            let start = ((y * WIDTH + x.min(end)) * 4) as usize;
            let stop = ((y * WIDTH + x.max(end)) * 4) as usize;
            for (column, dst) in pixels[start..stop]
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .enumerate()
            {
                let source = if varying {
                    let dx = f64::from(x.min(end)) + column as f64 + 0.5 - p[0];
                    let dy = scan - p[1];
                    let u = (dx * (s[1] - p[1]) - dy * (s[0] - p[0])) / area;
                    let v = (dy * (q[0] - p[0]) - dx * (q[1] - p[1])) / area;
                    [0, 1, 2].map(|i| {
                        let base = colors[0][i];
                        (base + u * (colors[1][i] - base) + v * (colors[2][i] - base)).round() as u8
                    })
                } else {
                    [b, g, r]
                };
                for (channel, src) in dst.iter_mut().zip(source) {
                    *channel = ((u32::from(src) * u32::from(a)
                        + u32::from(*channel) * u32::from(255 - a)
                        + 127)
                        / 255) as u8;
                }
            }
        }
    }
    Ok(pixels)
}

#[test]
fn blends_shared_edges_once() {
    use vetorim_core::{Point, Shape};
    let red = Figure {
        gradient: None,
        transform: None,
        pos: Point { x: -2, y: -2 },
        size: Point { x: 8, y: 8 },
        shape: Shape::Rect,
        rgb: 0xff0000,
        alpha: 128,
    };
    let turn = Figure {
        gradient: None,
        transform: vetorim_core::Affine::local(Point { x: 12, y: 8 }, 90., -1., 1.),
        ..red.clone()
    };
    let rotated = composite(0xff, &[turn]).unwrap();
    assert_eq!(&rotated[16..20], &[127, 0, 128, 255]);
    assert_eq!(&rotated[0..4], &[255, 0, 0, 255]);
    let clear = Figure {
        alpha: 0,
        ..red.clone()
    };
    let pixels = composite(0xff, &[red, clear]).unwrap();
    for y in 0..6 {
        for x in 0..6 {
            let i = ((y * WIDTH + x) * 4) as usize;
            assert_eq!(&pixels[i..i + 4], &[127, 0, 128, 255]);
        }
    }
    assert_eq!(&pixels[24..28], &[255, 0, 0, 255]);
}

#[test]
fn gradient_follows_local_axis_across_shared_edges() {
    use vetorim_core::{Affine, Gradient, GradientAxis, Point, Shape};
    let layer = Figure {
        shape: Shape::Rect,
        pos: Point::default(),
        size: Point { x: 10, y: 10 },
        alpha: 255,
        rgb: 0,
        gradient: Some(Gradient {
            axis: GradientAxis::Horizontal,
            end: 0xc80000,
        }),
        transform: Affine::local(Point { x: 10, y: 0 }, 90., 1., 1.),
    };
    let image = composite(0, &[layer]).unwrap();
    for y in 0..10 {
        for x in 0..10 {
            let i = (y * WIDTH as usize + x) * 4;
            assert_eq!(&image[i..i + 4], &[0, 0, (10 + y * 20) as u8, 255]);
        }
    }
}
