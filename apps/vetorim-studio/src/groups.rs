//! Draft membership is separate from the source until Enter.
use super::{Input, Object, Point, Shape, Studio};
use std::collections::BTreeSet;

pub(super) struct Draft {
    first: usize,
    marked: BTreeSet<usize>,
}
impl Draft {
    pub(super) fn marked(&self, i: usize) -> bool {
        self.marked.contains(&i)
    }
}

impl Studio {
    pub(super) fn group_layers(&mut self, id: String, indices: &[usize]) -> Result<(), String> {
        let members: BTreeSet<_> = indices.iter().copied().collect();
        if members.len() < 2 || members.len() != indices.len() {
            return Err("Choose at least two distinct sibling layers".into());
        }
        if self.source.objects.len() >= 512 {
            return Err("No room for a group layer".into());
        }
        let mut next = self.source.clone();
        let first = *members.first().unwrap();
        let parent = next
            .objects
            .get(first)
            .ok_or("Unknown layer")?
            .parent
            .clone();
        let mut left = i32::MAX;
        let mut top = i32::MAX;
        let mut right = i32::MIN;
        let mut bottom = i32::MIN;
        for &i in &members {
            let o = next.objects.get(i).ok_or("Unknown layer")?;
            if o.parent != parent {
                return Err("Choose layers with the same parent".into());
            }
            left = left.min(o.pos.x);
            top = top.min(o.pos.y);
            right = right.max(o.pos.x + o.size.x);
            bottom = bottom.max(o.pos.y + o.size.y);
        }
        for i in members {
            let o = &mut next.objects[i];
            o.parent = Some(id.clone());
            o.pos.x -= left;
            o.pos.y -= top;
        }
        let index = next.objects.len();
        next.objects.push(Object {
            video_frame_ms: None,
            pcm8: Vec::new(),
            id: id.clone(),
            parent,
            shape: Shape::Group,
            pos: Point { x: left, y: top },
            size: Point {
                x: right - left,
                y: bottom - top,
            },
            color: "#000000".into(),
            angle: 0,
            scale_x_percent: 100,
            scale_y_percent: 100,
            opacity: 100,
            gradient: None,
            motion: None,
            code: None,
            on_click: None,
            key: None,
        });
        if let Some(text) = &self.controller {
            Self::link_scene(&next, text)?;
        }
        self.commit_tree(next, index)?;
        self.message = format!("Grouped {} layers as {id} | Shift+U ungroup", indices.len());
        Ok(())
    }

    pub(super) fn ungroup(&mut self) -> Result<(), String> {
        let index = self.selected.ok_or("Select a group first")?;
        let group = &self.source.objects[index];
        if group.shape != Shape::Group {
            return Err("Select a group first".into());
        }
        if group.has_transform() {
            return Err("Reset group rotation and scale before ungrouping".into());
        }
        if group.motion.is_some()
            || group.opacity != 100
            || group.on_click.is_some()
            || group.key.is_some()
            || group.code.is_some()
            || group.gradient.is_some()
        {
            return Err(
                "Remove group motion, actions and gradient and restore 100% opacity first".into(),
            );
        }
        let mut next = self.source.clone();
        next.objects.remove(index);
        let mut selected = None;
        for (i, child) in next.objects.iter_mut().enumerate() {
            if child.parent.as_ref() == Some(&group.id) {
                child.parent = group.parent.clone();
                child.pos = child.pos.offset(group.pos);
                selected.get_or_insert(i);
            }
        }
        let first = selected.ok_or("Empty group. Use Delete instead")?;
        if let Some(text) = &self.controller {
            Self::link_scene(&next, text)?;
        }
        self.commit_tree(next, first)?;
        self.message = "Group dissolved".into();
        Ok(())
    }

