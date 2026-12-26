//! Static, self-contained stage output. No scene strings enter the markup.
use std::{fmt::Write as _, io::Write as _, path::Path};
use vetorim_core::{HEIGHT, Shape, WIDTH};
use vetorim_vector::Figure;

pub fn write_new(path: &Path, background: u32, figures: &[Figure]) -> Result<(), String> {
    if !path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("svg"))
        || !path
            .file_name()
            .and_then(|s| s.to_str())
            .is_some_and(|s| !s.contains(':'))
    {
        return Err("Choose a new .svg file".into());
    }
    let data = stage(background, figures);
    let mut file =
        std::fs::File::create_new(path).map_err(|e| format!("{}: {e}", path.display()))?;
    file.write_all(data.as_bytes())
        .and_then(|_| file.sync_all())
        .map_err(|e| format!("Incomplete SVG {}: {e}", path.display()))
}

fn stage(background: u32, figures: &[Figure]) -> String {
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}" viewBox="0 0 {WIDTH} {HEIGHT}" overflow="hidden">
<rect width="{WIDTH}" height="{HEIGHT}" fill="#{background:06X}"/>
"##
    );
    for f in figures {
        let (x, y) = (f.pos.x, f.pos.y);
        let (w, h) = (f.size.x, f.size.y);
        let color = f.rgb;
        let transform = if let Some(m) = f.transform {
            let [a, b, c, d, u, v] = m.coefficients();
            format!("matrix({a} {b} {c} {d} {u} {v})")
        } else {
            format!("translate({x} {y})")
        };
        let mut attrs = format!(r##"transform="{transform}" fill="#{color:06X}""##);
        if f.alpha != 255 {
            write!(attrs, r#" fill-opacity="{}""#, f64::from(f.alpha) / 255.).unwrap();
        }
        match f.shape {
            Shape::Rect => writeln!(svg, r#"<rect {attrs} width="{w}" height="{h}"/>"#),
            Shape::Ellipse => {
                let (rx, ry) = (f64::from(w) / 2., f64::from(h) / 2.);
                writeln!(
                    svg,
                    r#"<ellipse {attrs} cx="{rx}" cy="{ry}" rx="{rx}" ry="{ry}"/>"#
                )
            }
            Shape::Triangle => {
                let apex = w / 2;
                writeln!(svg, r#"<polygon {attrs} points="{apex},0 0,{h} {w},{h}"/>"#)
            }
            Shape::Star | Shape::Diamond | Shape::Path(_) => {
                let points = f
                    .shape
                    .contour()
                    .iter()
                    .map(|(u, v)| format!("{:.3},{:.3}", u * f64::from(w), v * f64::from(h)))
                    .collect::<Vec<_>>()
                    .join(" ");
                writeln!(svg, r#"<polygon {attrs} points="{points}"/>"#)
            }
        }
        .unwrap();
    }
    svg.push_str("</svg>\n");
    svg
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetorim_core::Point;
    #[test]
    fn svg_shapes_and_order() {
        let figures = [
            Shape::Rect,
            Shape::Ellipse,
            Shape::Triangle,
            Shape::Diamond,
            Shape::Star,
        ]
        .map(|shape| Figure {
            transform: None,
            alpha: 255,
            shape,
            pos: Point { x: -7, y: 33 },
            size: Point { x: 101, y: 55 },
            rgb: 0x0012ab,
        });
        let turn = Figure {
            transform: vetorim_core::Affine::local(Point { x: 50, y: 10 }, 90., 2., -1.),
            ..figures[0].clone()
        };
        assert!(stage(0, &[turn]).contains("matrix(0 2 1 -0 50 10)"));
        let path = vetorim_core::ClosedPath::new(
            [
                Point { x: 0, y: 0 },
                Point { x: 10000, y: 0 },
                Point { x: 0, y: 10000 },
            ]
            .map(vetorim_core::Knot::corner)
            .to_vec(),
        )
        .unwrap();
        let custom = Figure {
            shape: Shape::Path(path),
            size: Point { x: 150, y: 100 },
            ..figures[0].clone()
        };
        assert!(stage(0, &[custom]).contains("0.000,0.000 150.000,0.000 0.000,100.000"));
        let faded = Figure {
            transform: None,
            alpha: 51,
            ..figures[0].clone()
        };
        assert!(stage(0, &[faded]).contains(r#"fill-opacity="0.2""#));
        let image = stage(0x000002, &figures);
        assert!(!image.contains("fill-opacity"));
        let mut lines = image.lines();
        assert!(lines.next().unwrap().contains("viewBox=\"0 0 900 540\""));
        assert!(lines.next().unwrap().contains("#000002"));
        assert!(
            lines
                .next()
                .unwrap()
                .contains("width=\"101\" height=\"55\"")
        );
        assert!(lines.next().unwrap().contains("rx=\"50.5\" ry=\"27.5\""));
        assert!(lines.next().unwrap().contains("50,0 0,55 101,55"));
        assert!(lines.next().unwrap().contains("101.000,27.500"));
        assert!(lines.next().unwrap().contains("63.125,19.250"));
        assert_eq!(lines.next(), Some("</svg>"));
        assert_eq!(
            image.matches("translate(-7 33)\" fill=\"#0012AB\"").count(),
            5
        );
    }
}
