//! Import a flat SVG drawing as independent, editable layers.
use super::{Object, Point, Shape, Studio};
use std::{collections::BTreeMap, io::Read, path::PathBuf};
use vetorim_format::{ClosedPath, Knot};
use xml::reader::{ParserConfig2, XmlEvent};

const LIMIT: u64 = 512 * 1024;
type Attrs = BTreeMap<String, String>;

fn integer(text: &str) -> Result<i32, String> {
    text.parse::<i32>()
        .ok()
        .filter(|v| (-10000..=10000).contains(v))
        .ok_or_else(|| "Expected an integer SVG coordinate within +/-10000".into())
}

fn number(attrs: &mut Attrs, key: &str) -> Result<i32, String> {
    attrs.remove(key).map_or(Ok(0), |s| integer(&s))
}

fn coordinates(text: &str) -> Result<Vec<i32>, String> {
    let trimmed = text.trim();
    if trimmed.starts_with(',')
        || trimmed.ends_with(',')
        || trimmed.split(',').any(|part| part.trim().is_empty())
    {
        return Err("Invalid SVG point separator".into());
    }
    trimmed
        .replace(',', " ")
        .split_ascii_whitespace()
        .map(integer)
        .collect()
}

fn polygon(text: &str) -> Result<(Shape, Point, Point), String> {
    let coords = coordinates(text)?;
    if !(6..=64).contains(&coords.len()) || !coords.len().is_multiple_of(2) {
        return Err("Expected 3 through 32 SVG point pairs".into());
    }
    normalize(
        coords
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&[x, y]| Knot::corner(Point { x, y }))
            .collect(),
    )
}

// A segment ending at the start supplies the incoming handle of the first knot.
fn path_data(data: &str) -> Result<(Shape, Point, Point), String> {
    let mut input = data.trim();
    let mut knots: Vec<Knot> = Vec::new();
    loop {
        let command = input
            .chars()
            .next()
            .ok_or("Expected a closed SVG path ending in Z")?;
        input = &input[command.len_utf8()..];
        if matches!(command, 'Z' | 'z') {
            if !input.trim().is_empty() {
                return Err("Expected a single SVG contour".into());
            }
            break;
        }
        let length = input
            .find(|c: char| c.is_ascii_alphabetic())
            .unwrap_or(input.len());
        let coords = coordinates(&input[..length])?;
        input = &input[length..];
        let knot = match (command, coords.as_slice()) {
            ('M', [x, y]) if knots.is_empty() => Knot::corner(Point { x: *x, y: *y }),
            ('L', [x, y]) if !knots.is_empty() => Knot::corner(Point { x: *x, y: *y }),
            ('C', [a, b, c, d, x, y]) if !knots.is_empty() => {
                knots.last_mut().unwrap().outgoing = Point { x: *a, y: *b };
                Knot {
                    incoming: Point { x: *c, y: *d },
                    ..Knot::corner(Point { x: *x, y: *y })
                }
            }
            _ => return Err(
                "Expected explicit absolute SVG commands M, L, C and Z with integer coordinates"
                    .into(),
            ),
        };
        if let Some(first) = knots.first_mut()
            && first.anchor == knot.anchor
        {
            if !matches!(input.trim(), "Z" | "z") {
                return Err("Expected Z after returning to the start".into());
            }
            first.incoming = knot.incoming;
        } else {
            if knots.len() >= 32 {
                return Err("Maximum 32 SVG anchors".into());
            }
            knots.push(knot);
        }
    }
    normalize(knots)
}

