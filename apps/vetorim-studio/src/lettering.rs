use super::{Object, Point, Shape, Studio};
use vetorim_format::Lettering;
impl Studio {
    pub(super) fn author_text(
        &mut self,
        add: bool,
        choose: impl FnOnce(&str) -> Result<Option<String>, String>,
    ) -> Result<String, String> {
        if self.preview
            || self.drag.is_some()
            || self.drag_start.is_some()
            || self.targeting
            || self.choosing_parent
            || self.choosing_action.is_some()
            || self.pending_stop.is_some()
        {
            return Err("Finish the current edit and return to Design".into());
        }
        let (index, initial) = if add {
            if self.source.objects.len() >= 512 {
                return Err("No room for a text layer".into());
            }
            (self.source.objects.len(), "")
        } else {
            let index = self.selected.ok_or("Select a text layer first")?;
            let Shape::Text(label) = &self.source.objects[index].shape else {
                return Err("Select a text layer first".into());
            };
            (index, label.as_str())
        };
        let Some(value) = choose(initial)? else {
            return Ok("Text canceled".into());
        };
        let label = Lettering::try_from(value)?;
        if label.as_str() == initial {
            return Ok("Text unchanged".into());
        }
        let mut next = self.source.clone();
        if add {
            let columns = 6 * label.as_str().len() as i32 - 1;
            let cell = (800 / columns).min(12);
            let size = Point {
                x: columns * cell,
                y: 7 * cell,
            };
            let id = (1..)
                .map(|i| format!("text{i}"))
                .find(|id| !next.objects.iter().any(|o| &o.id == id))
                .unwrap();
            next.objects.push(Object {
                video_frame_ms: None,
                pcm8: Vec::new(),
                id,
                parent: None,
                pos: Point {
                    x: (900 - size.x) / 2,
                    y: (540 - size.y) / 2,
                },
                size,
                shape: Shape::Text(label),
                color: "#FFCC66".into(),
                angle: 0,
                scale_x_percent: 100,
                scale_y_percent: 100,
                opacity: 100,
                gradient: None,
                motion: None,
                on_click: None,
                key: None,
                code: None,
            });
        } else {
            next.objects[index].shape = Shape::Text(label);
        }
        if let Some(text) = &self.controller {
            Self::link_scene(&next, text)?;
        }
        self.commit_tree(next, index)?;
        Ok(format!("{} | Text applied", self.source.objects[index].id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Input, Scene, recipe};
    fn marquee() -> Scene {
        Scene::parse(include_bytes!("../../../examples/marquee.json")).unwrap()
    }
    #[test]
    fn lettering_edits_and_history() {
        let mut s = Studio::new(marquee())
            .unwrap()
            .with_controller(std::path::Path::new("../../examples/marquee.vts"))
            .unwrap();
        let controller = s.controller.clone();
        s.select_layer(0).unwrap();
        assert!(s.author_text(false, |_| panic!()).is_err());
        s.select_layer(2).unwrap();
        s.author_text(false, |_| Ok(None)).unwrap();
        s.author_text(false, |old| Ok(Some(old.to_owned())))
            .unwrap();
        for bad in ["", "bad", "GO\nNOW", "   ", &"A".repeat(49)] {
            assert!(s.author_text(false, |_| Ok(Some(bad.to_owned()))).is_err());
        }
        assert!(s.author_text(false, |_| Err("dialog".into())).is_err());
        assert!(s.source == marquee() && s.undo.is_empty());
        s.author_text(false, |old| {
            assert_eq!(old, "GO!");
            Ok(Some("GO.".into()))
        })
        .unwrap();
        let mut expected = marquee();
        expected.objects[2].shape = Shape::Text(Lettering::try_from("GO.".to_owned()).unwrap());
        assert!(s.source == expected && s.controller == controller && s.undo.len() == 1);
        s.update(&[Input::Undo], 0);
        assert!(s.source == marquee());
        s.update(&[Input::Redo], 0);
        assert!(s.source == expected);
        let mut bytes = Vec::new();
        s.source.write_to(&mut bytes).unwrap();
        assert!(Scene::parse(&bytes).unwrap() == expected);
        s.update(&[Input::Key(32)], 0);
        assert!(s.author_text(true, |_| panic!()).is_err());
    }
    #[test]
    fn lettering_recipe_and_limits() {
        let mut s = recipe::apply(
            marquee(),
            "add-text \"WAIT\"\nedit-text \" 1  UP! \"\nadd-text \"NEXT\"",
        )
        .unwrap();
        assert_eq!(s.source.objects[3].id, "text1");
        assert_eq!(s.source.objects[4].id, "text2");
        let Shape::Text(label) = &s.source.objects[3].shape else {
            panic!()
        };
        assert_eq!(label.as_str(), " 1  UP! ");
        assert_eq!(s.selected, Some(4));
        s.update(&[Input::Undo], 0);
        assert_eq!(s.source.objects.len(), 4);
        s.author_text(true, |initial| {
            assert!(initial.is_empty());
            Ok(Some("M".repeat(48)))
        })
        .unwrap();
        assert!(s.source.objects[4].size.x <= 800);
        for bad in [
            "edit-text \"A\"",
            "add-text NO",
            "add-text \"A#B\"",
            "add-text \"bad\"",
            "add-text \"A\" trailing",
            "add-text \"OK\"\nedit-text \"\"",
        ] {
            assert!(recipe::apply(marquee(), bad).is_err(), "{bad}");
        }
    }
}