    pub(super) fn grouping_input(&mut self, input: Input) -> Result<(), String> {
        if self.grouping.is_none() {
            if self.preview
                || self.drag.is_some()
                || self.drag_start.is_some()
                || self.targeting
                || self.choosing_action.is_some()
                || self.choosing_parent
                || self.pending_stop.is_some()
            {
                return Err("Finish the current edit first".into());
            }
            if input == Input::ShiftKey(85) {
                return self.ungroup();
            }
            let first = self.selected.ok_or("Select a layer to begin grouping")?;
            self.grouping = Some(Draft {
                first,
                marked: BTreeSet::from([first]),
            });
        } else {
            let draft = self.grouping.as_ref().unwrap();
            let first = draft.first;
            let (focus, toggle) = match input {
                Input::Key(27) => {
                    self.grouping = None;
                    self.select_layer(first)?;
                    self.message = "Grouping cancelled".into();
                    return Ok(());
                }
                Input::Key(13) => {
                    let indices = draft.marked.iter().copied().collect::<Vec<_>>();
                    let id = (1..)
                        .map(|n| format!("group{n}"))
                        .find(|id| !self.source.objects.iter().any(|o| &o.id == id))
                        .unwrap();
                    let focus = self.selected.replace(first);
                    if let Err(e) = self.group_layers(id, &indices) {
                        self.selected = focus;
                        return Err(e);
                    }
                    self.grouping = None;
                    return Ok(());
                }
                Input::Down(p) => (self.engine.pick(p).ok_or("Click a sibling layer")?, true),
                Input::ShiftKey(67 | 78 | 80) => {
                    self.handle(&input)?;
                    (self.selected.unwrap(), false)
                }
                Input::SelectLayer(i) => (i, false),
                Input::Key(32) => (self.selected.unwrap(), true),
                Input::Key(9) | Input::ShiftKey(9) => {
                    let n = self.source.objects.len();
                    let step = if input == Input::Key(9) { 1 } else { n - 1 };
                    ((self.selected.unwrap() + step) % n, false)
                }
                Input::Up | Input::Drag(_) | Input::Key(16..=18) => return Ok(()),
                _ => return Err("Grouping | Enter apply | Esc cancel".into()),
            };
            self.select_layer(focus)?;
            if toggle {
                if self.source.objects[focus].parent != self.source.objects[first].parent {
                    return Err("Choose a sibling layer | Esc cancel".into());
                }
                let draft = self.grouping.as_mut().unwrap();
                if !draft.marked.insert(focus) {
                    draft.marked.remove(&focus);
                }
            }
        }
        let draft = self.grouping.as_ref().unwrap();
        let current = self.selected.unwrap();
        self.message = format!(
            "Group {} | {} {} | Tab focus, Space toggle, Enter apply, Esc cancel",
            draft.marked.len(),
            if draft.marked(current) { "+" } else { "-" },
            self.source.objects[current].id
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Scene, menus, recipe};
    use Input::{Down, Key, Redo, SelectLayer, ShiftKey, Undo, Up};
    fn drawing() -> Scene {
        Scene::parse(include_bytes!("../../../examples/prism.json")).unwrap()
    }
    fn lamps() -> Scene {
        Scene::parse(include_bytes!("../../../examples/lamps.json")).unwrap()
    }
    #[test]
    fn grouping_failure_preserves_queued_release() {
        for right in [false, true] {
            for key in [ShiftKey(77), ShiftKey(85)] {
                let mut s = Studio::new(drawing()).unwrap();
                s.update(&[SelectLayer(0), Key(65)], 0);
                let before = s.source.clone();
                let depth = s.undo.len();
                let start = Point { x: 450, y: 150 };
                let end = Point { x: 530, y: 240 };
                let (press, drag) = if right {
                    (Input::Target(start), Input::TargetDrag(end))
                } else {
                    (Down(start), Input::Drag(end))
                };
                s.update(&[press, drag, key, Key(49), Up], 0);
                assert!(
                    s.drag.is_none()
                        && s.drag_start.is_none()
                        && !s.targeting
                        && s.grouping.is_none()
                );
                assert_eq!(s.source.objects.len(), 2);
                assert_eq!(s.undo.len(), depth + 1);
                s.update(&[Undo], 0);
                assert!(s.source == before);
                s.update(&[ShiftKey(77)], 0);
                assert!(s.grouping.is_some());
            }
        }
    }

    #[test]
    fn grouping_modal_and_scripted_history() {
        let mut s = Studio::new(drawing())
            .unwrap()
            .with_controller(std::path::Path::new("../../examples/prism.vts"))
            .unwrap();
        let before = s.source.clone();
        let script = s.controller.clone();
        let start = ShiftKey(77);
        s.update(&[start, Key(49)], 0);
        assert!(s.source == before && s.grouping.is_none());
        s.update(&[SelectLayer(0), start, Key(13)], 0);
        assert!(s.grouping.is_some() && s.undo.is_empty());
        assert!(s.recovery_warning("error").contains("two distinct"));
        s.update(&[Key(9), Key(32)], 0);
        let bar = menus::workspace(&s);
        assert_eq!(bar.mode, "Group");
        assert!(
            bar.layers
                .unwrap()
                .rows
                .iter()
                .all(|r| r.id.starts_with("+ "))
        );
        s.update(&[Key(83), Input::New, Undo, Key(27), Key(49)], 0);
        assert!(
            s.grouping.is_none()
                && s.source == before
                && s.selected == Some(0)
                && s.undo.is_empty()
        );
        s.update(
            &[start, Down(Point { x: 120, y: 140 }), Up, Key(13), Key(49)],
            0,
        );
        let grouped = s.source.clone();
        assert_eq!(grouped.objects.len(), 3);
        assert_eq!(grouped.objects[2].shape, Shape::Group);
        assert_eq!(grouped.objects[2].pos, Point { x: 100, y: 100 });
        assert_eq!(grouped.objects[2].size, Point { x: 500, y: 200 });
        assert_eq!(s.selected, Some(2));
        assert_eq!(s.undo.len(), 1);
        for (i, o) in before.objects.iter().enumerate() {
            assert_eq!(s.engine.world_pos(i), Some(o.pos));
            assert_eq!(grouped.objects[i].id, o.id);
        }
        s.update(&[Undo], 0);
        assert!(s.source == before && s.selected == Some(0));
        s.update(&[Redo, Key(32), ShiftKey(85), start], 0);
        assert!(s.preview && s.source == grouped && s.grouping.is_none());
        s.update(&[Key(32), ShiftKey(85)], 0);
        assert!(s.source == before && s.controller == script);
        s.update(&[Undo], 0);
        assert!(s.source == grouped);
    }
    #[test]
    fn grouping_nested_round_trip_and_rejections() {
        let mut s = Studio::new(lamps()).unwrap();
        let before = s.source.clone();
        for indices in [vec![0], vec![1, 1], vec![1, 2], vec![0, 999]] {
            assert!(s.group_layers("test".into(), &indices).is_err());
        }
        assert!(s.group_layers("panel".into(), &[1, 0]).is_err());
        s.update(&[SelectLayer(2), ShiftKey(77), ShiftKey(80), Key(32)], 0);
        assert!(s.message.contains("sibling"));
        s.update(&[ShiftKey(67), Key(32), Key(13)], 0);
        assert_eq!(s.source.objects.len(), 7);
        assert_eq!(s.source.objects[6].parent.as_deref(), Some("rack"));
        assert_eq!(s.engine.world_pos(4), Some(Point { x: 420, y: 180 }));
        s.ungroup().unwrap();
        assert!(s.source == before);
        for i in [0, 1, 3, 5] {
            s.selected = Some(i);
            assert!(s.ungroup().is_err());
        }
        let mut active = lamps();
        active.objects[1].opacity = 100;
        let mut s = Studio::new(active.clone())
            .unwrap()
            .with_controller(std::path::Path::new("../../examples/lamps.vts"))
            .unwrap();
        s.selected = Some(1);
        assert!(s.ungroup().is_err());
        assert!(s.source == active && s.undo.is_empty());
    }
    #[test]
    fn grouping_recipe_and_limits() {
        let s = recipe::apply(drawing(), "group duo tile bar\nplace 180 160").unwrap();
        assert_eq!(s.engine.world_pos(0), Some(Point { x: 480, y: 160 }));
        let mut bytes = Vec::new();
        s.source.write_to(&mut bytes).unwrap();
        let flat = recipe::apply(Scene::parse(&bytes).unwrap(), "select-id duo\nungroup").unwrap();
        assert_eq!(flat.source.objects[1].pos, Point { x: 180, y: 160 });
        assert_eq!(flat.source.objects[1].opacity, 60);
        assert_eq!(
            flat.source.objects[0].gradient,
            drawing().objects[0].gradient
        );
        for line in [
            "group duo tile tile",
            "group tile tile bar",
            "group duo bar unknown",
            "group duo tile",
            "group duo",
            "group invalid-id bar tile",
        ] {
            assert!(recipe::apply(drawing(), line).is_err(), "{line}");
        }
        let mut large = drawing();
        large.objects[0].pos.x = -10000;
        let mut s = Studio::new(large.clone()).unwrap();
        assert!(s.group_layers("duo".into(), &[0, 1]).is_err());
        assert!(s.source == large && s.undo.is_empty());
        let mut full = drawing();
        for i in 2..512 {
            let mut o = full.objects[1].clone();
            o.id = format!("layer{i}");
            full.objects.push(o);
        }
        let mut s = Studio::new(full).unwrap();
        assert!(s.group_layers("duo".into(), &[0, 1]).is_err());
        assert_eq!(s.source.objects.len(), 512);
    }
}