fn normalize(mut knots: Vec<Knot>) -> Result<(Shape, Point, Point), String> {
    if !(3..=32).contains(&knots.len()) {
        return Err("Expected 3 through 32 SVG anchors".into());
    }
    let mut min = knots[0].anchor;
    let mut max = min;
    for p in knots
        .iter()
        .flat_map(|k| [k.anchor, k.incoming, k.outgoing])
    {
        min.x = min.x.min(p.x);
        min.y = min.y.min(p.y);
        max.x = max.x.max(p.x);
        max.y = max.y.max(p.y);
    }
    let size = Point {
        x: max.x - min.x,
        y: max.y - min.y,
    };
    if !(1..=10000).contains(&size.x) || !(1..=10000).contains(&size.y) {
        return Err("Invalid SVG path bounds".into());
    }
    for knot in &mut knots {
        for p in [&mut knot.anchor, &mut knot.incoming, &mut knot.outgoing] {
            p.x = ((p.x - min.x) * 10000 + size.x / 2) / size.x;
            p.y = ((p.y - min.y) * 10000 + size.y / 2) / size.y;
        }
    }
    Ok((Shape::Path(ClosedPath::new(knots)?), min, size))
}

fn layer(tag: &str, mut attrs: Attrs, index: usize) -> Result<Object, String> {
    let id = attrs
        .remove("id")
        .unwrap_or_else(|| format!("svg{}", index + 1));
    let color = attrs.remove("fill").unwrap_or_else(|| "#000000".into());
    vetorim_format::rgb(&color)?;
    let mut alpha = 1.;
    for key in ["fill-opacity", "opacity"] {
        if let Some(value) = attrs.remove(key) {
            alpha *= value
                .parse::<f64>()
                .ok()
                .filter(|v| (0.0..=1.0).contains(v))
                .ok_or("Expected SVG opacity from 0 to 1")?;
        }
    }
    let (shape, pos, size) = match tag {
        "rect" => (
            Shape::Rect,
            Point {
                x: number(&mut attrs, "x")?,
                y: number(&mut attrs, "y")?,
            },
            Point {
                x: number(&mut attrs, "width")?,
                y: number(&mut attrs, "height")?,
            },
        ),
        "circle" | "ellipse" => {
            let (x, y) = (number(&mut attrs, "cx")?, number(&mut attrs, "cy")?);
            let (rx, ry) = if tag == "circle" {
                let radius = number(&mut attrs, "r")?;
                (radius, radius)
            } else {
                (number(&mut attrs, "rx")?, number(&mut attrs, "ry")?)
            };
            (
                Shape::Ellipse,
                Point {
                    x: x - rx,
                    y: y - ry,
                },
                Point {
                    x: rx * 2,
                    y: ry * 2,
                },
            )
        }
        "path" => path_data(&attrs.remove("d").ok_or("Missing SVG path data")?)?,
        "polygon" => polygon(&attrs.remove("points").ok_or("Missing polygon points")?)?,
        _ => return Err(format!("Unsupported SVG element {tag}")),
    };
    if let Some(key) = attrs.keys().next() {
        return Err(format!("Unsupported SVG attribute {key}"));
    }
    Ok(Object {
        video_frame_ms: None,
        pcm8: Vec::new(),
        id,
        color,
        shape,
        pos,
        size,
        angle: 0,
        scale_x_percent: 100,
        scale_y_percent: 100,
        opacity: (alpha * 100.).round() as u8,
        gradient: None,
        parent: None,
        motion: None,
        on_click: None,
        key: None,
        code: None,
    })
}

