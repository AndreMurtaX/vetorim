//! Original procedural effects. Simulation events drive a stereo PCM mixer.
use super::*;
use std::f32::consts::TAU;
const RATE: u32 = 44100;
#[derive(Clone, Copy, PartialEq, Debug)]
enum Cue {
    Select,
    Start,
    Jump,
    Gem,
    Brake,
    Touch,
    Perfect,
    Hit,
    Clear,
    Fail,
}
use Cue::*;
impl Cue {
    // Duration, initial and final resonant frequency, body and air gains.
    fn patch(self) -> (f32, f32, f32, f32, f32) {
        match self {
            Select => (0.095, 820., 450., 0.23, 0.09),
            Start => (0.55, 65., 315., 0.22, 0.25),
            Jump => (0.36, 145., 640., 0.10, 0.37),
            Gem => (0.34, 1230., 1430., 0.23, 0.025),
            Brake => (0.29, 380., 82., 0.05, 0.53),
            Touch => (0.16, 165., 44., 0.28, 0.29),
            Perfect => (0.44, 480., 960., 0.27, 0.11),
            Hit => (0.49, 149., 36., 0.45, 0.79),
            Clear => (1.1, 395., 1090., 0.26, 0.14),
            Fail => (0.86, 244., 49., 0.31, 0.19),
        }
    }
}
#[derive(Default)]
struct Mixer {
    seed: u32,
    filtered: f32,
    echo: Vec<f32>,
    cursor: usize,
    phase: f32,
    wind: [f32; 2],
    speed: f32,
    pan: f32,
    air: f32,
    voices: Vec<(Cue, u32)>,
}
impl Mixer {
    fn play(&mut self, cue: Cue) {
        if self.echo.is_empty() {
            self.echo.resize(5720, 0.);
        }
        if self.voices.len() < 10 {
            self.voices.push((cue, 0));
        }
    }
    #[cfg(any(windows, test))]
    fn events(&mut self, a: &Run, b: &Run) {
        if b.muted || b.mode == Mode::Paused {
            *self = Self::default();
            return;
        }
        if a.mode != b.mode || b.ticks < a.ticks {
            *self = Self::default();
            self.play(match b.mode {
                Mode::Running if a.mode != Mode::Paused => Start,
                Mode::Finished => Clear,
                Mode::Lost(_) => Fail,
                _ => Select,
            });
        } else if a.level != b.level || a.muted {
            self.play(Select);
        }
        if b.mode != Mode::Running {
            return;
        }
        if b.hits > a.hits {
            self.play(Hit);
        }
        if b.gems > a.gems {
            self.play(Gem);
        }
        if b.brake > a.brake && a.brake == 0 {
            self.play(Brake);
        }
        if b.lift > 0. && a.lift <= 0. {
            self.play(Jump);
        }
        if b.perfect > a.perfect {
            self.play(Perfect);
        } else if a.height > 0. && b.height == 0. && b.crash == 0 {
            self.play(Touch);
        }
    }
    fn noise(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        self.seed as f32 / 2147483648. - 1.
    }
    fn fill(&mut self, r: &Run, out: &mut [i16]) {
        if r.muted || r.mode == Mode::Paused {
            out.fill(0);
            return;
        }
        let target = if r.mode == Mode::Running {
            r.speed / 35.
        } else {
            0.
        };
        for stereo in out.as_chunks_mut::<2>().0 {
            self.speed += (target - self.speed) * 0.002;
            self.pan += (r.yaw * 1.8 - self.pan) * 0.002;
            self.air += (r.height.min(1.) - self.air) * 0.002;
            self.phase = (self.phase + TAU * (48. + self.speed * 82.) / RATE as f32) % TAU;
            let drive = self.speed
                * (0.095 - 0.055 * self.air)
                * (self.phase.sin() + 0.32 * (self.phase * 3.).sin());
            self.filtered += (self.noise() - self.filtered) * 0.19;
            let grit = self.filtered;
            let mut fx = 0.;
            self.voices.retain_mut(|(cue, frame)| {
                let (length, start, end, gain, noise) = cue.patch();
                let t = *frame as f32 / RATE as f32;
                let u = t / length;
                let phase = TAU * t * (start + 0.5 * (end - start) * u);
                let overtone = match cue {
                    Gem | Perfect | Clear => 2.013,
                    Hit | Fail => 1.14,
                    _ => 3.,
                };
                let body = phase.sin() + 0.38 * (phase * overtone).sin();
                let envelope = (t * 310.).min(1.) * (1. - u).powi(2);
                let layer = match cue {
                    Hit => 0.22 * (TAU * t * 55.).sin() + 0.32 * grit * (t * 119.).sin(),
                    Clear | Perfect | Gem => 0.085 * (phase * 1.51).sin() * (t * 26.).sin(),
                    Brake => 0.2 * grit * (t * 123.).sin(),
                    Jump => 0.26 * grit * (u * 6.).sin(),
                    _ => 0.,
                };
                fx += envelope * (gain * body + noise * grit + layer);
                *frame += 1;
                (*frame as f32) < length * RATE as f32
            });
            let mut reflections = [0.; 2];
            if !self.echo.is_empty() {
                for (i, delay) in [3793, 5719].iter().enumerate() {
                    reflections[i] =
                        self.echo[(self.cursor + self.echo.len() - delay) % self.echo.len()] * 0.24;
                }
                self.echo[self.cursor] = fx;
                self.cursor = (self.cursor + 1) % self.echo.len();
            }
            for (i, sample) in stereo.iter_mut().enumerate() {
                let n = self.noise();
                self.wind[i] += (n - self.wind[i]) * (0.028 + 0.12 * self.speed);
                let wind = self.wind[i] * self.speed * (0.23 + self.air * 0.25);
                let v = fx
                    + reflections[i]
                    + (wind + drive) * (1. + if i == 0 { -self.pan } else { self.pan });
                *sample = (28500. * v.tanh()) as i16;
            }
        }
    }
}
const DEMO: [Cue; 10] = [
    Select, Start, Jump, Gem, Brake, Touch, Perfect, Hit, Fail, Clear,
];
pub(super) fn render(path: &std::path::Path) -> Result<(), String> {
    use std::io::Write;
    let mut m = Mixer::default();
    let mut pcm = Vec::new();
    for (i, c) in DEMO.iter().enumerate() {
        let r = Run {
            mode: if (1..8).contains(&i) {
                Mode::Running
            } else {
                Mode::Ready
            },
            speed: 4. * i as f32,
            height: if i == 2 { 1. } else { 0. },
            ..Run::default()
        };
        m.play(*c);
        let mut samples = vec![
            0;
            if i >= 8 {
                RATE as usize * 2 + 22050
            } else {
                RATE as usize
            }
        ];
        m.fill(&r, &mut samples);
        pcm.extend(samples.into_iter().flat_map(i16::to_le_bytes));
    }
    let size = pcm.len() as u32;
    let mut data = b"RIFF".to_vec();
    data.extend((size + 36).to_le_bytes());
    data.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    data.extend(RATE.to_le_bytes());
    data.extend((RATE * 4).to_le_bytes());
    data.extend(b"\x04\0\x10\0data");
    data.extend(size.to_le_bytes());
    data.extend(pcm);
    std::fs::File::create_new(path)
        .and_then(|mut f| f.write_all(&data))
        .map_err(|e| e.to_string())
}

