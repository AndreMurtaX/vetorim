//! Windows one-shot output. The engine and headless replays never open a device.
#[cfg(windows)]
use windows_sys::Win32::Media::Audio::{PlaySoundA, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

#[cfg(any(windows, test))]
fn wave(samples: &[u8]) -> Vec<u8> {
    let count = samples.len() as u32;
    let mut bytes = Vec::with_capacity(44 + samples.len() + 1);
    bytes.extend(b"RIFF");
    bytes.extend((36 + count + count % 2).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes()); // PCM
    bytes.extend(1u16.to_le_bytes()); // mono
    bytes.extend(8000u32.to_le_bytes());
    bytes.extend(8000u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(8u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(count.to_le_bytes());
    bytes.extend(samples);
    if count % 2 == 1 {
        bytes.push(0);
    }
    bytes
}

#[cfg(windows)]
#[derive(Default)]
pub struct Channel {
    playing: Option<Vec<u8>>,
}
#[cfg(windows)]
impl Channel {
    fn stop(&mut self) -> bool {
        if self.playing.is_none() {
            return true;
        }
        // SAFETY: a null sound stops asynchronous playback before releasing its buffer.
        if unsafe { PlaySoundA(std::ptr::null(), std::ptr::null_mut(), 0) } == 0 {
            return false;
        }
        self.playing = None;
        true
    }
    pub fn submit(&mut self, command: Option<&[u8]>) {
        let Some(samples) = command else {
            return;
        };
        if !self.stop() {
            eprintln!("Cannot stop audio channel");
            return;
        }
        if samples.is_empty() {
            return;
        }
        if samples.len() > 8000 {
            eprintln!("Audio exceeds one second");
            return;
        }
        let bytes = wave(samples);
        // SAFETY: the allocation contains a complete WAVE and stays alive until stop.
        if unsafe {
            PlaySoundA(
                bytes.as_ptr(),
                std::ptr::null_mut(),
                SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
            )
        } != 0
        {
            self.playing = Some(bytes);
        } else {
            eprintln!("Audio playback unavailable");
        }
    }
}
#[cfg(windows)]
impl Drop for Channel {
    fn drop(&mut self) {
        if !self.stop() {
            // A failed driver stop must never leave a dangling asynchronous pointer.
            std::mem::forget(self.playing.take());
        }
    }
}

#[test]
fn audio_wave_header_and_padding() {
    for count in [1, 2, 7999, 8000] {
        let samples = vec![128; count];
        let bytes = wave(&samples);
        assert_eq!(&bytes[..4], b"RIFF");
        assert_eq!(&bytes[4..8], &((bytes.len() - 8) as u32).to_le_bytes());
        assert_eq!(&bytes[8..16], b"WAVEfmt ");
        assert_eq!(&bytes[20..24], &[1, 0, 1, 0]);
        assert_eq!(&bytes[24..28], &8000u32.to_le_bytes());
        assert_eq!(&bytes[32..36], &[1, 0, 8, 0]);
        assert_eq!(&bytes[36..40], b"data");
        assert_eq!(&bytes[40..44], &(count as u32).to_le_bytes());
        assert_eq!(&bytes[44..44 + count], samples);
        assert_eq!(bytes.len(), 44 + count + count % 2);
    }
}