fn decode(bytes: &[u8], available: usize) -> Result<Vec<Object>, String> {
    if bytes.len() > LIMIT as usize {
        return Err("SVG exceeds 512 KiB".into());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "Expected UTF-8 SVG")?;
    if text.contains("<!DOCTYPE") || text.contains('&') || text.contains('\0') {
        return Err("SVG declarations and entities are unsupported".into());
    }
    let reader = ParserConfig2::new()
        .allow_multiple_root_elements(false)
        .max_attributes(16)
        .max_attribute_length(4096)
        .max_name_length(128)
        .create_reader(bytes);
    let mut layers = Vec::new();
    let mut depth = 0usize;
    let mut namespace = None;
    for event in reader {
        match event.map_err(|e| format!("Invalid SVG: {e}"))? {
            XmlEvent::StartDocument { encoding, .. } if encoding.eq_ignore_ascii_case("UTF-8") => {}
            XmlEvent::Whitespace(_) | XmlEvent::Comment(_) | XmlEvent::EndDocument => {}
            XmlEvent::StartElement {
                name, attributes, ..
            } => {
                if depth == 0 {
                    namespace = name.namespace.clone();
                }
                if depth > 1
                    || name.namespace != namespace
                    || !matches!(
                        namespace.as_deref(),
                        None | Some("http://www.w3.org/2000/svg")
                    )
                {
                    return Err("Expected flat SVG shapes".into());
                }
                let mut attrs = Attrs::new();
                for attr in attributes {
                    if attr.name.namespace.is_some()
                        || attr.name.prefix.is_some()
                        || attrs.insert(attr.name.local_name, attr.value).is_some()
                    {
                        return Err("Invalid SVG attribute".into());
                    }
                }
                if depth == 0 {
                    if name.local_name != "svg"
                        || attrs.iter().any(|(key, value)| match key.as_str() {
                            "width" => value != "900",
                            "height" => value != "540",
                            "viewBox" => {
                                value.split_ascii_whitespace().ne(["0", "0", "900", "540"])
                            }
                            "version" => value != "1.1",
                            _ => true,
                        })
                    {
                        return Err("Expected SVG with a 900 by 540 stage and no transforms".into());
                    }
                } else {
                    if layers.len() >= available {
                        return Err("Not enough room for SVG layers".into());
                    }
                    layers.push(layer(&name.local_name, attrs, layers.len())?);
                }
                depth += 1;
            }
            XmlEvent::EndElement { .. } => depth -= 1,
            _ => return Err("Unsupported SVG content or encoding".into()),
        }
    }
    if layers.is_empty() {
        return Err("SVG has no supported shapes".into());
    }
    Ok(layers)
}

