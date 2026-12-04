use image::{ImageBuffer, Rgba};
use std::{env, path::PathBuf};

const S: u32 = 32;

fn put(img: &mut ImageBuffer<Rgba<u8>, Vec<u8>>, x: i32, y: i32, c: [u8; 4]) {
    if x >= 0 && y >= 0 && x < img.width() as i32 && y < img.height() as i32 {
        img.put_pixel(x as u32, y as u32, Rgba(c));
    }
}

fn circle(
    img: &mut ImageBuffer<Rgba<u8>, Vec<u8>>,
    cx: i32, cy: i32, radius: i32, color: [u8; 4],
) {
    for y in -radius..=radius {
        for x in -radius..=radius {
            if x * x + y * y <= radius * radius {
                put(img, cx + x, cy + y, color);
            }
        }
    }
}

fn save(name: &str, img: &ImageBuffer<Rgba<u8>, Vec<u8>>) {
    let path = PathBuf::from(env::var("OUT_DIR").unwrap()).join(name);
    img.save(path).unwrap();
}

fn main() {
    // Pac-Man: two 32x32 frames, facing right with open/closed mouth.
    let mut pac = ImageBuffer::from_pixel(S * 2, S, Rgba([0, 0, 0, 0]));
    for frame in 0..2 {
        let cx = (frame * S + S / 2) as i32;
        let cy = (S / 2) as i32;

        for y in 0..S as i32 {
            for x in 0..S as i32 {
                let dx = x - (S / 2) as i32;
                let dy = y - cy;
                if dx * dx + dy * dy <= 13 * 13 {
                    let mouth_open = frame == 0
                        && dx > 0
                        && dy.abs() < dx / 2;
                    if !mouth_open {
                        put(&mut pac, frame as i32 * S as i32 + x, y, [255, 220, 0, 255]);
                    }
                }
            }
        }
        // Eye
        circle(&mut pac, cx + 2, cy - 7, 2, [30, 30, 30, 255]);
    }
    save("pacman.png", &pac);

    // Red ghost: two frames; the small bottom-edge difference gives a walk cycle.
    let mut ghost = ImageBuffer::from_pixel(S * 2, S, Rgba([0, 0, 0, 0]));
    for frame in 0..2 {
        let ox = (frame * S) as i32;
        circle(&mut ghost, ox + 16, 14, 12, [235, 45, 45, 255]);
        for y in 14..27 {
            for x in 4..28 {
                put(&mut ghost, ox + x, y, [235, 45, 45, 255]);
            }
        }

        for x in 0..24 {
            let edge = if frame == 0 { 27 } else if x % 8 < 4 { 29 } else { 27 };
            for y in 27..edge {
                put(&mut ghost, ox + 4 + x, y, [235, 45, 45, 255]);
            }
        }

        circle(&mut ghost, ox + 11, 15, 4, [255, 255, 255, 255]);
        circle(&mut ghost, ox + 21, 15, 4, [255, 255, 255, 255]);
        circle(&mut ghost, ox + 12, 16, 2, [30, 70, 180, 255]);
        circle(&mut ghost, ox + 22, 16, 2, [30, 70, 180, 255]);
    }
    save("ghost.png", &ghost);

    // One-frame sprite sheets for both pellet types.
    let mut pellet = ImageBuffer::from_pixel(S, S, Rgba([0, 0, 0, 0]));
    circle(&mut pellet, 16, 16, 3, [255, 225, 170, 255]);
    save("pellet.png", &pellet);

    let mut power = ImageBuffer::from_pixel(S, S, Rgba([0, 0, 0, 0]));
    circle(&mut power, 16, 16, 8, [255, 225, 170, 255]);
    save("power.png", &power);

    println!("cargo:rerun-if-changed=build.rs");
}
