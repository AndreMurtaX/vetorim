use vetorim_core::Point;
#[derive(Default)]
pub struct Track {
    pub running: bool,
    pub elapsed: u64,
}
impl Track {
    pub fn advance(&mut self, ms: u64, period: u32) {
        if self.running {
            self.elapsed = (self.elapsed + ms % period as u64) % period as u64;
        }
    }
    pub fn offset(&self, delta: Point, period: u32) -> Point {
        let phase = self.elapsed as f64 / period as f64;
        let k = 0.5 - 0.5 * (phase * std::f64::consts::TAU).cos();
        Point {
            x: (delta.x as f64 * k).round() as i32,
            y: (delta.y as f64 * k).round() as i32,
        }
    }
}
#[test]
fn loop_and_pause() {
    let mut t = Track {
        running: true,
        elapsed: 0,
    };
    let p = Point { x: 5, y: -30 };
    t.advance(500, 1000);
    assert_eq!(t.offset(p, 1000), p);
    t.running = false;
    t.advance(10, 1000);
    assert_eq!(t.elapsed, 500);
    t.running = true;
    t.advance(500, 1000);
    assert_eq!(t.elapsed, 0);
}
