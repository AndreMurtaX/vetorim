use vetorim_format::Arrow;
use vetorim_render::{
    Input::{Capture, Key, New, Open, Redo, Resize, ShiftKey, Undo},
    Menus,
};

pub const STUDIO: Menus = &[
    (
        "&File",
        &[
            ("New project\tCtrl+N", New),
            ("Open source...\tCtrl+O", Open),
            ("Save paused or final frame...\tCtrl+B", Capture),
            ("Save source as...\tShift+S", ShiftKey(83)),
            ("Export as...\tShift+E", ShiftKey(69)),
            ("Save new source\tS", Key(83)),
            ("Export for Player\tE", Key(69)),
        ],
    ),
    (
        "&Edit",
        &[
            ("Undo\tCtrl+Z", Undo),
            ("Redo\tCtrl+Y", Redo),
            ("Select next layer\tTab", Key(9)),
            ("Select previous layer\tShift+Tab", ShiftKey(9)),
            ("Center on stage\tHome", Key(36)),
            ("Move left one pixel\tShift+Left", ShiftKey(37)),
            ("Move up one pixel\tShift+Up", ShiftKey(38)),
            ("Move right one pixel\tShift+Right", ShiftKey(39)),
            ("Move down one pixel\tShift+Down", ShiftKey(40)),
            ("Duplicate\tD", Key(68)),
            ("Move forward\tPage Up", Key(33)),
            ("Move backward\tPage Down", Key(34)),
            ("Choose parent...\tP", Key(80)),
            ("Detach\tU", Key(85)),
            ("Delete\tDel", Key(46)),
        ],
    ),
    (
        "&Shape",
        &[
            ("Rectangle\t1", Key(49)),
            ("Ellipse\t2", Key(50)),
            ("Triangle\t3", Key(51)),
            ("Diamond\tX", Key(88)),
            ("Star\tV", Key(86)),
            ("Choose fill...\tI", Key(73)),
            ("Choose background...\tO", Key(79)),
            ("Cycle background\tH", Key(72)),
            ("Cycle color\tC", Key(67)),
            ("Narrower\tCtrl+Left", Resize(Arrow::Left)),
            ("Wider\tCtrl+Right", Resize(Arrow::Right)),
            ("Shorter\tCtrl+Up", Resize(Arrow::Up)),
            ("Taller\tCtrl+Down", Resize(Arrow::Down)),
            ("Grow\t+", Key(187)),
            ("Shrink\t-", Key(189)),
        ],
    ),
    (
        "&Motion",
        &[
            ("Animate or toggle autoplay\tA", Key(65)),
            ("Toggle smooth or linear motion\tM", Key(77)),
            ("Previous destination\tJ", Key(74)),
            ("Next destination\tL", Key(76)),
            ("Add destination...\tK", Key(75)),
            ("Remove last extra destination\tBackspace", Key(8)),
            ("Decrease selected leg weight\t8", Key(56)),
            ("Increase selected leg weight\t9", Key(57)),
            ("Decrease return weight\tShift+8", ShiftKey(56)),
            ("Increase return weight\tShift+9", ShiftKey(57)),
            ("Shorten period\tLeft", Key(37)),
            ("Lengthen period\tRight", Key(39)),
        ],
    ),
    (
        "&Action",
        &[
            ("Cycle time limit\tT", Key(84)),
            ("Cycle arrow binding\tW", Key(87)),
            ("Toggle collection\tG", Key(71)),
            ("Bind toggle...\t4", Key(52)),
            ("Bind play...\t5", Key(53)),
            ("Bind pause...\t6", Key(54)),
            ("Bind reset...\t7", Key(55)),
            ("Bind reverse...\tQ", Key(81)),
            ("Append toggle...\tShift+4", ShiftKey(52)),
            ("Append play...\tShift+5", ShiftKey(53)),
            ("Append pause...\tShift+6", ShiftKey(54)),
            ("Append reset...\tShift+7", ShiftKey(55)),
            ("Append reverse...\tShift+Q", ShiftKey(81)),
            ("Clear all click actions\t0", Key(48)),
        ],
    ),
    (
        "&Playback",
        &[
            ("Preview or edit\tSpace", Key(32)),
            ("Pause or resume preview\tF", Key(70)),
            ("Step 100 ms\tN", Key(78)),
            ("Inspect from start\tB", Key(66)),
            ("Restart preview\tR", Key(82)),
        ],
    ),
];

