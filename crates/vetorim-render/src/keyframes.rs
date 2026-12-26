//! Timing geometry shared by the drag preview and the editor commit.
#[derive(Clone, PartialEq, Eq)]
pub struct Keyframes {
    pub layer: usize,
    pub id: String,
    pub period: u32,
    /// One leg per marker and one closing leg, each between 1 and 100.
    pub weights: Vec<u8>,
    pub active: usize,
}
fn sum(slice: &[u8]) -> u64 {
    slice.iter().map(|&w| u64::from(w)).sum()
}
fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
impl Keyframes {
    pub fn arrival(&self, index: usize) -> u64 {
        let total = sum(&self.weights).max(1);
        (sum(&self.weights[..=index]) * u64::from(self.period) + total / 2) / total
    }
    pub fn retimed(&self, index: usize, position: u16) -> Vec<u8> {
        let w = &self.weights;
        if index >= w.len().saturating_sub(1)
            || w.len() > 17
            || w.iter().any(|v| !(1..=100).contains(v))
        {
            return w.clone();
        }
        // Keep all other boundaries exact by scaling the unchanged legs
        // and the merged pair in the same ratio. Only split that pair.
        let pair = sum(&w[index..=index + 1]);
        let mut divisor = pair;
        let mut largest = 1;
        for (i, &v) in w.iter().enumerate() {
            if i != index && i != index + 1 {
                divisor = gcd(divisor, u64::from(v));
                largest = largest.max(u64::from(v));
            }
        }
        let max_scale = (200 * divisor / pair).min(100 * divisor / largest);
        let mut best = w.clone();
        let target = u64::from(position.min(1000));
        let mut error = (sum(&w[..=index]) * 1000).abs_diff(target * sum(w));
        let mut denominator = sum(w);
        for scale in 1..=max_scale {
            let merged = pair * scale / divisor;
            if merged < 2 {
                continue;
            }
            let total = sum(w) * scale / divisor;
            let prefix = sum(&w[..index]) * scale / divisor;
            let a = ((target * total + 500) / 1000)
                .saturating_sub(prefix)
                .clamp(merged.saturating_sub(100).max(1), (merged - 1).min(100));
            let distance = ((prefix + a) * 1000).abs_diff(target * total);
            if distance * denominator < error * total {
                error = distance;
                denominator = total;
                for (i, v) in best.iter_mut().enumerate() {
                    *v = if i == index {
                        a
                    } else if i == index + 1 {
                        merged - a
                    } else {
                        u64::from(w[i]) * scale / divisor
                    } as u8;
                }
                if error == 0 {
                    break;
                }
            }
        }
        best
    }
}

#[test]
fn retimed_edges() {
    for weights in [
        vec![1, 1],
        vec![1, 2, 1, 2],
        vec![100, 1, 99, 2],
        vec![100; 17],
        vec![6, 2, 4, 4],
    ] {
        let track = Keyframes {
            layer: 0,
            id: "test".into(),
            active: 0,
            weights,
            period: 4801,
        };
        for i in 0..track.weights.len() - 1 {
            for target in [0, 125, 333, 500, 999, 1000] {
                let mut edited = track.clone();
                edited.weights = track.retimed(i, target);
                assert!(edited.weights.iter().all(|w| (1..=100).contains(w)));
                for j in 0..track.weights.len() {
                    if i != j {
                        assert_eq!(track.arrival(j), edited.arrival(j));
                        assert_eq!(
                            sum(&track.weights[..=j]) * sum(&edited.weights),
                            sum(&edited.weights[..=j]) * sum(&track.weights)
                        );
                    }
                }
            }
        }
    }
}