impl Studio {
    pub(super) fn import_svg(
        &mut self,
        choose: impl FnOnce() -> Result<Option<PathBuf>, String>,
    ) -> Result<String, String> {
        self.import_artwork(choose, false)
    }
    pub(super) fn import_artwork(
        &mut self,
        choose: impl FnOnce() -> Result<Option<PathBuf>, String>,
        bmp: bool,
    ) -> Result<String, String> {
        let ext = if bmp { "bmp" } else { "svg" };
        if self.preview
            || self.drag.is_some()
            || self.drag_start.is_some()
            || self.targeting
            || self.choosing_action.is_some()
            || self.choosing_parent
            || self.pending_stop.is_some()
            || self.pen.is_some()
            || self.vertices.is_some()
        {
            return Err("Finish the current edit and return to Design first".into());
        }
        let Some(path) = choose()? else {
            return Ok(if bmp {
                "BMP import cancelled"
            } else {
                "SVG import cancelled"
            }
            .into());
        };
        if !path
            .extension()
            .is_some_and(|actual| actual.eq_ignore_ascii_case(ext))
            || !path
                .symlink_metadata()
                .map_err(|e| e.to_string())?
                .is_file()
        {
            return Err(format!("Choose a regular .{ext} file"));
        }
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        let file = super::browser::open_regular(&path)?;
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
        let mut bytes = Vec::new();
        let limit = if bmp { super::image::LIMIT } else { LIMIT };
        file.take(limit + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        let mut next = self.source.clone();
        let start = next.objects.len();
        let shapes = if bmp {
            super::image::decode(&bytes, &next.objects)?
        } else {
            decode(&bytes, 512 - start)?
        };
        let count = shapes.len();
        next.objects.extend(shapes);
        if let Some(script) = &self.controller {
            Self::link_scene(&next, script)?;
        }
        if bmp {
            let id = next.objects[start].id.clone();
            self.commit_tree(next, start)?;
            return Ok(format!("Imported {id} with {} rectangles", count - 1));
        }
        self.commit_tree(next, start + count - 1)?;
        Ok(format!("Imported {count} SVG layers"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Input, Scene};
    fn sample() -> Result<Option<PathBuf>, String> {
        Ok(Some("../../examples/capsule.svg".into()))
    }
    #[test]
    fn image_wrong_extension_preserves_history() {
        let mut s = Studio::new(Scene::parse(crate::EMPTY).unwrap()).unwrap();
        s.import_svg(sample).unwrap();
        s.restore(false).unwrap();
        let original = s.source.clone();
        for (bmp, name, ext) in [(true, "capsule.svg", "bmp"), (false, "lagoon.bmp", "svg")] {
            let error = s
                .import_artwork(|| Ok(Some(format!("../../examples/{name}").into())), bmp)
                .unwrap_err();
            assert_eq!(error, format!("Choose a regular .{ext} file"));
            assert!(s.source == original && s.undo.is_empty());
        }
        s.restore(true).unwrap();
        assert_eq!(s.source.objects.len(), 8);
    }

    #[test]
    fn svg_transaction_preserves_controller_and_history() {
        let mut s =
            Studio::new(Scene::parse(include_bytes!("../../../examples/glass.json")).unwrap())
                .unwrap()
                .with_controller(std::path::Path::new("../../examples/glass.vts"))
                .unwrap();
        let original = s.source.clone();
        let script = s.controller.clone();
        s.import_svg(|| Ok(None)).unwrap();
        assert!(s.undo.is_empty());
        s.import_svg(sample).unwrap();
        assert_eq!(s.source.objects.len(), 10);
        assert!(s.source.objects[..2] == original.objects);
        assert_eq!(s.source.objects[3].opacity, 60);
        assert_eq!(s.source.objects[9].opacity, 80);
        assert!(matches!(s.source.objects[6].shape, Shape::Path(_)));
        assert_eq!(s.selected, Some(9));
        let expanded = s.source.clone();
        assert!(s.import_svg(sample).is_err());
        assert!(s.source == expanded && s.undo.len() == 1);
        s.restore(false).unwrap();
        assert!(s.source == original);
        s.restore(true).unwrap();
        assert!(s.source == expanded && s.controller == script);
        s.handle(&Input::Key(32)).unwrap();
        assert!(s.preview);
        assert!(s.import_svg(|| panic!("unexpected picker")).is_err());
        s.handle(&Input::Key(32)).unwrap();
        assert!(s.source == expanded);
    }

    #[test]
    fn svg_closed_cubic_handles_survive_edit_and_reload() {
        use crate::Arrow;
        let mut s = Studio::new(Scene::parse(crate::EMPTY).unwrap()).unwrap();
        s.import_svg(|| Ok(Some("../../examples/drop.svg".into())))
            .unwrap();
        let original = s.source.clone();
        let knots = |scene: &Scene| match &scene.objects[1].shape {
            Shape::Path(p) => p.knots().to_vec(),
            _ => panic!("expected imported path"),
        };
        let mut expected = knots(&original);
        assert_eq!(expected.len(), 4);
        assert_eq!(expected[0].incoming, Point { x: 4286, y: 1000 });
        assert_eq!(expected[3].outgoing, Point { x: 3571, y: 2333 });
        s.update(
            &[
                Input::Key(89),
                Input::Key(50),
                Input::Arrow(Arrow::Right),
                Input::Key(13),
            ],
            0,
        );
        let edited = knots(&s.source);
        assert!(edited[0].incoming.x > expected[0].incoming.x);
        expected[0].incoming = edited[0].incoming;
        assert_eq!(edited, expected);
        s.restore(false).unwrap();
        assert!(s.source == original);
        s.restore(true).unwrap();
        let mut bytes = Vec::new();
        s.source.write_to(&mut bytes).unwrap();
        let reloaded = Scene::parse(&bytes).unwrap();
        assert_eq!(knots(&reloaded), expected);
        let mut s = Studio::new(reloaded)
            .unwrap()
            .with_controller(std::path::Path::new("../../examples/drop.vts"))
            .unwrap();
        s.update(&[Input::Key(32), Input::Arrow(Arrow::Right)], 0);
        assert_eq!(
            s.engine.active_position("drop"),
            Some(Point { x: 260, y: 110 })
        );
    }

    #[test]
    fn svg_explicit_path_grammar() {
        for invalid in [
            "",
            "Z",
            "M0 0 L80 0 L0 80",
            "M0 0 L80 0 L0 80Z M0 0Z",
            "M0 0 L80 0 L0 80 Z Z",
            "M0 0 L80 0 L0 80 L0 0 L1 1 Z",
            "M0 0 L80 0 C1 2 3 4 5 Z",
            "M0 0 L80 0 L0 80 Q4 4 0 0Z",
            "M0 0 l80 0 L0 80Z",
            "M0 0 80 0 L0 80Z",
            "M0 0 L80 0 L0 80 C0,0,,3,4,0,0Z",
            "M0 0 L80 0 L0 80Z1",
            "M0 0 L50.5 0 L0 80Z",
            "M0 0 L50 0 L0 80e1Z",
        ] {
            assert!(path_data(invalid).is_err(), "{invalid}");
        }
        assert!(
            path_data("M0,0L80,0L0,80z").unwrap() == path_data("M0 0 L80 0 L0 80 L0 0 Z").unwrap()
        );
        let many = (1..=32)
            .map(|x| format!("L{x} {}", x * x))
            .collect::<String>();
        assert!(path_data(&format!("M0 0 {many}Z")).is_err());
    }

    #[test]
    fn svg_refuses_unsupported_content_and_unsafe_sizes() {
        for text in [
            "<svg/>",
            "<svg><script/></svg>",
            "<svg><path d='M0 0'/></svg>",
            "<svg><rect style='fill:red'/></svg>",
            "<svg><image href='remote'/></svg>",
            "<svg><circle onload='run()'/></svg>",
            "<svg><g><rect/></g></svg>",
            "<svg><ellipse transform='scale(2)'/></svg>",
            "<svg><rect/></svg><svg/>",
            "<!DOCTYPE svg><svg><rect/></svg>",
            "<svg><rect id='&amp;'/></svg>",
            "<svg xmlns='urn:other'><rect/></svg>",
            "<svg width='100'><circle/></svg>",
            "<svg><polygon points='1,2,3,4,5'/></svg>",
            "<svg><polygon points='1,2,,3,4,5,6'/></svg>",
            "<svg><circle r='500000000'/></svg>",
            "<svg><circle opacity='NaN'/></svg>",
            "<svg><rect fill='none'/></svg>",
            "<svg><rect/><unexpected/></svg>",
            "<svg><rect width='1' height='2'></svg>",
        ] {
            assert!(decode(text.as_bytes(), 512).is_err(), "{text}");
        }
        assert!(decode(include_bytes!("../../../examples/capsule.svg"), 7).is_err());
        assert!(decode(&vec![b' '; LIMIT as usize + 1], 512).is_err());
    }

    #[test]
    fn svg_bad_last_layer_does_not_insert_anything() {
        let mut s = Studio::new(Scene::parse(super::super::EMPTY).unwrap()).unwrap();
        let dir = crate::tests::capture_dir();
        let path = dir.join("bad.svg");
        for bad in [
            "<path d='M0 0 L10 0 L0 10'/>",
            "<rect width='10' height='0'/>",
            "<circle id='svg1' r='2'/>",
            "<circle r='-1'/>",
            "<ellipse rx='10000' ry='5'/>",
            "<rect width='5' height='5' id='bad id'/>",
        ] {
            std::fs::write(&path, format!("<svg><circle r='20'/>{bad}</svg>")).unwrap();
            assert!(s.import_svg(|| Ok(Some(path.clone()))).is_err(), "{bad}");
            assert!(s.source.objects.is_empty() && s.selected.is_none() && s.undo.is_empty());
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