#[test]
fn choose_colors() {
    use super::{Scene, Studio};
    let mut s =
        Studio::new(Scene::parse(include_bytes!("../../../examples/empty.json")).unwrap()).unwrap();
    let command = |label| {
        STUDIO
            .iter()
            .flat_map(|(_, items)| items.iter())
            .find(|(name, _)| *name == label)
            .unwrap()
            .1
    };
    let fill = command("Choose fill...\tI");
    let sky = command("Choose background...\tO");
    assert_eq!((fill, sky), (Key(73), Key(79)));
    s.picker = |_| panic!("Dialog must stay closed");
    assert!(s.handle(&fill).is_err());
    s.update(&[Key(32), sky, fill, Key(32)], 500);
    assert!(s.undo.is_empty());
    s.picker = |rgb| {
        assert_eq!(rgb, 0x182439);
        Ok(Some(0xcdef02))
    };
    let f = s.update(&[sky, Key(50)], 0);
    assert_eq!(f.background, 0xcdef02);
    let before = s.source.clone();
    s.picker = |rgb| {
        assert_eq!(rgb, 0xff7966);
        Ok(None)
    };
    s.handle(&fill).unwrap();
    s.picker = |rgb| Ok(Some(rgb));
    s.handle(&fill).unwrap();
    s.picker = |_| Err("dialog failed".into());
    assert!(s.handle(&sky).is_err());
    assert!(before == s.source && s.undo.len() == 2);
    s.picker = |_| Ok(Some(0x003a11));
    s.handle(&fill).unwrap();
    assert_eq!(s.source.objects[0].color, "#003A11");
    s.handle(&Undo).unwrap();
    assert!(before == s.source);
    s.handle(&Redo).unwrap();
    assert_eq!(s.engine.frame()[0].rgb, 0x003a11);
}

#[test]
fn playback_shortcuts() {
    let (_, items) = STUDIO
        .iter()
        .find(|(name, _)| *name == "&Playback")
        .unwrap();
    let bindings: Vec<_> = items
        .iter()
        .map(|(label, input)| (label.split_once('\t').unwrap().1, *input))
        .collect();
    assert_eq!(
        bindings,
        [
            ("Space", Key(32)),
            ("F", Key(70)),
            ("N", Key(78)),
            ("B", Key(66)),
            ("R", Key(82))
        ]
    );
}

#[test]
fn menu_authoring() {
    use super::{Input, Point, Scene, Studio};
    let item = |name: &str| {
        STUDIO
            .iter()
            .flat_map(|(_, items)| items.iter())
            .find(|(label, _)| label.split('\t').next() == Some(name))
            .unwrap()
            .1
    };
    let mut s =
        Studio::new(Scene::parse(include_bytes!("../../../examples/empty.json")).unwrap()).unwrap();
    assert_eq!(item("Save paused or final frame..."), Input::Capture);
    assert_eq!(item("New project"), Input::New);
    assert_eq!(item("Open source..."), Input::Open);
    assert_eq!(item("Save source as..."), ShiftKey(83));
    assert_eq!(item("Export as..."), ShiftKey(69));
    let bg = item("Cycle background");
    assert_eq!(bg, Key(72));
    let initial = s.source.clone();
    let f = s.update(&[bg], 0);
    assert!(f.dirty && f.background == 0x10192F && s.selected.is_none());
    s.update(&[Undo], 0);
    assert!(s.source == initial);
    s.update(&[Redo, Key(32), bg, Key(32)], 0);
    assert_eq!(s.source.background, "#10192F");
    s.update(&[bg; 5], 0);
    assert!(s.source == initial);
    let center = Point { x: 450, y: 270 };
    let left = Point { x: 120, y: 270 };
    s.update(
        &[
            item("Ellipse"),
            Input::Down(center),
            Input::Drag(left),
            Input::Up,
            item("Animate or toggle autoplay"),
            item("Rectangle"),
            item("Bind reset..."),
            Input::Down(left),
            Input::Up,
            item("Append play..."),
            Input::Down(left),
            Input::Up,
        ],
        0,
    );
    assert_eq!(
        s.source.objects[1].on_click.as_deref(),
        Some("reset obj1; play obj1")
    );
    s.update(&[item("Undo")], 0);
    assert_eq!(s.source.objects[1].on_click.as_deref(), Some("reset obj1"));
    let source = s.source.clone();
    s.update(
        &[
            item("Preview or edit"),
            item("Delete"),
            item("Ellipse"),
            item("Redo"),
        ],
        0,
    );
    assert!(s.preview && source == s.source);
    s.update(&[item("Inspect from start")], 700);
    assert!(s.paused && s.engine.elapsed_ms() == 0);
    s.update(&[item("Step 100 ms")], 700);
    assert!(s.paused && s.engine.elapsed_ms() == 100);
    s.update(&[item("Pause or resume preview")], 500);
    assert!(!s.paused && s.engine.elapsed_ms() == 100);
    s.update(&[item("Preview or edit"), item("Redo")], 0);
    assert_eq!(
        s.source.objects[1].on_click.as_deref(),
        Some("reset obj1; play obj1")
    );
}
