use ggez::{
    event::{self, EventHandler},
    glam::Vec2,
    graphics::{self, Color, DrawMode, DrawParam, Mesh, Rect, Text},
    input::keyboard::KeyCode,
    Context, ContextBuilder, GameResult,
};
use std::time::Duration;

const MAP: &str = "r............p.....*";
const CELL: f32 = 36.0;
const HEIGHT: f32 = 180.0;
const STEP_TIME: f32 = 0.16;
const POWER_TIME: f32 = 5.0;

struct Game {
    pacman: usize,
    ghost: usize,
    pellets: Vec<bool>,
    power_pellet: Option<usize>,
    frightened_for: f32,
    step_timer: f32,
    game_over: bool,
    won: bool,
}

impl Game {
    fn new() -> Self {
        let chars: Vec<char> = MAP.chars().collect();
        let pacman = chars.iter().position(|&c| c == 'p').unwrap();
        let ghost = chars.iter().position(|&c| c == 'r').unwrap();
        let power_pellet = chars.iter().position(|&c| c == '*');

        Self {
            pacman,
            ghost,
            pellets: chars.iter().map(|&c| c == '.').collect(),
            power_pellet,
            frightened_for: 0.0,
            step_timer: 0.0,
            game_over: false,
            won: false,
        }
    }

    fn restart(&mut self) {
        *self = Self::new();
    }

    fn move_one_step(&mut self, direction: i32) {
        let next = self.pacman as i32 + direction;
        if next < 0 || next >= MAP.len() as i32 {
            return;
        }

        self.pacman = next as usize;
        self.pellets[self.pacman] = false;

        if self.power_pellet == Some(self.pacman) {
            self.power_pellet = None;
            self.frightened_for = POWER_TIME;
        }

        self.check_collision();
        self.won = !self.pellets.iter().any(|&pellet| pellet)
            && self.power_pellet.is_none();
        if self.won {
            self.game_over = true;
        }
    }

    fn check_collision(&mut self) {
        if self.pacman == self.ghost {
            if self.frightened_for > 0.0 {
                self.ghost = MAP.chars().position(|c| c == 'r').unwrap();
                self.frightened_for = 0.0;
            } else {
                self.game_over = true;
            }
        }
    }
}

impl EventHandler for Game {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        if ctx.keyboard.is_key_pressed(KeyCode::R) {
            self.restart();
        }

        if self.game_over {
            return Ok(());
        }

        let dt = ctx.time.delta().as_secs_f32();
        self.frightened_for = (self.frightened_for - dt).max(0.0);
        self.step_timer += dt;

        if self.step_timer >= STEP_TIME {
            self.step_timer = 0.0;

            let direction = if ctx.keyboard.is_key_pressed(KeyCode::Right)
                || ctx.keyboard.is_key_pressed(KeyCode::D)
            {
                1
            } else if ctx.keyboard.is_key_pressed(KeyCode::Left)
                || ctx.keyboard.is_key_pressed(KeyCode::A)
            {
                -1
            } else {
                0
            };

            if direction != 0 {
                self.move_one_step(direction);
            }

            if !self.game_over {
                if self.frightened_for > 0.0 {
                    // While frightened, the ghost moves away from Pac-Man.
                    if self.ghost < self.pacman && self.ghost > 0 {
                        self.ghost -= 1;
                    } else if self.ghost > self.pacman && self.ghost + 1 < MAP.len() {
                        self.ghost += 1;
                    }
                } else if self.ghost < self.pacman {
                    self.ghost += 1;
                } else if self.ghost > self.pacman {
                    self.ghost -= 1;
                }

                self.check_collision();
            }
        }

        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = graphics::Canvas::from_frame(ctx, Color::from_rgb(18, 18, 30));
        let chars: Vec<char> = MAP.chars().collect();

        for (i, &tile) in chars.iter().enumerate() {
            let x = i as f32 * CELL + CELL / 2.0;
            let y = HEIGHT / 2.0;

            if self.pellets[i] {
                let pellet = Mesh::new_circle(
                    ctx,
                    DrawMode::fill(),
                    Vec2::new(x, y),
                    4.0,
                    0.5,
                    Color::from_rgb(255, 230, 170),
                )?;
                canvas.draw(&pellet, DrawParam::default());
            }

            if self.power_pellet == Some(i) {
                let power = Mesh::new_circle(
                    ctx,
                    DrawMode::fill(),
                    Vec2::new(x, y),
                    8.0,
                    0.5,
                    Color::from_rgb(255, 230, 170),
                )?;
                canvas.draw(&power, DrawParam::default());
            }

            if tile != '.' && tile != '*' {
                let wall = Mesh::new_rectangle(
                    ctx,
                    DrawMode::fill(),
                    Rect::new(i as f32 * CELL, y - 3.0, CELL, 6.0),
                    Color::from_rgb(65, 65, 90),
                )?;
                canvas.draw(&wall, DrawParam::default());
            }
        }

        let ghost_color = if self.frightened_for > 0.0 {
            Color::from_rgb(70, 100, 255)
        } else {
            Color::from_rgb(240, 60, 60)
        };

        let ghost = Mesh::new_circle(
            ctx,
            DrawMode::fill(),
            Vec2::new(self.ghost as f32 * CELL + CELL / 2.0, HEIGHT / 2.0),
            13.0,
            0.5,
            ghost_color,
        )?;
        canvas.draw(&ghost, DrawParam::default());

        let pacman = Mesh::new_circle(
            ctx,
            DrawMode::fill(),
            Vec2::new(self.pacman as f32 * CELL + CELL / 2.0, HEIGHT / 2.0),
            13.0,
            0.5,
            Color::from_rgb(255, 220, 0),
        )?;
        canvas.draw(&pacman, DrawParam::default());

        let status = if self.won {
            "You win! Press R to restart"
        } else if self.game_over {
            "Caught! Press R to restart"
        } else {
            "Move: ←/→ or A/D    Power pellet frightens the ghost"
        };
        canvas.draw(
            &Text::new(status),
            DrawParam::default().dest(Vec2::new(12.0, 20.0)),
        );

        canvas.finish(ctx)
    }
}

fn main() -> GameResult {
    let width = MAP.len() as f32 * CELL;
    let (ctx, event_loop) = ContextBuilder::new("hallway_pacman", "you")
        .window_setup(ggez::conf::WindowSetup::default().title("1-D Pac-Man"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(width, HEIGHT)
                .resizable(false),
        )
        .build()?;

    event::run(ctx, event_loop, Game::new())
}
