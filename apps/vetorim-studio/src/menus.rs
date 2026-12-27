use vetorim_format::Arrow;
use vetorim_render::{
    Input::{AlignStage, AllTargets, Capture, Key, New, Open, Redo, Resize, ShiftKey, Undo},
    Menus,
};

pub const STUDIO: Menus = &[
    (
        "&File",
        &[
            ("New project\tCtrl+N", New),
            #[cfg(windows)]
            (
                "New Starlock game",
                vetorim_render::Input::NewTemplate("starlock"),
            ),
            #[cfg(windows)]
            (
                "New Tidepost animation",
                vetorim_render::Input::NewTemplate("tidepost"),
            ),
            ("Open source...\tCtrl+O", Open),
            #[cfg(windows)]
            (
                "Open scripted project (scene.json)...",
                vetorim_render::Input::OpenProject,
            ),
            #[cfg(windows)]
            (
                "Attach or replace controller...",
                vetorim_render::Input::AttachController,
            ),
            #[cfg(windows)]
            ("Detach controller", vetorim_render::Input::DetachController),
            ("Save paused or final frame...\tCtrl+B", Capture),
            ("Export frame as SVG...\tShift+V", ShiftKey(86)),
            ("Save source as...\tShift+S", ShiftKey(83)),
            ("Export as...\tShift+E", ShiftKey(69)),
            ("Save new source\tS", Key(83)),
            ("Copy scripted project\tF7", Key(118)),
            ("Inspect click handler\tF3", Key(114)),
            #[cfg(windows)]
            ("Edit controller copy...\tF4", Key(115)),
            ("Create controller for selection\tF8", Key(119)),
            ("Create controller for all tracks\tF9", Key(120)),
            #[cfg(windows)]
            (
                "Save selection as component...",
                vetorim_render::Input::SaveComponent,
            ),
            #[cfg(windows)]
            (
                "Insert component...",
                vetorim_render::Input::InsertComponent,
            ),
            #[cfg(windows)]
            ("Import SVG...", vetorim_render::Input::ImportSvg),
            #[cfg(windows)]
            ("Import BMP...", vetorim_render::Input::ImportBmp),
            ("Insert playback panel", vetorim_render::Input::InsertPanel),
            (
                "Create playback controller",
                vetorim_render::Input::BindPanel,
            ),
            ("Export for Player\tE", Key(69)),
            ("Export for web\tF6", Key(117)),
            ("Export for Player and web\tF11", Key(122)),
        ],
    ),
    (
        "&Edit",
        &[
            ("Undo\tCtrl+Z", Undo),
            ("Redo\tCtrl+Y", Redo),
            #[cfg(windows)]
            ("Rename layer...\tF2", Key(113)),
            ("Select next layer\tTab", Key(9)),
            ("Select previous layer\tShift+Tab", ShiftKey(9)),
            ("Transform layer...\tShift+F", ShiftKey(70)),
            ("Group layers...\tShift+M", ShiftKey(77)),
            ("Ungroup\tShift+U", ShiftKey(85)),
            ("Select parent\tShift+P", ShiftKey(80)),
            ("Select frontmost child\tShift+C", ShiftKey(67)),
            ("Select next sibling\tShift+N", ShiftKey(78)),
            ("Center on stage\tHome", Key(36)),
            (
                "Align to stage left\tCtrl+Shift+Left",
                AlignStage(Arrow::Left),
            ),
            (
                "Align to stage right\tCtrl+Shift+Right",
                AlignStage(Arrow::Right),
            ),
            ("Align to stage top\tCtrl+Shift+Up", AlignStage(Arrow::Up)),
            (
                "Align to stage bottom\tCtrl+Shift+Down",
                AlignStage(Arrow::Down),
            ),
            ("Move left one pixel\tShift+Left", ShiftKey(37)),
            ("Move up one pixel\tShift+Up", ShiftKey(38)),
            ("Move right one pixel\tShift+Right", ShiftKey(39)),
            ("Move down one pixel\tShift+Down", ShiftKey(40)),
            ("Duplicate\tD", Key(68)),
            ("Duplicate hierarchy\tShift+D", ShiftKey(68)),
            ("Move forward\tPage Up", Key(33)),
            ("Move backward\tPage Down", Key(34)),
            ("Bring hierarchy to front\tShift+Page Up", ShiftKey(33)),
            ("Send hierarchy to back\tShift+Page Down", ShiftKey(34)),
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
            #[cfg(windows)]
            ("Add text...", vetorim_render::Input::AddText),
            #[cfg(windows)]
            ("Edit text...", vetorim_render::Input::EditText),
            ("Pen tool or close path\tZ", Key(90)),
            ("Edit shape target...\tShift+Z", ShiftKey(90)),
            ("Edit path points\tY", Key(89)),
            ("Decrease opacity\t[", Key(219)),
            ("Increase opacity\t]", Key(221)),
            ("Choose fill...\tI", Key(73)),
            ("Choose gradient end...\tShift+I", ShiftKey(73)),
            ("Switch gradient axis\tShift+H", ShiftKey(72)),
            ("Restore solid fill\tShift+O", ShiftKey(79)),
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
            ("Track overview...\tShift+X", ShiftKey(88)),
            ("Rotation keys...\tShift+R", ShiftKey(82)),
            ("Opacity keys...\tShift+A", ShiftKey(65)),
            ("Animate or toggle autoplay\tA", Key(65)),
            ("Toggle smooth or linear motion\tM", Key(77)),
            ("Previous destination\tJ", Key(74)),
            ("Next destination\tL", Key(76)),
            ("Move destination earlier\tShift+J", ShiftKey(74)),
            ("Move destination later\tShift+L", ShiftKey(76)),
            ("Remove selected destination\tShift+Backspace", ShiftKey(8)),
            ("Add destination...\tK", Key(75)),
            ("Insert before destination...\tShift+K", ShiftKey(75)),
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
            ("Assign free arrows\tShift+W", ShiftKey(87)),
            ("Toggle collection\tG", Key(71)),
            ("Cycle collection goal\tShift+G", ShiftKey(71)),
            ("Require all targets\tCtrl+G", AllTargets),
            ("Show game rules\tShift+T", ShiftKey(84)),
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
            (
                "Previous frame label in preview\tPage Up",
                vetorim_render::Input::InspectLabel { previous: true },
            ),
            (
                "Next frame label in preview\tPage Down",
                vetorim_render::Input::InspectLabel { previous: false },
            ),
            ("Inspect from start\tB", Key(66)),
            ("Inspect selected destination\tShift+B", ShiftKey(66)),
            ("Restart preview\tR", Key(82)),
            ("Watch next variable\tY", Key(89)),
            ("Watch layer input\tShift+Y", ShiftKey(89)),
            ("Reload controller and play\tF5", Key(116)),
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
fn gradient_controls() {
    use super::{GradientAxis, Scene, Studio};
    let source = Scene::parse(include_bytes!("../../../examples/glass.json")).unwrap();
    let mut s = Studio::new(source.clone()).unwrap();
    let command = |label| {
        STUDIO
            .iter()
            .flat_map(|(_, items)| items.iter())
            .find(|(name, _)| *name == label)
            .unwrap()
            .1
    };
    let end = command("Choose gradient end...\tShift+I");
    let axis = command("Switch gradient axis\tShift+H");
    let solid = command("Restore solid fill\tShift+O");
    assert_eq!(
        (end, axis, solid),
        (ShiftKey(73), ShiftKey(72), ShiftKey(79))
    );
    s.selected = Some(0);
    s.picker = |rgb| {
        assert_eq!(rgb, 0xffffff);
        Ok(None)
    };
    s.handle(&end).unwrap();
    assert!(s.handle(&axis).is_err());
    s.handle(&solid).unwrap();
    assert!(s.undo.is_empty() && s.source == source);
    s.picker = |_| Ok(Some(0x224466));
    s.handle(&end).unwrap();
    assert_eq!(
        s.engine.frame()[0].gradient.unwrap().axis,
        GradientAxis::Horizontal
    );
    s.handle(&axis).unwrap();
    s.picker = |rgb| {
        assert_eq!(rgb, 0x224466);
        Ok(Some(0x334455))
    };
    s.handle(&end).unwrap();
    let edited = s.source.clone();
    assert_eq!(
        s.engine.frame()[0].gradient.unwrap().axis,
        GradientAxis::Vertical
    );
    assert_eq!(s.engine.frame()[0].gradient.unwrap().end, 0x334455);
    assert_eq!(s.engine.frame()[0].alpha, 153);
    assert!(edited.objects[1] == source.objects[1]);
    assert_eq!(s.undo.len(), 3);
    s.handle(&solid).unwrap();
    assert!(s.source == source);
    s.handle(&Undo).unwrap();
    assert!(s.source == edited);
    s.picker = |_| panic!("unexpected preview dialog");
    s.update(&[Key(32), end, axis, solid, Key(32)], 0);
    assert!(s.source == edited && !s.preview);
    s.handle(&Redo).unwrap();
    assert!(s.source == source);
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
            (
                "Page Up",
                vetorim_render::Input::InspectLabel { previous: true }
            ),
            (
                "Page Down",
                vetorim_render::Input::InspectLabel { previous: false }
            ),
            ("B", Key(66)),
            ("Shift+B", ShiftKey(66)),
            ("R", Key(82)),
            ("Y", Key(89)),
            ("Shift+Y", ShiftKey(89)),
            ("F5", Key(116))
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
    assert_eq!(item("Export frame as SVG..."), Input::ShiftKey(86));
    assert_eq!(item("Track overview..."), ShiftKey(88));
    assert_eq!(item("Rotation keys..."), ShiftKey(82));
    assert_eq!(item("Opacity keys..."), ShiftKey(65));
    assert_eq!(item("Transform layer..."), ShiftKey(70));
    assert_eq!(item("New project"), Input::New);
    assert_eq!(item("Open source..."), Input::Open);
    assert_eq!(item("Export for web"), Key(117));
    assert_eq!(item("Export for Player and web"), Key(122));
    assert_eq!(item("Copy scripted project"), Key(118));
    assert_eq!(item("Inspect click handler"), Key(114));
    #[cfg(windows)]
    assert_eq!(item("Edit controller copy..."), Key(115));
    assert_eq!(item("Create controller for selection"), Key(119));
    assert_eq!(item("Create controller for all tracks"), Key(120));
    assert_eq!(item("Insert playback panel"), Input::InsertPanel);
    assert_eq!(item("Create playback controller"), Input::BindPanel);
    #[cfg(windows)]
    {
        assert_eq!(
            item("Attach or replace controller..."),
            Input::AttachController
        );
        assert_eq!(item("New Starlock game"), Input::NewTemplate("starlock"));
        assert_eq!(
            item("New Tidepost animation"),
            Input::NewTemplate("tidepost")
        );
        assert_eq!(item("Detach controller"), Input::DetachController);
        assert_eq!(
            item("Open scripted project (scene.json)..."),
            Input::OpenProject
        );
    }
    assert_eq!(item("Save source as..."), ShiftKey(83));
    assert_eq!(item("Export as..."), ShiftKey(69));
    #[cfg(windows)]
    assert_eq!(item("Rename layer..."), Key(113));
    assert_eq!(item("Duplicate hierarchy"), ShiftKey(68));
    assert_eq!(item("Align to stage left"), AlignStage(Arrow::Left));
    assert_eq!(item("Align to stage right"), AlignStage(Arrow::Right));
    assert_eq!(item("Align to stage top"), AlignStage(Arrow::Up));
    assert_eq!(item("Align to stage bottom"), AlignStage(Arrow::Down));
    assert_eq!(item("Bring hierarchy to front"), ShiftKey(33));
    assert_eq!(item("Send hierarchy to back"), ShiftKey(34));
    assert_eq!(item("Select parent"), ShiftKey(80));
    assert_eq!(item("Select frontmost child"), ShiftKey(67));
    assert_eq!(item("Select next sibling"), ShiftKey(78));
    assert_eq!(item("Move destination earlier"), ShiftKey(74));
    assert_eq!(item("Move destination later"), ShiftKey(76));
    assert_eq!(item("Remove selected destination"), ShiftKey(8));
    assert_eq!(item("Insert before destination..."), ShiftKey(75));
    assert_eq!(item("Cycle collection goal"), ShiftKey(71));
    assert_eq!(item("Require all targets"), AllTargets);
    assert_eq!(item("Show game rules"), ShiftKey(84));
    assert_eq!(item("Assign free arrows"), ShiftKey(87));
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

fn layer_page(studio: &super::Studio) -> vetorim_render::LayerPage {
    use vetorim_render::{LAYER_ROWS, LayerPage, LayerRow};
    let Ok(parents) = studio.source.parent_indices() else {
        return LayerPage::default();
    };
    // Index linked sibling lists from the back to the front of the paint stack.
    let n = parents.len();
    let mut first = vec![None; n + 1];
    let mut sibling = vec![None; n];
    for (i, parent) in parents.iter().enumerate() {
        sibling[i] = first[parent.unwrap_or(n)].replace(i);
    }
    let mut order = Vec::with_capacity(n);
    let mut stack = vec![(first[n], 0)];
    while let Some((Some(i), depth)) = stack.pop() {
        order.push((i, depth));
        if sibling[i].is_some() {
            stack.push((sibling[i], depth));
        }
        if first[i].is_some() {
            stack.push((first[i], depth + 1));
        }
    }
    let page = order
        .iter()
        .position(|&(i, _)| Some(i) == studio.selected)
        .unwrap_or(0)
        / LAYER_ROWS;
    let start = page * LAYER_ROWS;
    LayerPage {
        rows: order
            .iter()
            .skip(start)
            .take(LAYER_ROWS)
            .map(|&(i, depth)| LayerRow {
                id: if studio.grouping.as_ref().is_some_and(|d| d.marked(i)) {
                    format!("+ {}", studio.source.objects[i].id)
                } else {
                    studio.source.objects[i].id.clone()
                },
                index: i,
                depth,
                selected: studio.selected == Some(i),
            })
            .collect(),
        page,
        count: order.len().div_ceil(LAYER_ROWS),
        previous: start.checked_sub(LAYER_ROWS).map(|j| order[j].0),
        next: order.get(start + LAYER_ROWS).map(|item| item.0),
    }
}

pub(super) fn workspace(studio: &super::Studio) -> vetorim_render::CommandBar {
    use super::Shape;
    let mut bar = command_bar(studio.preview, studio.paused);
    if studio.overview.is_some() {
        bar.mode = "Tracks";
        bar.hint = "Click or drag to sample a local cycle.";
        bar.buttons = [
            ("Start", Key(36)),
            ("Earlier", vetorim_render::Input::Arrow(Arrow::Left)),
            ("Later", vetorim_render::Input::Arrow(Arrow::Right)),
            ("Prev key", ShiftKey(9)),
            ("50%", Key(50)),
            ("Next key", Key(9)),
            ("Last", Key(35)),
            ("Close", Key(27)),
        ];
        return bar;
    }
    if let Some(draft) = &studio.curve_edit {
        let rotation = draft.curve == super::opacity::Curve::Rotation;
        bar.mode = if rotation { "Rotation" } else { "Opacity" };
        bar.hint = "Click the graph to add. Drag a key to move.";
        bar.buttons = [
            ("Apply", Key(13)),
            ("Next", Key(9)),
            ("Earlier", vetorim_render::Input::Arrow(Arrow::Left)),
            ("Later", vetorim_render::Input::Arrow(Arrow::Right)),
            (
                if rotation { "-1 deg" } else { "Fade" },
                vetorim_render::Input::Arrow(Arrow::Down),
            ),
            (
                if rotation { "+1 deg" } else { "Raise" },
                vetorim_render::Input::Arrow(Arrow::Up),
            ),
            ("Delete", Key(46)),
            ("Cancel", Key(27)),
        ];
        return bar;
    }
    if studio.transforming.is_some() {
        bar.mode = "Transform";
        bar.hint = "Drag a handle or adjust with arrows.";
        bar.buttons = [
            ("Apply", Key(13)),
            ("Turn", Key(49)),
            ("Scale X", Key(50)),
            ("Scale Y", Key(51)),
            ("Flip X", Key(88)),
            ("Flip Y", Key(89)),
            ("Reset", Key(82)),
            ("Cancel", Key(27)),
        ];
        return bar;
    }
    if studio.grouping.is_some() {
        bar.mode = "Group";
        bar.hint = "Choose layers. Space toggles membership.";
        bar.layers = Some(layer_page(studio));
        bar.buttons = [
            ("Apply", Key(13)),
            ("Toggle", Key(32)),
            ("Prev", ShiftKey(9)),
            ("Next", Key(9)),
            ("Parent", ShiftKey(80)),
            ("Child", ShiftKey(67)),
            ("Sibling", ShiftKey(78)),
            ("Cancel", Key(27)),
        ];
        return bar;
    }
    if let Some(edit) = &studio.vertices {
        bar.mode = if edit.target { "Target" } else { "Points" };
        bar.hint = if edit.target {
            "Drag points. Del removes the tween."
        } else {
            "Drag a point or use arrows."
        };
        bar.buttons = [
            ("Apply", Key(13)),
            ("Next", Key(9)),
            ("Anchor", Key(49)),
            ("In", Key(50)),
            ("Out", Key(51)),
            ("Corner", Key(67)),
            ("Revert", Key(82)),
            ("Cancel", Key(27)),
        ];
        return bar;
    }
    if studio.pen.is_some() {
        bar.mode = "Pen";
        bar.hint = "Click for corners. Drag for curves.";
        bar.buttons = [
            ("Finish", Key(13)),
            ("Back", Key(8)),
            ("Corner", Key(67)),
            ("Left", Key(37)),
            ("Up", Key(38)),
            ("Down", Key(40)),
            ("Right", Key(39)),
            ("Cancel", Key(27)),
        ];
        return bar;
    }
    if !studio.preview {
        bar.layers = Some(layer_page(studio));
    }
    if !studio.preview
        && let Some(index) = studio.selected
        && let Some(o) = studio.source.objects.get(index)
    {
        if studio.pending_stop.is_none()
            && studio.choosing_action.is_none()
            && !studio.choosing_parent
        {
            bar.keyframes = studio.keyframes();
        }
        bar.properties = Some(vetorim_render::Properties {
            index,
            id: o.id.clone(),
            parent: o.parent.clone(),
            shape: match o.shape {
                Shape::Rect => "Rectangle",
                Shape::Ellipse => "Ellipse",
                Shape::Star => "Star",
                Shape::Triangle => "Triangle",
                Shape::Diamond => "Diamond",
                Shape::Path(_) => "Path",
                Shape::Group => "Group",
                Shape::Text(_) => "Text",
            },
            color: u32::from_str_radix(o.color.trim_start_matches('#'), 16).unwrap_or_default(),
            position: o.pos,
            size: o.size,
            actions: [
                ShiftKey(37),
                ShiftKey(39),
                ShiftKey(38),
                ShiftKey(40),
                Resize(Arrow::Left),
                Resize(Arrow::Right),
                Resize(Arrow::Up),
                Resize(Arrow::Down),
                Key(73),
                Key(113),
            ],
        });
    }
    bar
}

pub fn command_bar(preview: bool, paused: bool) -> vetorim_render::CommandBar {
    use vetorim_render::CommandBar;
    if preview {
        CommandBar {
            mode: "Preview",
            properties: None,
            layers: None,
            keyframes: None,
            hint: "Return to Edit to inspect a layer.",
            buttons: [
                ("Edit", Key(32)),
                (if paused { "Resume" } else { "Pause" }, Key(70)),
                ("+100 ms", Key(78)),
                ("Rewind", Key(66)),
                ("Restart", Key(82)),
                ("Watch", Key(89)),
                ("Input", ShiftKey(89)),
                ("Export", Key(122)),
            ],
        }
    } else {
        CommandBar {
            mode: "Design",
            properties: None,
            layers: None,
            keyframes: None,
            hint: "Select a layer on the stage.",
            buttons: [
                ("Preview", Key(32)),
                ("Rectangle", Key(49)),
                ("Ellipse", Key(50)),
                ("Fill", Key(73)),
                ("Undo", Undo),
                ("Redo", Redo),
                ("Script", Key(115)),
                ("Export", Key(122)),
            ],
        }
    }
}

#[test]
fn toolbar_authoring() {
    use super::{Scene, Studio};
    let mut studio =
        Studio::new(Scene::parse(include_bytes!("../../../examples/empty.json")).unwrap()).unwrap();
    let click = |s: &mut Studio, name: &str| {
        let bar = command_bar(s.preview, s.paused);
        let action = bar
            .buttons
            .iter()
            .find(|(label, _)| *label == name)
            .unwrap()
            .1;
        s.update(&[action], 0);
    };
    click(&mut studio, "Rectangle");
    click(&mut studio, "Ellipse");
    assert_eq!(studio.source.objects.len(), 2);
    click(&mut studio, "Undo");
    assert_eq!(studio.source.objects.len(), 1);
    click(&mut studio, "Redo");
    let scene = studio.source.clone();
    let history = studio.undo.len();
    click(&mut studio, "Preview");
    assert!(studio.preview);
    click(&mut studio, "Pause");
    assert!(studio.paused);
    click(&mut studio, "+100 ms");
    assert_eq!(studio.engine.elapsed_ms(), 100);
    click(&mut studio, "Rewind");
    assert_eq!(studio.engine.elapsed_ms(), 0);
    click(&mut studio, "Resume");
    assert!(!studio.paused);
    click(&mut studio, "Edit");
    assert!(!studio.preview && studio.source == scene && studio.undo.len() == history);
    for preview in [true, false] {
        let bar = command_bar(preview, false);
        assert_eq!(bar.buttons[7], ("Export", Key(122)));
    }
}
