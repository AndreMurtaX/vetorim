//! Per-layer 3D overrides. Snapshots are separate from drawings and controllers.
use super::{Figure, Point, Shape};
use std::{
    fs::File,
    io::{Read, Write},
    path::{Path, PathBuf},
};

const FIELDS: [(&str, i32, i32, i32); 7] = [
    ("X", -10000, 10000, 8),
    ("Y", -10000, 10000, 8),
    ("Z", -10000, 10000, 8),
    ("WIDTH", 1, 10000, 8),
    ("HEIGHT", 1, 10000, 8),
    ("DEPTH", 1, 10000, 8),
    ("YAW", -180, 180, 5),
];
pub(super) const DEPTH: usize = 5;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Props(pub [i32; 7]);
impl Props {
    pub fn new(w: i32, h: i32) -> Self {
        Self([0, 0, 0, w, h, w, 0])
    }
    pub fn step(&mut self, key: usize, sign: i32) {
        self.assign(key, self.0[key] + FIELDS[key].3 * sign);
    }
    pub fn assign(&mut self, key: usize, value: i32) {
        self.0[key] = value.clamp(FIELDS[key].1, FIELDS[key].2);
    }
}

fn latest(drawing: &Path) -> Result<(PathBuf, u32), String> {
    let base = drawing
        .file_name()
        .and_then(|v| v.to_str())
        .ok_or("Expected UTF-8 drawing name")?;
    let parent = drawing
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let prefix = format!("{base}.v3d-");
    let mut last = 0;
    for entry in parent.read_dir().map_err(|e| e.to_string())? {
        let name = entry.map_err(|e| e.to_string())?.file_name();
        if let Some(s) = name.to_str().and_then(|n| n.strip_prefix(&prefix))
            && s.len() == 4
            && s.bytes().all(|b| b.is_ascii_digit())
        {
            last = last.max(s.parse::<u32>().unwrap());
        }
    }
    Ok((parent.join(prefix), last))
}
fn slot(prefix: &Path, index: u32) -> PathBuf {
    let mut name = prefix.as_os_str().to_owned();
    name.push(format!("{index:04}"));
    name.into()
}
pub(super) fn save(drawing: &Path, ids: &[String], props: &[Props]) -> Result<u32, String> {
    let (prefix, n) = latest(drawing)?;
    if n >= 9999 {
        return Err("All snapshot slots occupied".into());
    }
    let mut data = String::from("Vetorim3D 1\n");
    for (id, p) in ids.iter().zip(props) {
        data.push_str(id);
        for value in p.0 {
            data.push_str(&format!(" {value}"));
        }
        data.push('\n');
    }
    let path = slot(&prefix, n + 1);
    File::create_new(path)
        .and_then(|mut f| f.write_all(data.as_bytes()))
        .map_err(|e| e.to_string())?;
    Ok(n + 1)
}
pub(super) fn load(drawing: &Path, ids: &[String]) -> Result<(u32, Vec<Props>), String> {
    let (prefix, n) = latest(drawing)?;
    if n == 0 {
        return Err("No saved 3D settings".into());
    }
    let path = slot(&prefix, n);
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let file = crate::browser::open_regular(&path)?;
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    let file = {
        if !path
            .symlink_metadata()
            .map_err(|e| e.to_string())?
            .is_file()
        {
            return Err("Expected a regular snapshot".into());
        }
        File::open(path).map_err(|e| e.to_string())?
    };
    let mut data = String::new();
    file.take(8193)
        .read_to_string(&mut data)
        .map_err(|e| e.to_string())?;
    if data.len() > 8192 || !data.ends_with('\n') {
        return Err("Invalid snapshot length".into());
    }
    Ok((n, decode(&data, ids)?))
}
fn decode(data: &str, ids: &[String]) -> Result<Vec<Props>, String> {
    let mut lines = data.lines();
    if lines.next() != Some("Vetorim3D 1") {
        return Err("Unknown snapshot version".into());
    }
    let mut result = vec![None; ids.len()];
    for line in lines {
        let mut fields = line.split_ascii_whitespace();
        let id = fields.next().ok_or("Missing ID")?;
        let i = ids.iter().position(|v| v == id).ok_or("Unknown layer ID")?;
        let mut values = [0; 7];
        for (value, (_, low, high, _)) in values.iter_mut().zip(FIELDS) {
            *value = fields
                .next()
                .and_then(|s| s.parse().ok())
                .filter(|n| (low..=high).contains(n))
                .ok_or("Invalid 3D value")?;
        }
        if fields.next().is_some() || result[i].replace(Props(values)).is_some() {
            return Err("Duplicate layer or extra fields".into());
        }
    }
    result
        .into_iter()
        .collect::<Option<_>>()
        .ok_or_else(|| "Missing layer".into())
}

