use ggez::{
    event::{self, EventHandler},
    glam::Vec2,
    graphics::{self, Canvas, Color, DrawParam, Image, Rect, Text},
    input::keyboard::KeyCode,
    Context, ContextBuilder, GameResult,
};

const MAP: &str = "r............p.....*";
const CELL: f32 = 36.0;
const HALL_Y: f32 = 110.0;
const WINDOW_H: f32 = 180.0;
const PAC_SPEED: f32 = 115.0;
const GHOST_SPEED: f32 = 55.0;
const POWER_SECS: f32 = 5.0;
const ANIM_SECS: f32 = 0.15;

struct Game {
    pac_x: f32,
    ghost_x: f32,
    direction: f32,
    pellets: Vec<f32>,
    power_x: Option<f32>,
    frightened: f32,
    animation: f32,
    frame: usize,
    game_over: bool,
    won: bool,
    pac_image: Image,
    ghost_image: Image,
    pellet_image: Image,
    power_image: Image,
}

impl Game {
    fn new(ctx: &mut Context) -> GameResult<Self> {
        let pac_image = Image::from_bytes(
            ctx, include_bytes!(concat!(env!("OUT_DIR"), "/pacman.png"))
        )?;
        let ghost_image = Image::from_bytes(
            ctx, include_bytes!(concat!(env!("OUT_DIR"), "/ghost.png"))
        )?;
        let pellet_image = Image::from_bytes(
            ctx, include_bytes!(concat!(env!("OUT_DIR"), "/pellet.png"))
        )?;
        let power_image = Image::from_bytes(
            ctx, include_bytes!(concat!(env!("OUT_DIR"), "/power.png"))
        )?;

        let mut game = Self {
            pac_x: 0.0,
            ghost_x: 0.0,
            direction: 0.0,
            pellets: Vec::new(),
            power_x: None,
            frightened: 0.0,
            animation: 0.0,
            frame: 0,
            game_over: false,
            won: false,
            pac_image,
            ghost_image,
            pellet_image,
            power_image,
        };
        game.reset();
        Ok(game)
    }

    fn reset(&mut self) {
        let chars: Vec<char> = MAP.chars().collect();
        self.pac_x = chars.iter().position(|&c| c == 'p').unwrap() as f32 * CELL;
        self.ghost_x = chars.iter().position(|&c| c == 'r').unwrap() as f32 * CELL;
        self.pellets = chars.iter().enumerate()
            .filter(|(_, c)| **c == '.')
            .map(|(i, _)| i as f32 * CELL)
            .collect();
        self.power_x = chars.iter().position(|&c| c == '*').map(|i| i as f32 * CELL);
        self.direction = 0.0;
        self.frightened = 0.0;
        self.animation = 0.0;
        self.frame = 0;
        self.game_over = false;
        self.won = false;
    }

    fn check_collision(&mut self) {
        if (self.pac_x - self.ghost_x).abs() < 20.0 {
            if self.frightened > 0.0 {
                self.ghost_x = MAP.chars().position(|c| c == 'r').unwrap() as f32 * CELL;
                self.frightened = 0.0;
            } else {
                self.game_over = true;
            }
        }
    }

    fn draw_sprite(
        canvas: &mut Canvas,
        image: &Image,
        x: f32,
        y: f32,
        frame: usize,
        frames: usize,
    ) {
        let source = Rect::new(
            frame as f32 / frames as f32,
            0.0,
            1.0 / frames as f32,
            1.0,
        );
        canvas.draw(
            image,
            DrawParam::default()
                .src(source)
                .dest(Vec2::new(x - 16.0, y - 16.0)),
        );
    }
}

impl EventHandler for Game {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        if ctx.keyboard.is_key_pressed(KeyCode::R) {
            self.reset();
        }
        if self.game_over {
            return Ok(());
        }

        let dt = ctx.time.delta().as_secs_f32();

        // Holding an arrow sets direction. With neither held, keep moving.
        if ctx.keyboard.is_key_pressed(KeyCode::Left) {
            self.direction = -1.0;
        } else if ctx.keyboard.is_key_pressed(KeyCode::Right) {
            self.direction = 1.0;
        }

        let old_x = self.pac_x;
        let max_x = (MAP.len() - 1) as f32 * CELL;
        self.pac_x = (self.pac_x + self.direction * PAC_SPEED * dt).clamp(0.0, max_x);

        if (self.pac_x - old_x).abs() > 0.0 {
            self.animation += dt;
            if self.animation >= ANIM_SECS {
                self.animation = 0.0;
                self.frame = 1 - self.frame;
            }
        }

        self.pellets.retain(|&x| (x - self.pac_x).abs() > 13.0);

        if self.power_x.is_some_and(|x| (x - self.pac_x).abs() <= 15.0) {
            self.power_x = None;
            self.frightened = POWER_SECS;
        }

        self.frightened = (self.frightened - dt).max(0.0);

        let ghost_direction = if self.frightened > 0.0 {
            if self.ghost_x < self.pac_x { -1.0 } else { 1.0 }
        } else {
            if self.ghost_x < self.pac_x { 1.0 } else { -1.0 }
        };
        self.ghost_x = (self.ghost_x + ghost_direction * GHOST_SPEED * dt)
            .clamp(0.0, max_x);

        self.check_collision();
        self.won = self.pellets.is_empty() && self.power_x.is_none();
        if self.won {
            self.game_over = true;
        }

        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = graphics::Canvas::from_frame(ctx, Color::from_rgb(15, 15, 28));
        let width = MAP.len() as f32 * CELL;

        let hallway = graphics::Mesh::new_line(
            ctx,
            &[Vec2::new(0.0, HALL_Y + 16.0), Vec2::new(width, HALL_Y + 16.0)],
            4.0,
            Color::from_rgb(75, 75, 105),
        )?;
        canvas.draw(&hallway, DrawParam::default());

        for &x in &self.pellets {
            Self::draw_sprite(&mut canvas, &self.pellet_image, x, HALL_Y, 0, 1);
        }
        if let Some(x) = self.power_x {
            Self::draw_sprite(&mut canvas, &self.power_image, x, HALL_Y, 0, 1);
        }

        // Tint the ghost blue while frightened.
        let ghost_source = Rect::new(0.0, 0.0, 0.5, 1.0);
        let ghost_color = if self.frightened > 0.0 {
            Color::from_rgb(100, 120, 255)
        } else {
            Color::WHITE
        };
        canvas.draw(
            &self.ghost_image,
            DrawParam::default()
                .src(ghost_source)
                .dest(Vec2::new(self.ghost_x - 16.0, HALL_Y - 16.0))
                .color(ghost_color),
        );

        Self::draw_sprite(&mut canvas, &self.pac_image, self.pac_x, HALL_Y, self.frame, 2);

        let message = if self.won {
            "You win!  Press R to restart"
        } else if self.game_over {
            "Caught!  Press R to restart"
        } else {
            "Left / Right: move    R: restart"
        };
        canvas.draw(&Text::new(message), DrawParam::default().dest(Vec2::new(12.0, 24.0)));
        canvas.finish(ctx)
    }
}

fn main() -> GameResult {
    let width = MAP.len() as f32 * CELL;
    let (mut ctx, event_loop) = ContextBuilder::new("hallway_pacman", "example")
        .window_setup(ggez::conf::WindowSetup::default().title("1-D Pac-Man"))
        .window_mode(ggez::conf::WindowMode::default().dimensions(width, WINDOW_H))
        .build()?;

    let game = Game::new(&mut ctx)?;
    event::run(ctx, event_loop, game)
}
