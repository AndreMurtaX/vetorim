//! A component is a self-contained source hierarchy, never a live file link.
use super::{EMPTY, Scene, Studio, load};
use std::{collections::HashMap, path::PathBuf};

fn validate(component: &Scene) -> Result<usize, String> {
    if component.time_limit_ms.is_some() || component.collection_goal.is_some() {
        return Err("Components cannot set game rules".into());
    }
    if component.objects.iter().any(|o| o.key.is_some()) {
        return Err("Components cannot bind global arrow keys".into());
    }
    let mut roots = component
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.parent.is_none());
    let (root, _) = roots.next().ok_or("A component needs one root layer")?;
    if roots.next().is_some() {
        return Err("Select only one component hierarchy".into());
    }
    load(component).map_err(|e| format!("Component must be self-contained: {e}"))?;
    Ok(root)
}

impl Studio {
    fn selected_component(&self) -> Result<Scene, String> {
        let root = self.selected.ok_or("Select the root layer first")?;
        self.require_flat_parent(root)?;
        let mut component = Scene::parse(EMPTY)?;
        for index in self.tree_members(root)? {
            let mut o = self.source.objects[index].clone();
            if index == root {
                o.parent = None;
                o.pos = self
                    .engine
                    .world_pos(index)
                    .ok_or("Missing root position")?;
            }
            o.key = None;
            component.objects.push(o);
        }
        validate(&component)?;
        Ok(component)
    }

    fn insert_component(&mut self, component: &Scene) -> Result<(), String> {
        let root = validate(component)?;
        let mut next = self.source.clone();
        let start = next.objects.len();
        if start + component.objects.len() > 512 {
            return Err("Not enough room for all component layers".into());
        }
        // Reserve a complete namespace even when long IDs need short aliases.
        let number = (1..)
            .find(|n| {
                let prefix = format!("part{n}_");
                !next.objects.iter().any(|o| o.id.starts_with(&prefix))
            })
            .unwrap();
        let names: HashMap<_, _> = component
            .objects
            .iter()
            .enumerate()
            .map(|(i, o)| {
                let prefix = format!("part{number}_{i}_");
                let name = format!("{prefix}{}", &o.id[..o.id.len().min(64 - prefix.len())]);
                (o.id.as_str(), name)
            })
            .collect();
        for (i, original) in component.objects.iter().enumerate() {
            let mut o = original.clone();
            o.id = names[original.id.as_str()].clone();
            o.parent = original.parent.as_deref().map(|name| names[name].clone());
            if let Some(action) = &original.on_click {
                o.on_click = Some(vetorim_compiler::remap_targets(action, |id| {
                    names.get(id).map(String::as_str)
                })?);
            }
            if i == root {
                let offset = 24 * ((number - 1) % 10);
                o.pos.x = (o.pos.x + offset).clamp(0, (900 - o.size.x).max(0));
                o.pos.y = (o.pos.y + offset).clamp(0, (540 - o.size.y).max(0));
            }
            next.objects.push(o);
        }
        if let Some(text) = &self.controller {
            Self::link_scene(&next, text)
                .map_err(|e| format!("Incompatible with attached controller: {e}"))?;
        }
        self.commit_tree(next, start + root)
    }

