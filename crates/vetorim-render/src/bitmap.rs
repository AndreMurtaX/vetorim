//! Exclusive stage image output for Studio and Player.
use std::{io::Write, path::Path};

pub fn validate(output: &Path) -> Result<(), String> {
    if !output
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("bmp"))
        || !output
            .file_name()
            .and_then(|s| s.to_str())
            .is_some_and(|s| !s.contains(':'))
    {
        return Err("Choose a new .bmp file".into());
    }
    if output.try_exists().map_err(|e| e.to_string())? {
        return Err("Capture destination already exists".into());
    }
    Ok(())
}

pub fn write_new(output: &Path, bgra: &[u8]) -> Result<(), String> {
    validate(output)?;
    let data = bitmap(bgra)?;
    let mut file = std::fs::File::create_new(output).map_err(|e| e.to_string())?;
    file.write_all(&data)
        .and_then(|_| file.sync_all())
        .map_err(|e| format!("Incomplete capture {}: {e}", output.display()))?;
    Ok(())
}

/// A 900-pixel BGR row already ends on a four-byte boundary.
fn bitmap(bgra: &[u8]) -> Result<Vec<u8>, String> {
    const SIZE: u32 = 900 * 540 * 3;
    if bgra.len() != 900 * 540 * 4 {
        return Err("Unexpected stage buffer size".into());
    }
    let mut out = Vec::with_capacity(54 + SIZE as usize);
    out.extend_from_slice(b"BM");
    for word in [54 + SIZE, 0, 54, 40, 900, 540] {
        out.extend_from_slice(&word.to_le_bytes());
    }
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    for word in [0, SIZE, 0, 0, 0, 0] {
        out.extend_from_slice(&word.to_le_bytes());
    }
    for row in bgra.as_chunks::<{ 900 * 4 }>().0.iter().rev() {
        for pixel in row.as_chunks::<4>().0 {
            out.extend_from_slice(&pixel[..3]);
        }
    }
    Ok(out)
}

#[test]
fn bmp_orientation_and_channels() {
    assert!(bitmap(&[0; 4]).is_err());
    let mut stage = vec![0; 900 * 540 * 4];
    stage[..4].copy_from_slice(&[1, 2, 3, 255]);
    stage[539 * 900 * 4..][..4].copy_from_slice(&[10, 20, 30, 255]);
    let bmp = bitmap(&stage).unwrap();
    assert_eq!(&bmp[..2], b"BM");
    assert_eq!(bmp.len(), 54 + 900 * 540 * 3);
    assert_eq!(&bmp[54..57], &[10, 20, 30]);
    assert_eq!(&bmp[54 + 539 * 2700..][..3], &[1, 2, 3]);
}
