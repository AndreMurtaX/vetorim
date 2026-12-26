//! Match collectible layers to unassigned arrow keys in one editor operation.
use super::{Arrow, Studio, load};

const DIRECTIONS: [(Arrow, i64, i64); 4] = [
    (Arrow::Left, 0, 540),
    (Arrow::Up, 900, 0),
    (Arrow::Right, 1800, 540),
    (Arrow::Down, 900, 1080),
];

#[derive(Clone, Copy, Default)]
struct Assignment {
    cost: i64,
    layers: [Option<usize>; 4],
}

impl Studio {
    pub(super) fn assign_free_arrows(&mut self) -> Result<(), String> {
        let objects = &self.source.objects;
        let free = DIRECTIONS.map(|(key, _, _)| !objects.iter().any(|o| o.key == Some(key)));
        // Each mask describes the arrows already used by this operation.
        let mut best = [None; 16];
        best[0] = Some(Assignment::default());
        for (i, pos) in self.engine.unbound_collectibles() {
            // Double the coordinates to preserve half-pixel centers.
            let x = 2 * i64::from(pos.x) + i64::from(objects[i].size.x);
            let y = 2 * i64::from(pos.y) + i64::from(objects[i].size.y);
            // Iterate a copy so one layer can never occupy two slots.
            for (mask, previous) in best.into_iter().enumerate() {
                let Some(previous) = previous else { continue };
                for (j, (_, ax, ay)) in DIRECTIONS.iter().copied().enumerate() {
                    let bit = 1 << j;
                    if !free[j] || mask & bit != 0 {
                        continue;
                    }
                    let cost = previous.cost + (x - ax).pow(2) + (y - ay).pow(2);
                    let slot = &mut best[mask | bit];
                    if slot.is_none_or(|old| cost < old.cost) {
                        let mut updated = previous;
                        updated.layers[j] = Some(i);
                        updated.cost = cost;
                        *slot = Some(updated);
                    }
                }
            }
        }
        let chosen = best
            .into_iter()
            .flatten()
            .min_by_key(|a| (a.layers.iter().filter(|o| o.is_none()).count(), a.cost))
            .expect("the empty assignment is always valid");
        if chosen.layers.iter().any(Option::is_some) {
            let mut next = self.source.clone();
            for ((key, _, _), index) in DIRECTIONS.into_iter().zip(chosen.layers) {
                if let Some(i) = index {
                    next.objects[i].key = Some(key);
                }
            }
            let engine = load(&next)?;
            next.write_to(&mut std::io::sink())?;
            self.engine = engine;
            let old = std::mem::replace(&mut self.source, next);
            self.remember((old, self.selected));
        }
        self.message = self.game_rules();
        Ok(())
    }
}