    pub(super) fn component_dialog(
        &mut self,
        insert: bool,
        choose: impl FnOnce(&str) -> Result<Option<PathBuf>, String>,
    ) -> Result<String, String> {
        if self.preview
            || self.drag.is_some()
            || self.drag_start.is_some()
            || self.targeting
            || self.choosing_action.is_some()
            || self.choosing_parent
            || self.pending_stop.is_some()
        {
            return Err("Finish the current edit and return to Design first".into());
        }
        if insert {
            let Some(path) = choose("vcomp")? else {
                return Ok("Insertion cancelled".into());
            };
            if !path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("vcomp"))
                || !path
                    .symlink_metadata()
                    .map_err(|e| e.to_string())?
                    .is_file()
            {
                return Err("Choose a regular .vcomp file".into());
            }
            let scene = Scene::read(path)?;
            self.insert_component(&scene)?;
            Ok(format!(
                "Inserted {} layers. Move the selected root to position the copy.",
                scene.objects.len()
            ))
        } else {
            let component = self.selected_component()?;
            let Some(path) = Self::choose_path("vcomp", choose)? else {
                return Ok("Save cancelled".into());
            };
            component.save_new(&path)?;
            Ok(format!(
                "Saved visual component without external scripts or key bindings: {}",
                path.display()
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Arrow, Input, Point, tests::capture_dir};
    use std::fs;

    fn probe() -> Scene {
        Scene::parse(include_bytes!("../../../examples/probe.vcomp")).unwrap()
    }

    #[cfg(windows)]
    #[test]
    fn component_menu() {
        for (label, action) in [
            ("Save selection as component...", Input::SaveComponent),
            ("Insert component...", Input::InsertComponent),
        ] {
            assert_eq!(
                vetorim_render::dispatch_file_item(crate::menus::STUDIO, label).unwrap(),
                [action]
            );
        }
    }

    #[test]
    fn component_round_trip() {
        let folder = capture_dir();
        let file = folder.join("probe.vcomp");
        let mut source =
            Studio::new(Scene::parse(include_bytes!("../../../examples/orbit.json")).unwrap())
                .unwrap();
        let index = source
            .source
            .objects
            .iter()
            .position(|o| o.id == "probe")
            .unwrap();
        source.select_layer(index).unwrap();
        let before = source.source.clone();
        source
            .component_dialog(false, |_| Ok(Some(folder.join("probe"))))
            .unwrap();
        assert!(Scene::read(&file).unwrap() == probe());
        let original = fs::read(&file).unwrap();
        assert!(
            source
                .component_dialog(false, |_| Ok(Some(file.clone())))
                .is_err()
        );
        assert!(source.source == before && source.undo.is_empty());
        let mut dest = Studio::new(Scene::parse(EMPTY).unwrap()).unwrap();
        dest.draft_dir.clone_from(&folder);
        for n in 0..2 {
            dest.component_dialog(true, |_| Ok(Some(file.clone())))
                .unwrap();
            assert_eq!(dest.selected, Some(n * 3));
            assert_eq!(dest.undo.len(), n + 1);
        }
        assert_eq!(fs::read(&file).unwrap(), original);
        let both = dest.source.clone();
        dest.update(&[Input::Undo], 0);
        assert_eq!(dest.source.objects.len(), 3);
        dest.update(&[Input::Redo], 0);
        assert!(dest.source == both);
        let drawing = folder.join("both.json");
        dest.save_to(&drawing, false).unwrap();
        assert!(Scene::read(drawing).unwrap() == both);
        dest.update(&[Input::Key(122)], 0);
        let scene = Scene::read(folder.join("release-1/project.vplay")).unwrap();
        let mut engine = crate::Engine::new(scene).unwrap();
        engine.click(Point { x: 135, y: 263 });
        engine.advance(1200);
        assert_eq!(
            engine.active_position("part1_0_probe"),
            Some(Point { x: 120, y: 246 })
        );
        assert_eq!(
            engine.active_position("part2_0_probe"),
            Some(Point { x: 450, y: 95 })
        );
        assert!(folder.join("release-1/Web/index.html").is_file());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn component_controller_boundary() {
        let mut s =
            Studio::new(Scene::parse(include_bytes!("../../../examples/starlock.json")).unwrap())
                .unwrap();
        s.controller = Some(include_str!("../../../examples/starlock.vts").into());
        let before = s.compile_for_playback().unwrap();
        assert!(
            s.insert_component(&probe())
                .unwrap_err()
                .contains("attached controller")
        );
        assert!(s.undo.is_empty() && s.compile_for_playback().unwrap() == before);
        let mut visual = probe();
        visual.objects[0].on_click = None;
        s.insert_component(&visual).unwrap();
        assert!(s.compile_for_playback().is_ok());
        s.update(&[Input::Undo], 0);
        assert!(s.compile_for_playback().unwrap() == before);
        let mut part = probe();
        part.objects[0].key = Some(Arrow::Right);
        let mut origin = Studio::new(part).unwrap();
        origin.select_layer(0).unwrap();
        assert!(
            origin.selected_component().unwrap().objects[0]
                .key
                .is_none()
        );
        assert_eq!(origin.source.objects[0].key, Some(Arrow::Right));
    }
    #[test]
    fn component_rejection_and_order() {
        let mut s = Studio::new(Scene::parse(EMPTY).unwrap()).unwrap();
        let before = s.source.clone();
        s.component_dialog(true, |_| Ok(None)).unwrap();
        for n in 0..7 {
            let mut part = probe();
            match n {
                0 => part.objects[0].on_click = Some("toggle outside".into()),
                1 => part.objects[0].key = Some(Arrow::Up),
                2 => part.objects[1].parent = None,
                3 => part.objects[1].parent = Some("lens".into()),
                4 => part.time_limit_ms = Some(500),
                5 => part.objects[0].id = "α".into(),
                _ => part = part.compile(vetorim_compiler::compile).unwrap(),
            }
            assert!(s.insert_component(&part).is_err(), "{n}");
            assert!(s.source == before && s.undo.is_empty() && s.selected.is_none());
        }
        s.preview = true;
        assert!(s.component_dialog(true, |_| panic!()).is_err());
        s.preview = false;
        let mut reversed = probe();
        reversed.objects.reverse();
        s.insert_component(&reversed).unwrap();
        assert_eq!(s.selected, Some(2));
        assert_eq!(s.source.objects[0].parent.as_deref(), Some("part1_1_port"));
        assert_eq!(
            s.source.objects[2].on_click.as_deref(),
            Some("toggle part1_2_probe")
        );
        s.select_layer(1).unwrap();
        let child = s.selected_component().unwrap();
        assert_eq!(child.objects[1].parent, None);
        assert_eq!(child.objects[1].pos, Point { x: 129, y: 255 });
        s.source.objects[1].on_click = Some("toggle part1_2_probe".into());
        assert!(s.selected_component().is_err());
    }
}