// Each header and its PCM storage have a stable address until the driver returns them.
#[cfg(windows)]
pub(super) mod device {
    use super::*;
    use windows_sys::Win32::Media::Audio::*;
    const SIZE: u32 = size_of::<WAVEHDR>() as u32;
    struct Block {
        header: *mut WAVEHDR,
        data: Box<[i16; 2048]>,
        pending: bool,
    }
    impl Block {
        fn new() -> Self {
            Self {
                header: Box::into_raw(Box::default()),
                data: Box::new([0; 2048]),
                pending: false,
            }
        }
        fn reclaim(&mut self, h: HWAVEOUT) -> Result<bool, String> {
            if self.pending {
                // SAFETY: pending headers remain allocated. Only successful unprepare transfers ownership back.
                match unsafe { waveOutUnprepareHeader(h, self.header, SIZE) } {
                    0 => self.pending = false,
                    WAVERR_STILLPLAYING => return Ok(false),
                    e => return Err(format!("Unprepare {e}")),
                }
            }
            Ok(true)
        }
    }
    impl Drop for Block {
        fn drop(&mut self) {
            if self.pending {
                // Even if reset failed, never release storage still owned by a driver.
                std::mem::forget(std::mem::replace(&mut self.data, Box::new([0; 2048])));
            } else {
                // SAFETY: allocated once in new and no longer owned by waveOut.
                unsafe {
                    drop(Box::from_raw(self.header));
                }
            }
        }
    }
    pub(in crate::sound) struct Output {
        h: HWAVEOUT,
        blocks: [Block; 3],
        next: usize,
        mixer: Mixer,
    }
    impl Output {
        pub(in crate::sound) fn open() -> Result<Self, String> {
            let mut h = std::ptr::null_mut();
            let format = WAVEFORMATEX {
                wFormatTag: 1,
                nChannels: 2,
                nSamplesPerSec: RATE,
                nAvgBytesPerSec: RATE * 4,
                nBlockAlign: 4,
                wBitsPerSample: 16,
                cbSize: 0,
            };
            // SAFETY: valid PCM format and output slot, no callback.
            let code = unsafe { waveOutOpen(&mut h, WAVE_MAPPER, &format, 0, 0, 0) };
            if code != 0 {
                return Err(format!("Audio device {code}"));
            }
            Ok(Self {
                h,
                blocks: std::array::from_fn(|_| Block::new()),
                next: 0,
                mixer: Mixer::default(),
            })
        }
        fn reset(&mut self) -> Result<(), String> {
            // SAFETY: open device, all submitted blocks remain alive.
            if unsafe { waveOutReset(self.h) } != 0 {
                return Err("Audio reset".into());
            }
            for block in &mut self.blocks {
                if !block.reclaim(self.h)? {
                    return Err("Audio still playing".into());
                }
            }
            self.next = 0;
            Ok(())
        }
        pub(in crate::sound) fn pump(&mut self, a: &Run, b: &Run) -> Result<usize, String> {
            if a.mode != b.mode || a.muted != b.muted || b.ticks < a.ticks {
                self.reset()?;
            }
            self.mixer.events(a, b);
            if b.muted || b.mode == Mode::Paused {
                return Ok(0);
            }
            let mut count = 0;
            for _ in 0..self.blocks.len() {
                let block = &mut self.blocks[self.next];
                if !block.reclaim(self.h)? {
                    break;
                }
                self.mixer.fill(b, &mut block.data[..]);
                // SAFETY: reclaimed header, fixed storage and byte length. No edits while pending.
                unsafe {
                    block.header.write(WAVEHDR {
                        lpData: block.data.as_mut_ptr().cast(),
                        dwBufferLength: 4096,
                        ..Default::default()
                    });
                    if waveOutPrepareHeader(self.h, block.header, SIZE) != 0 {
                        return Err("Audio prepare".into());
                    }
                    block.pending = true;
                    if waveOutWrite(self.h, block.header, SIZE) != 0 {
                        return Err("Audio write".into());
                    }
                }
                self.next = (self.next + 1) % self.blocks.len();
                count += 1;
            }
            Ok(count)
        }
        fn close(&mut self) -> Result<(), String> {
            let result = self.reset();
            // SAFETY: close the open handle once. A failed reset keeps any pending blocks alive.
            if unsafe { waveOutClose(self.h) } != 0 {
                return Err("Audio close".into());
            }
            self.h = std::ptr::null_mut();
            result
        }
    }
    impl Drop for Output {
        fn drop(&mut self) {
            if !self.h.is_null() {
                let _ = self.close();
            }
        }
    }
    pub(crate) fn check() -> Result<(), String> {
        let mut device = Output::open()?;
        let r = Run::default();
        if device.pump(&r, &r)? != 3 {
            return Err("Queue".into());
        }
        std::thread::sleep(std::time::Duration::from_millis(240));
        if device.pump(&r, &r)? == 0 {
            return Err("Recycle".into());
        }
        device.close()
    }
}
#[cfg(windows)]
pub(crate) struct Audio(Option<device::Output>);
#[cfg(windows)]
impl Audio {
    pub(crate) fn new() -> Self {
        Self(device::Output::open().ok())
    }
    pub(crate) fn update(&mut self, a: &Run, b: &Run) {
        if let Some(d) = &mut self.0
            && d.pump(a, b).is_err()
        {
            self.0 = None;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn voices_have_distinct_energy_and_headroom() {
        let mut shapes = std::collections::HashSet::new();
        for c in DEMO {
            let mut m = Mixer::default();
            m.play(c);
            let mut buf = vec![0; RATE as usize * 3];
            m.fill(&Run::default(), &mut buf);
            let peak = buf.iter().map(|v| v.abs()).max().unwrap();
            assert!((1800..28501).contains(&peak));
            assert!(buf.ends_with(&[0; 4096]));
            assert!(shapes.insert(buf[..1024].to_vec()));
        }
    }
    #[test]
    fn speed_stereo_and_quiet_transitions() {
        let mut m = Mixer::default();
        let mut r = Run {
            mode: Mode::Running,
            speed: 27.,
            ..Run::default()
        };
        let mut buf = [0; 4096];
        m.fill(&r, &mut buf);
        assert!(buf.as_chunks::<2>().0.iter().any(|p| p[0] != p[1]));
        let loud = buf.iter().map(|x| x.abs() as u64).sum::<u64>();
        let mut slow = r.clone();
        slow.speed = 5.;
        Mixer::default().fill(&slow, &mut buf);
        assert!(loud > 3 * buf.iter().map(|x| x.abs() as u64).sum::<u64>());
        for key in [77, 32] {
            let before = r.clone();
            r.advance(&[Input::Key(key)], 0);
            m.play(Hit);
            m.events(&before, &r);
            m.fill(&r, &mut buf);
            assert!(m.voices.is_empty() && buf == [0; 4096]);
            r.advance(&[Input::Key(key)], 0);
            m.events(&Run::default(), &r);
            assert_eq!(m.voices, [(Start, 0)]);
        }
    }
    #[test]
    fn dispatch_tracks_the_race() {
        let start = Run {
            mode: Mode::Running,
            ..Run::default()
        };
        let mut m = Mixer::default();
        let mut r = start.clone();
        r.advance(&[Input::Arrow(Arrow::Up)], 0);
        m.events(&start, &r);
        assert_eq!(m.voices, [(Jump, 0)]);
        let b = Run {
            gems: 1,
            hits: 1,
            brake: 2,
            ..start.clone()
        };
        m.events(&start, &b);
        assert_eq!(m.voices, [(Jump, 0), (Hit, 0), (Gem, 0), (Brake, 0)]);
        for (mode, cue) in [
            (Mode::Lost(Loss::Time), Fail),
            (Mode::Finished, Clear),
            (Mode::Ready, Select),
        ] {
            m.events(
                &start,
                &Run {
                    mode,
                    ..Run::default()
                },
            );
            assert_eq!(m.voices, [(cue, 0)]);
        }
    }
    #[cfg(windows)]
    #[test]
    fn no_device_is_silent() {
        Audio(None).update(&Run::default(), &Run::default());
    }
}
