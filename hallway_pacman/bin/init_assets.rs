use image::{ImageBuffer, Rgba};
use std::{fs, path::Path};

const S: i32 = 32;
type Sprite = ImageBuffer<Rgba<u8>, Vec<u8>>;

fn blank(frames: u32) -> Sprite {
    ImageBuffer::from_pixel((S as u32) * frames, S as u32, Rgba([0, 0, 0, 0]))
}

fn pixel(img: &mut Sprite, x: i32, y: i32, color: [u8; 4]) {
    if x >= 0 && y >= 0 && x < img.width() as i32 && y < img.height() as i32 {
        img.put_pixel(x as u32, y as u32, Rgba(color));
    }
}

fn circle(img: &mut Sprite, cx: i32, cy: i32, radius: i32, color: [u8; 4]) {
    for y in -radius..=radius {
        for x in -radius..=radius {
            if x * x + y * y <= radius * radius {
                pixel(img, cx + x, cy + y, color);
            }
        }
    }
}

fn save(img: Sprite, name: &str) {
    img.save(Path::new("./assets").join(name))
        .unwrap_or_else(|err| panic!("could not save ./assets/{name}: {err}"));
}

fn pacman() -> Sprite {
    let mut img = blank(2);
    let yellow = [255, 220, 0, 255];

    for frame in 0..2 {
        let ox = frame * S;
        for y in 0..S {
            for x in 0..S {
                let dx = x - 16;
                let dy = y - 16;
                let inside = dx * dx + dy * dy <= 13 * 13;
                // The first frame has an open, right-facing mouth.
                let mouth = frame == 0 && dx > 0 && dy.abs() < dx / 2;
                if inside && !mouth {
                    pixel(&mut img, ox + x, y, yellow);
                }
            }
        }
        circle(&mut img, ox + 18, 9, 2, [35, 35, 35, 255]);
    }

    img
}

fn ghost(color: [u8; 4]) -> Sprite {
    let mut img = blank(2);

    for frame in 0..2 {
        let ox = frame * S;

        // Dome and body.
        circle(&mut img, ox + 16, 14, 12, color);
        for y in 14..26 {
            for x in 4..28 {
                pixel(&mut img, ox + x, y, color);
            }
        }

        // Alternating bottom points animate the ghost's tendrils.
        for leg in 0..4 {
            let x = ox + 4 + leg * 6;
            let bottom = if (leg + frame) % 2 == 0 { 30 } else { 27 };
            for y in 24..bottom {
                for dx in 0..6 {
                    pixel(&mut img, x + dx, y, color);
                }
            }
        }

        // Eyes look right by default; the game can horizontally flip the sprite.
        circle(&mut img, ox + 11, 14, 4, [255, 255, 255, 255]);
        circle(&mut img, ox + 21, 14, 4, [255, 255, 255, 255]);
        circle(&mut img, ox + 13, 15, 2, [25, 65, 180, 255]);
        circle(&mut img, ox + 23, 15, 2, [25, 65, 180, 255]);
    }

    img
}

fn pellet(radius: i32) -> Sprite {
    let mut img = blank(1);
    circle(&mut img, 16, 16, radius, [255, 225, 170, 255]);
    img
}

fn main() {
    fs::create_dir_all("./assets").expect("could not create ./assets");

    save(ghost([235, 45, 45, 255]), "ghost_red.png");
    save(ghost([65, 95, 255, 255]), "ghost_scared.png");
    save(pacman(), "pacman.png");
    save(pellet(3), "pellet.png");
    save(pellet(8), "power_pellet.png");

    println!("Generated placeholder sprite sheets in ./assets");
}
