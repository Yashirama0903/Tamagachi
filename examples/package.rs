//! Add Pip's Explorer icon to a copy of the release build, using only Windows.
#[allow(dead_code)]
#[path = "../src/sprite.rs"]
mod sprite;
use std::{fs, io, os::windows::ffi::OsStrExt, path::Path};

#[link(name = "kernel32")]
extern "system" {
    fn BeginUpdateResourceW(path: *const u16, delete: i32) -> isize;
    fn UpdateResourceW(
        update: isize,
        kind: usize,
        id: usize,
        lang: u16,
        data: *const u8,
        len: u32,
    ) -> i32;
    fn EndUpdateResourceW(update: isize, discard: i32) -> i32;
}

fn image(n: usize) -> Vec<u8> {
    let mut pixels = vec![0; n * n];
    sprite::scaled(sprite::Pose::Idle, n, &mut pixels);
    let stride = n.div_ceil(32) * 4;
    let mut data = Vec::new();
    for v in [
        40,
        n as u32,
        2 * n as u32,
        0x200001,
        0,
        (n * n * 4) as u32,
        0,
        0,
        0,
        0,
    ] {
        data.extend(v.to_le_bytes());
    }
    for row in pixels.chunks(n).rev() {
        for color in row {
            data.extend(color.to_le_bytes());
        }
    }
    for row in pixels.chunks(n).rev() {
        let mut mask = vec![0; stride];
        for (x, color) in row.iter().enumerate() {
            if *color == 0 {
                mask[x / 8] |= 128 >> (x % 8);
            }
        }
        data.extend(mask);
    }
    data
}
fn main() -> io::Result<()> {
    let out = Path::new(concat!("dist/v", env!("CARGO_PKG_VERSION")));
    fs::create_dir_all(out)?;
    let path = out.join("Tamagachi.exe");
    fs::copy("target/release/tamagachi.exe", &path)?;
    let name: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    unsafe {
        let update = BeginUpdateResourceW(name.as_ptr(), 0);
        if update == 0 {
            return Err(io::Error::last_os_error());
        }
        let insert = |kind, id, data: &[u8]| -> io::Result<()> {
            if UpdateResourceW(update, kind, id, 0, data.as_ptr(), data.len() as u32) == 0 {
                let error = io::Error::last_os_error();
                EndUpdateResourceW(update, 1);
                return Err(error);
            }
            Ok(())
        };
        let sizes = [16, 24, 32, 48, 96, 144];
        let mut group = vec![0, 0, 1, 0, sizes.len() as u8, 0];
        for (i, n) in sizes.into_iter().enumerate() {
            let bmp = image(n);
            insert(3, i + 1, &bmp)?;
            group.extend([n as u8, n as u8, 0, 0, 1, 0, 32, 0]);
            group.extend((bmp.len() as u32).to_le_bytes());
            group.extend(((i + 1) as u16).to_le_bytes());
        }
        insert(14, 1, &group)?;
        if EndUpdateResourceW(update, 0) == 0 {
            return Err(io::Error::last_os_error());
        }
    }
    println!("Created {}", path.display());
    Ok(())
}
