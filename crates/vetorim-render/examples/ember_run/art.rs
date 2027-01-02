//! Palette, sky, signage and instruments for the three mountain stages.
use super::*;

const MIDNIGHT: u32 = 0x10192f;
const SOFT: u32 = 0xaec7dc;
const MINT: u32 = 0x60f5cf;

#[derive(Clone, Copy)]
pub(super) struct Light {
    sky: [u32; 2],
    sun: u32,
    peaks: [u32; 4],
    cap: u32,
    pub snow: [u32; 6],
    pub pine: [u32; 2],
    pub marker: u32,
    pub shade: u32,
}
pub(super) const LIGHT: [Light; 3] = [
    Light {
        sky: [0x2175ae, 0xffe7b2],
        sun: 0xfff3b9,
        peaks: [0xb7d4e9, 0x7698bd, 0x779dbc, 0x4c668f],
        cap: 0xfff5df,
        snow: [0x98bed6, 0xb6d9eb, 0xd6eef5, 0xe0f4f6, 0xc5e5ee, 0xaed1e4],
        pine: [0x193553, 0x236781],
        marker: 0x208aab,
        shade: 0x7298bf,
    },
    Light {
        sky: [0x723b84, 0xffb466],
        sun: 0xffef8c,
        peaks: [0xfea580, 0xbf6e87, 0xac637b, 0x68456f],
        cap: 0xffffcf,
        snow: [0x9c85aa, 0xd7a7b3, 0xffd2b9, 0xffddc6, 0xeab4b0, 0xaf84a1],
        pine: [0x362345, 0x825062],
        marker: 0x984271,
        shade: 0x876285,
    },
    Light {
        sky: [0x081335, 0x53c4bd],
        sun: 0xc7fff5,
        peaks: [0x5982b1, 0x37477d, 0x29568b, 0x222f62],
        cap: 0x9feedf,
        snow: [0x2f4977, 0x426a99, 0x6694bc, 0x6f9dc7, 0x547db0, 0x38507e],
        pine: [0x101735, 0x263766],
        marker: 0x68ffec,
        shade: 0x22345c,
    },
];

