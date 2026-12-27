//! Attach a short, canonical PCM WAVE to one editable display object.
use super::{Scene, Studio};
use std::{io::Read, path::Path};

fn samples(data: &[u8]) -> Result<&[u8], String> {
    if data.len() < 45
        || data.len() > 8044
        || &data[..4] != b"RIFF"
        || &data[8..16] != b"WAVEfmt "
        || &data[36..40] != b"data"
    {
        return Err("Expected a canonical PCM WAVE header".into());
    }
    let field = |i: usize| u32::from_le_bytes(data[i..i + 4].try_into().unwrap());
    let n = field(40) as usize;
    let end = 44 + n.min(8000);
    if !(1..=8000).contains(&n)
        || field(4) as usize != data.len() - 8
        || field(16) != 16
        || field(20) != (1 << 16 | 1)
        || field(24) != 8000
        || field(28) != 8000
        || field(32) != (8 << 16 | 1)
        || !(data.len() == end || (n % 2 == 1 && data.len() == end + 1 && data[end] == 0))
    {
        return Err("Expected up to one second of 8000 Hz, mono, unsigned 8-bit PCM".into());
    }
    Ok(&data[44..end])
}

pub(super) fn attach(drawing: &Path, id: &str, wav: &Path, out: &Path) -> Result<(), String> {
    if !out
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("json"))
        || !wav
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("wav"))
        || !wav.symlink_metadata().map_err(|e| e.to_string())?.is_file()
    {
        return Err("Choose a regular .wav file and a new .json drawing".into());
    }
    let mut source = Studio::new(Scene::read(drawing)?)?.source;
    let layer = source
        .objects
        .iter_mut()
        .find(|o| o.id == id)
        .ok_or("Unknown audio target")?;
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let input = super::browser::open_regular(wav)?;
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    let input = std::fs::File::open(wav).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    input
        .take(8045)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    layer.pcm8 = samples(&bytes)?.to_vec();
    Studio::new(source)?.source.save_new(out)
}

#[test]
fn audio_import_checks_size_and_format() {
    let mut header = Vec::from(*b"RIFF");
    header.extend(38u32.to_le_bytes());
    header.extend(b"WAVEfmt ");
    for field in [16u32, 65537, 8000, 8000, 524289] {
        header.extend(field.to_le_bytes());
    }
    header.extend(b"data");
    header.extend(1u32.to_le_bytes());
    header.extend([128, 0]);
    assert_eq!(samples(&header).unwrap(), &[128]);
    for i in [0, 4, 8, 12, 16, 20, 22, 24, 28, 32, 34, 36, 40, 45] {
        let mut bad = header.clone();
        bad[i] ^= 64;
        assert!(samples(&bad).is_err());
    }
    for n in 0..header.len() {
        assert!(samples(&header[..n]).is_err());
    }
    assert!(samples(&[0; 8045]).is_err());
}
