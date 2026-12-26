//! Draw the Studio header outside the stage buffer. All pointer positions are client pixels.
use super::*;

pub(super) const SIZE: i32 = 48;
const START: i32 = 104;
const STEP: i32 = 99;
fn button(i: usize) -> RECT {
    let left = START + i as i32 * STEP;
    RECT {
        left,
        top: 7,
        right: left + 93,
        bottom: 41,
    }
}
pub(super) fn hit(p: Point) -> Option<usize> {
    (0..8).find(|&i| {
        let r = button(i);
        (r.left..r.right).contains(&p.x) && (r.top..r.bottom).contains(&p.y)
    })
}
pub(super) const PANEL: i32 = 252;
fn area(x: i32, y: i32, w: i32, h: i32) -> RECT {
    RECT {
        left: WIDTH + x,
        top: y,
        right: WIDTH + x + w,
        bottom: y + h,
    }
}
fn property_button(i: usize) -> RECT {
    match i {
        8 => area(14, 334, 108, 34),
        9 => area(130, 334, 108, 34),
        _ => area(162 + (i % 2) as i32 * 40, 146 + (i / 2) as i32 * 40, 36, 32),
    }
}
const PREVIOUS: usize = 18;
const NEXT: usize = 19;
const ROW: usize = 20;
fn layer_rect(i: usize) -> RECT {
    match i {
        PREVIOUS => area(166, 399, 32, 30),
        NEXT => area(206, 399, 32, 30),
        _ => area(10, 435 + (i - ROW) as i32 * 32, 232, 30),
    }
}
fn layer_action(page: &LayerPage, i: usize) -> Option<usize> {
    match i {
        PREVIOUS => page.previous,
        NEXT => page.next,
        _ => page.rows.get(i - ROW).map(|row| row.index),
    }
}
pub(super) fn control(p: Point, bar: &CommandBar) -> Option<usize> {
    if p.x < WIDTH {
        return hit(p);
    }
    if p.y >= 399 {
        let page = bar.layers.as_ref()?;
        return (PREVIOUS..ROW + page.rows.len()).find(|&i| {
            let r = layer_rect(i);
            layer_action(page, i).is_some()
                && (r.left..r.right).contains(&p.x)
                && (r.top..r.bottom).contains(&p.y)
        });
    }
    bar.properties.as_ref()?;
    (0..10)
        .find(|&i| {
            let r = property_button(i);
            (r.left..r.right).contains(&p.x) && (r.top..r.bottom).contains(&p.y)
        })
        .map(|i| 8 + i)
}
pub(super) fn action(bar: &CommandBar, i: usize) -> Input {
    if i < 8 {
        bar.buttons[i].1
    } else if i >= PREVIOUS {
        Input::SelectLayer(
            layer_action(bar.layers.as_ref().expect("layer page"), i).expect("layer hit"),
        )
    } else {
        bar.properties.as_ref().expect("property hit").actions[i - 8]
    }
}
pub(super) fn matches_target(i: usize, bar: Option<&CommandBar>, original: &CommandBar) -> bool {
    let Some(bar) = bar else { return false };
    if bar.mode != original.mode || bar.buttons != original.buttons {
        return false;
    }
    if i < 8 {
        return true;
    }
    if i >= PREVIOUS {
        return bar.layers == original.layers;
    }
    matches!((&bar.properties,&original.properties),(Some(a),Some(b)) if a.index==b.index && a.id==b.id && a.actions==b.actions)
}
pub(super) unsafe fn draw(dc: HDC, bar: &CommandBar, hot: Option<usize>, pressed: Option<usize>) {
    let offset = HEIGHT + BAR;
    unsafe {
        let brush = GetStockObject(DC_BRUSH);
        let old = SelectObject(dc, brush);
        let pen = SelectObject(dc, GetStockObject(NULL_PEN));
        let fill = |rect: RECT, rgb| {
            SetDCBrushColor(dc, color(rgb));
            FillRect(dc, &rect, brush);
        };
        let text = |label: &str, mut area: RECT, rgb| {
            let chars: Vec<_> = label.encode_utf16().collect();
            SetTextColor(dc, color(rgb));
            DrawTextW(
                dc,
                chars.as_ptr(),
                chars.len() as i32,
                &mut area,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS,
            );
        };
        SetBkMode(dc, TRANSPARENT as i32);
        fill(
            RECT {
                left: 0,
                top: offset,
                right: WIDTH,
                bottom: offset + SIZE,
            },
            0x101624,
        );
        fill(
            RECT {
                left: 12,
                top: offset + 15,
                right: 16,
                bottom: offset + 33,
            },
            0x50ffdb,
        );
        text(
            bar.mode,
            RECT {
                left: 17,
                top: offset,
                right: START,
                bottom: offset + SIZE,
            },
            0xc8f7ea,
        );
        for (i, (label, _)) in bar.buttons.iter().enumerate() {
            let mut r = button(i);
            r.top += offset;
            r.bottom += offset;
            let bg = match (hot == Some(i), pressed == Some(i), i == 0) {
                (true, true, _) => 0xffcf43,
                (true, _, true) => 0xa4ffef,
                (true, _, false) => 0x415577,
                (_, _, true) => 0x50ffdb,
                _ => 0x23314a,
            };
            SetDCBrushColor(dc, color(bg));
            RoundRect(dc, r.left, r.top, r.right, r.bottom, 12, 12);
            text(
                label,
                r,
                if i == 0 || bg == 0xffcf43 {
                    0x101624
                } else {
                    0xf1f6ff
                },
            );
        }
        fill(area(0, 0, PANEL, HEIGHT + BAR + SIZE), 0x151f32);
        fill(area(0, 0, 1, HEIGHT + BAR + SIZE), 0x35445c);
        fill(area(1, 0, PANEL - 1, SIZE), 0x101624);
        text("PROPERTIES", area(12, 0, 119, SIZE), 0x50ffdb);
        if let Some(o) = &bar.properties {
            text(o.shape, area(132, 0, 108, SIZE), 0xb8c8e5);
            text(&o.id, area(12, 53, 228, 28), 0xffffff);
            text(
                &format!("Parent   {}", o.parent.as_deref().unwrap_or("Stage")),
                area(12, 80, 228, 24),
                0xb8c8e5,
            );
            fill(area(14, 112, 224, 1), 0x35445c);
            text("LOCAL POSITION & SIZE", area(14, 115, 224, 26), 0x92a9ca);
            for (row, (label, value)) in [
                ("X", o.position.x),
                ("Y", o.position.y),
                ("Width", o.size.x),
                ("Height", o.size.y),
            ]
            .iter()
            .enumerate()
            {
                let y = 146 + row as i32 * 40;
                text(label, area(10, y, 66, 32), 0xb8c8e5);
                fill(area(78, y, 78, 32), 0x101624);
                text(&value.to_string(), area(78, y, 78, 32), 0xf1f6ff);
            }
            text(
                "Move 1 px   /   Resize 10 px",
                area(12, 302, 228, 28),
                0x92a9ca,
            );
            for i in 0..10 {
                let r = property_button(i);
                let bg = match (hot == Some(i + 8), pressed == Some(i + 8)) {
                    (true, true) => 0xffcf43,
                    (true, _) => 0x415577,
                    _ => 0x263856,
                };
                SetDCBrushColor(dc, color(bg));
                RoundRect(dc, r.left, r.top, r.right, r.bottom, 10, 10);
                let label = match i {
                    8 => "Fill",
                    9 => "Rename",
                    _ if i % 2 == 0 => "−",
                    _ => "+",
                };
                text(label, r, if bg == 0xffcf43 { 0x101624 } else { 0xf1f6ff });
            }
            fill(area(24, 344, 14, 14), o.color);
            text(
                &format!("#{:06X}", o.color),
                area(14, 370, 108, 24),
                0xb8c8e5,
            );
        } else {
            text(bar.hint, area(4, 64, PANEL - 8, 32), 0xb8c8e5);
        }
        if let Some(page) = &bar.layers {
            fill(area(12, 395, 228, 1), 0x35445c);
            let title = if page.count == 0 {
                "No layers".to_owned()
            } else {
                format!("LAYERS   {} / {}", page.page + 1, page.count)
            };
            text(&title, area(6, 399, 156, 30), 0x50ffdb);
            for i in PREVIOUS..ROW + page.rows.len() {
                let r = layer_rect(i);
                let enabled = layer_action(page, i).is_some();
                let row = i.checked_sub(ROW).and_then(|index| page.rows.get(index));
                let active = row.is_some_and(|o| o.selected);
                let bg = if hot == Some(i) && pressed == Some(i) {
                    0x735022
                } else if hot == Some(i) {
                    0x415577
                } else if active {
                    0x204a51
                } else {
                    0x1c2a41
                };
                fill(r, bg);
                if let Some(row) = row {
                    if active {
                        fill(area(10, r.top, 4, 30), 0x50ffdb);
                    }
                    let indent = 12 * row.depth.min(7) as i32;
                    let mut label = area(19 + indent, r.top, 217 - indent, 30);
                    if row.depth > 0 {
                        fill(area(11 + indent, r.top + 14, 5, 2), 0x92a9ca);
                    }
                    let chars: Vec<_> = row.id.encode_utf16().collect();
                    SetTextColor(dc, color(if active { 0x83ffe6 } else { 0xe1ebfa }));
                    DrawTextW(
                        dc,
                        chars.as_ptr(),
                        chars.len() as i32,
                        &mut label,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS,
                    );
                } else {
                    text(
                        if i == PREVIOUS { "<" } else { ">" },
                        r,
                        if enabled { 0xf1f6ff } else { 0x596d88 },
                    );
                }
            }
        }
        SelectObject(dc, pen);
        SelectObject(dc, old);
    }
}

#[test]
fn toolbar_bounds() {
    for i in 0..8 {
        let r = button(i);
        assert!(r.right <= WIDTH && r.bottom <= SIZE);
        for (x, y, expected) in [
            (r.left, r.top, Some(i)),
            (r.right - 1, r.bottom - 1, Some(i)),
            (r.right, r.top, None),
            (r.left, r.bottom, None),
        ] {
            assert_eq!(hit(Point { x, y }), expected);
        }
    }
}