impl Canvas {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        self.shape(Shape::Rect, x, y, w, h, color);
    }
    fn fade(&mut self, end: u32) {
        self.0.last_mut().unwrap().gradient = Some(Gradient {
            axis: GradientAxis::Vertical,
            end,
        });
    }
    fn tint(&mut self, alpha: u8) {
        self.0.last_mut().unwrap().alpha = alpha;
    }
    fn facet(&mut self, points: &[(i32, i32)], color: u32) {
        self.poly(
            &points
                .iter()
                .map(|&(x, y)| Point { x, y })
                .collect::<Vec<_>>(),
            color,
        );
    }
    fn stripe(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        let cut = (h / 4).min(13);
        self.facet(
            &[(x + cut, y), (x + w, y), (x + w - cut, y + h), (x, y + h)],
            color,
        );
    }
    fn centered(&mut self, y: i32, scale: i32, msg: &str, color: u32) {
        self.text(
            450 - (6 * msg.len() as i32 - 1) * scale / 2,
            y,
            scale,
            msg,
            color,
        );
    }
    pub(super) fn sky(&mut self, r: &Run) {
        let offset = (FOCAL * r.yaw.tan()).round() as i32;
        let light = LIGHT[r.level];
        self.rect(0, 0, 900, 300, light.sky[0]);
        self.fade(light.sky[1]);
        let x = 665 - offset;
        for (radius, alpha) in [(112, 24), (83, 34), (52, 255)] {
            self.shape(
                Shape::Ellipse,
                x - radius,
                112 - radius,
                radius * 2,
                radius * 2,
                light.sun,
            );
            self.tint(alpha);
        }
        if r.level == 2 {
            for i in 0..18 {
                let x = (i * 137 + 23 - offset).rem_euclid(900);
                self.rect(x, 12 + (i * 47) % 115, 2, 2, ICE);
            }
            for i in 0..5 {
                let x = 30 + i * 135 - offset;
                self.facet(
                    &[(x, 0), (x + 82, 0), (x + 221, 105), (x + 200, 122)],
                    0x54ffcb,
                );
                self.tint(32);
            }
        } else {
            for i in 0..5 {
                let x = i * 208 - 90 - offset;
                let y = 44 + i * 12;
                self.facet(
                    &[(x, y), (x + 130, y - 6), (x + 215, y), (x + 50, y + 2)],
                    0xffefdc,
                );
                self.tint(85);
            }
        }
        for row in 0_i32..2 {
            for j in -1..8 {
                let x = j * 147 + row * 42 - offset;
                let y = 46 + (j * 57 + row * 37 + r.level as i32 * 19).rem_euclid(79) + row * 53;
                let [a, b] = if row == 0 {
                    [light.peaks[0], light.peaks[1]]
                } else {
                    [light.peaks[2], light.peaks[3]]
                };
                let ridge = (x - 24, y + (235 - y) / 2);
                self.facet(&[(x, y), (x - 170, 235), (x + 14, 235), ridge], b);
                self.facet(&[(x, y), ridge, (x + 14, 235), (x + 160, 235)], a);
                self.facet(
                    &[
                        (x, y),
                        (x - 52, y + (235 - y) * 52 / 170),
                        (x - 14, y + 19),
                        (x - 9, y + 32),
                        (x + 10, y + 13),
                        (x + 45, y + (235 - y) * 45 / 160),
                    ],
                    light.cap,
                );
            }
        }
    }

    fn select(&mut self, r: &Run) {
        let l = r.course();
        self.facet(&[(0, 0), (429, 0), (318, 506), (0, 506)], MIDNIGHT);
        self.fade(0x203759);
        self.facet(&[(418, 0), (424, 0), (313, 506), (307, 506)], 0x365273);
        self.text(35, 34, 2, "VETORIM   /   ALPINE SERIES", MINT);
        self.text(33, 80, 10, "EMBER", ICE);
        self.text(33, 158, 10, "RUN", FIRE);
        for i in 0..3 {
            self.stripe(220 + i * 28, 160, 34, 66, if i == 0 { GOLD } else { FIRE });
        }
        self.text(35, 262, 2, "LEFT / RIGHT   SELECT", SOFT);
        self.text(35, 292, 3, l.peak, ICE);
        self.text(35, 329, 2, l.name, GOLD);
        self.text(
            35,
            358,
            2,
            &format!("{} GEMS   {}S   {} HP", l.goal, l.seconds, l.shields),
            ICE,
        );
        self.text(
            35,
            382,
            2,
            &format!("BEST  {:05}", r.records[r.level]),
            SOFT,
        );
        self.stripe(27, 421, 253, 57, FIRE);
        self.text(51, 439, 3, "SPACE START", MIDNIGHT);
        for i in 0..3 {
            self.stripe(
                678 + i * 64,
                457,
                56,
                8,
                if r.level == i as usize {
                    FIRE
                } else {
                    MIDNIGHT
                },
            );
        }
        self.rect(0, 506, 900, 34, MIDNIGHT);
        self.text(
            20,
            516,
            2,
            "COLLECT GOLD    JUMP ROCKS    BEAT THE CLOCK",
            ICE,
        );
        self.text(
            714,
            516,
            2,
            if r.muted { "M  UNMUTE" } else { "M  MUTE" },
            MINT,
        );
    }

    pub(super) fn hud(&mut self, r: &Run) {
        if r.mode == Mode::Ready {
            self.select(r);
            return;
        }
        let l = r.course();
        let hp = l.shields.saturating_sub(r.hits);
        self.rect(0, 0, 900, 5, MIDNIGHT);
        self.rect(0, 0, ((r.z / FINISH * 900.) as i32).max(1), 5, FIRE);
        self.stripe(14, 17, 201, 62, MIDNIGHT);
        self.stripe(14, 17, 19, 62, FIRE);
        self.text(44, 33, 4, &format!("{:03}", (r.speed * 3.6) as i32), ICE);
        self.text(127, 46, 2, "KM/H", SOFT);
        self.stripe(257, 17, 386, 62, MIDNIGHT);
        self.shape(Shape::Diamond, 280, 30, 18, 20, GOLD);
        self.text(
            308,
            31,
            3,
            &format!("{:02}/{:02}", r.gems, l.goal),
            if r.gems >= l.goal { MINT } else { ICE },
        );
        self.text(283, 59, 2, &format!("SCORE {:05}", r.score()), SOFT);
        self.text(468, 31, 2, l.peak, ICE);
        for i in 0..l.shields {
            self.stripe(
                468 + i as i32 * 22,
                56,
                20,
                12,
                if i >= hp {
                    0x37445a
                } else if hp == 1 {
                    FIRE
                } else {
                    MINT
                },
            );
        }
        self.stripe(685, 17, 201, 62, MIDNIGHT);
        self.text(
            711,
            27,
            3,
            &format!("{:02}.{:02}", r.remaining() / 100, r.remaining() % 100),
            if r.remaining() <= 1000 { GOLD } else { ICE },
        );
        self.text(
            711,
            56,
            2,
            &format!("LEFT {:03} M", (FINISH - r.z).ceil() as i32),
            SOFT,
        );
        if r.mode == Mode::Running {
            if r.passed < GEMS {
                let (x, _) = l.gem(r.passed);
                let lane = |x: f32| 450 + (x * 14.).round() as i32;
                self.stripe(297, 79, 306, 18, MIDNIGHT);
                self.rect(310, 86, 280, 3, 0x566781);
                self.rect(
                    lane(x - l.radius),
                    84,
                    lane(x + l.radius) - lane(x - l.radius),
                    7,
                    GOLD,
                );
                self.shape(Shape::Triangle, lane(r.x) - 6, 80, 12, 13, ICE);
            }
            let next = (r.z / 32.).floor() as i32 + 1;
            let (rock, z) = l.obstacle(next);
            if r.height == 0. && (r.x - rock).abs() < 1.6 && z - r.z < r.speed * 0.85 && z <= FINISH
            {
                self.stripe(372, 145, 156, 28, MIDNIGHT);
                self.centered(152, 2, "ROCK AHEAD", GOLD);
            }
            let cue = if r.crash > 0 {
                Some(("IMPACT  -1 HP".into(), FIRE))
            } else if r.landing > 0 {
                Some(("TOUCHDOWN".into(), MINT))
            } else if r.landing_window() {
                Some(("UP  LAND".into(), MINT))
            } else if r.perfect > 0 {
                Some(("PERFECT  +200".into(), MINT))
            } else if r.flash > 0 {
                Some((format!("BOOST  X{}", r.chain.min(5)), GOLD))
            } else if (r.x - l.center(r.z)).abs() > 7. && r.height == 0. {
                Some(("DEEP SNOW".into(), ICE))
            } else {
                None
            };
            if let Some((msg, color)) = cue {
                self.stripe(349, 107, 202, 32, MIDNIGHT);
                self.centered(116, 2, &msg, color);
            }
        } else {
            let (label, title, detail, action, color) = match r.mode {
                Mode::Paused => (
                    "RACE CONTROL",
                    "PAUSED",
                    format!("{} GEMS TO GO", l.goal.saturating_sub(r.gems)),
                    "SPACE RESUME",
                    MINT,
                ),
                Mode::Finished => (
                    "FINISH",
                    if r.level == 2 {
                        "SUMMIT ACE"
                    } else {
                        "RUN CLEAR"
                    },
                    format!("SCORE {}   BEST {}", r.score(), r.records[r.level]),
                    if r.level == 2 {
                        "SPACE FIRST LEVEL"
                    } else {
                        "SPACE NEXT LEVEL"
                    },
                    GOLD,
                ),
                Mode::Lost(reason) => (
                    "TRY AGAIN",
                    "RUN OVER",
                    match reason {
                        Loss::Time => "TIME EXPIRED".to_owned(),
                        Loss::Shields => "SHIELD DEPLETED".to_owned(),
                        Loss::Gems => format!("{} MORE GEMS NEEDED", l.goal - r.gems),
                    },
                    "SPACE RETRY",
                    FIRE,
                ),
                _ => unreachable!(),
            };
            self.rect(0, 5, 900, 501, MIDNIGHT);
            self.tint(77);
            self.stripe(223, 117, 454, 194, MIDNIGHT);
            self.stripe(231, 117, 446, 5, color);
            self.centered(140, 2, label, color);
            self.centered(169, 6, title, ICE);
            self.centered(230, 2, &detail, SOFT);
            self.centered(272, 2, action, color);
        }
        self.rect(0, 506, 900, 34, MIDNIGHT);
        self.text(15, 516, 2, "L/R STEER   UP JUMP + LAND   DOWN BRAKE", ICE);
        let pause = if r.mode == Mode::Running {
            "SPACE PAUSE"
        } else {
            ""
        };
        let audio = if r.muted { "SOUND" } else { "MUTE" };
        self.text(
            536,
            516,
            2,
            &format!("{pause:11}   R MENU  M {audio}"),
            MINT,
        );
    }
}