#[derive(Clone, Copy)]
pub(super) enum Action {
    Step(usize, i32),
    Reset,
    Save,
    Load,
    Close,
    Ignore,
}
const PANEL: i32 = 248;
const TOP: i32 = 61;
const ROW: i32 = 42;
pub(super) fn hit(origin: i32, point: Point) -> Option<Action> {
    let x = point.x - origin;
    let y = point.y - TOP;
    if !(0..PANEL).contains(&x) || !(0..416).contains(&y) {
        return None;
    }
    Some(match (x, y) {
        (208..238, 8..38) => Action::Close,
        (_, 48..342) if (y - 48) % ROW < 34 => {
            let i = ((y - 48) / ROW) as usize;
            match x {
                92..122 => Action::Step(i, -1),
                208..238 => Action::Step(i, 1),
                _ => Action::Ignore,
            }
        }
        (10..120, 350..382) => Action::Save,
        (128..238, 350..382) => Action::Load,
        (10..238, 385..413) => Action::Reset,
        _ => Action::Ignore,
    })
}

pub(super) fn rect(figures: &mut Vec<Figure>, x: i32, y: i32, w: i32, h: i32, rgb: u32) {
    figures.push(Figure {
        shape: Shape::Rect,
        pos: Point { x, y },
        size: Point { x: w, y: h },
        rgb,
        alpha: 255,
        gradient: None,
        transform: None,
    });
}
pub(super) fn text(figures: &mut Vec<Figure>, x: i32, y: i32, label: &str, rgb: u32) {
    figures.push(Figure {
        shape: Shape::Text(label.to_owned().try_into().unwrap()),
        pos: Point { x, y },
        size: Point {
            x: label.len() as i32 * 12 - 2,
            y: 14,
        },
        rgb,
        alpha: 255,
        gradient: None,
        transform: None,
    });
}
pub(super) fn panel(f: &mut Vec<Figure>, left: i32, id: &str, p: Props) {
    const WHITE: u32 = 0xf0f6ff;
    const MINT: u32 = 0x6ffadb;
    const BUTTON: u32 = 0x263e60;
    rect(f, left, TOP, PANEL, 416, 0x14223b);
    rect(f, left, TOP, PANEL, 3, MINT);
    let name = id[..id.len().min(15)]
        .to_ascii_uppercase()
        .replace('_', "-");
    text(f, left + 12, TOP + 16, &name, 0xffcc55);
    rect(f, left + 208, TOP + 8, 30, 30, BUTTON);
    text(f, left + 218, TOP + 16, "X", WHITE);
    for (i, (label, _, _, _)) in FIELDS.iter().enumerate() {
        let y = TOP + 48 + i as i32 * ROW;
        text(
            f,
            left + 12,
            y + 10,
            label,
            if i == DEPTH { MINT } else { WHITE },
        );
        for (x, symbol) in [(92, "-"), (208, "+")] {
            rect(f, left + x, y, 30, 34, BUTTON);
            text(f, left + x + 10, y + 10, symbol, MINT);
        }
        let value = p.0[i].to_string();
        text(
            f,
            left + 166 - value.len() as i32 * 6,
            y + 10,
            &value,
            WHITE,
        );
    }
    rect(f, left + 10, TOP + 350, 110, 32, MINT);
    rect(f, left + 128, TOP + 350, 110, 32, BUTTON);
    text(f, left + 42, TOP + 359, "SAVE", 0x10192f);
    text(f, left + 160, TOP + 359, "LOAD", WHITE);
    text(f, left + 53, TOP + 392, "RESET OBJECT", 0xa5bddb);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strict_ids_ranges_and_version() {
        let ids = vec!["a".to_owned(), "b".to_owned()];
        let line = "a 0 0 0 20 40 32 5";
        for bad in [
            line,
            "b 0 0 0 40 60 60 181",
            "b 0 0 0 40 60 0 0",
            "b 0 0 0 40 60 1 0 extra",
            "c 0 0 0 40 60 1 0",
            "",
        ] {
            assert!(decode(&format!("Vetorim3D 1\n{line}\n{bad}"), &ids).is_err());
        }
        assert!(decode("Vetorim3D 2", &[]).is_err());
        let mut p = Props::new(1, 1);
        for (i, (_, min, max, _)) in FIELDS.iter().enumerate() {
            p.0[i] = *min;
            p.step(i, -1);
            assert_eq!(p.0[i], *min);
            p.0[i] = *max;
            p.step(i, 1);
            assert_eq!(p.0[i], *max);
        }
    }
}
