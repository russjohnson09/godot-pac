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

const PACMAN_SPEED: f32 = 115.0;
const GHOST_SPEED: f32 = 55.0;
const POWER_DURATION: f32 = 5.0;
const FRAME_DURATION: f32 = 0.15;
const COLLECT_DISTANCE: f32 = 15.0;
const COLLISION_DISTANCE: f32 = 20.0;

struct Game {
    pacman_x: f32,
    ghost_x: f32,
    direction: f32,
    pacman_facing_right: bool,
    ghost_facing_right: bool,

    pellets: Vec<f32>,
    power_pellet: Option<f32>,
    frightened_for: f32,

    animation_timer: f32,
    animation_frame: usize,
    game_over: bool,
    won: bool,
    restart_was_down: bool,

    pacman_image: Image,
    ghost_red_image: Image,
    ghost_scared_image: Image,
    pellet_image: Image,
    power_pellet_image: Image,
}

impl Game {
    fn new(ctx: &mut Context) -> GameResult<Self> {
        let pacman_image = Image::from_path(ctx, "../assets/pacman.png")?;
        let ghost_red_image = Image::from_path(ctx, "./assets/ghost_red.png")?;
        let ghost_scared_image = Image::from_path(ctx, "./assets/ghost_scared.png")?;
        let pellet_image = Image::from_path(ctx, "./assets/pellet.png")?;
        let power_pellet_image = Image::from_path(ctx, "./assets/power_pellet.png")?;

        let mut game = Self {
            pacman_x: 0.0,
            ghost_x: 0.0,
            direction: 0.0,
            pacman_facing_right: true,
            ghost_facing_right: true,

            pellets: Vec::new(),
            power_pellet: None,
            frightened_for: 0.0,

            animation_timer: 0.0,
            animation_frame: 0,
            game_over: false,
            won: false,
            restart_was_down: false,

            pacman_image,
            ghost_red_image,
            ghost_scared_image,
            pellet_image,
            power_pellet_image,
        };

        game.reset();
        Ok(game)
    }

    fn reset(&mut self) {
        let tiles: Vec<char> = MAP.chars().collect();

        self.pacman_x = tiles
            .iter()
            .position(|&tile| tile == 'p')
            .expect("map must contain a pacman start") as f32
            * CELL
            + CELL / 2.0;

        self.ghost_x = tiles
            .iter()
            .position(|&tile| tile == 'r')
            .expect("map must contain a ghost start") as f32
            * CELL
            + CELL / 2.0;

        self.pellets = tiles
            .iter()
            .enumerate()
            .filter(|(_, tile)| **tile == '.')
            .map(|(index, _)| index as f32 * CELL + CELL / 2.0)
            .collect();

        self.power_pellet = tiles
            .iter()
            .position(|&tile| tile == '*')
            .map(|index| index as f32 * CELL + CELL / 2.0);

        self.direction = 0.0;
        self.pacman_facing_right = true;
        self.ghost_facing_right = true;
        self.frightened_for = 0.0;
        self.animation_timer = 0.0;
        self.animation_frame = 0;
        self.game_over = false;
        self.won = false;
    }

    fn check_collision(&mut self) {
        if (self.pacman_x - self.ghost_x).abs() < COLLISION_DISTANCE {
            if self.frightened_for > 0.0 {
                let ghost_start = MAP.chars().position(|tile| tile == 'r').unwrap();
                self.ghost_x = ghost_start as f32 * CELL + CELL / 2.0;
                self.frightened_for = 0.0;
            } else {
                self.game_over = true;
            }
        }
    }

    /// Draw one frame from a horizontal sprite sheet.
    ///
    /// `horizontal_flip` changes facing direction while keeping the sprite
    /// centered. Rotation can be used for other orientations if needed.
    fn draw_sheet_sprite(
        canvas: &mut Canvas,
        image: &Image,
        frame: usize,
        frame_count: usize,
        position: Vec2,
        horizontal_flip: bool,
        rotation: f32,
    ) {
        let frame_width = 1.0 / frame_count as f32;
        let source = Rect::new(frame as f32 * frame_width, 0.0, frame_width, 1.0);
        let x_scale = if horizontal_flip { -0.5 } else { 0.5 };

        canvas.draw(
            image,
            DrawParam::default()
                .src(source)
                .dest(position)
                .offset(Vec2::new(0.5, 0.5))
                .scale(Vec2::new(x_scale, 1.0))
                .rotation(rotation),
        );
    }

    fn draw_single_frame(canvas: &mut Canvas, image: &Image, position: Vec2) {
        canvas.draw(
            image,
            DrawParam::default()
                .dest(position)
                .offset(Vec2::new(0.5, 0.5)),
        );
    }
}

impl EventHandler for Game {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        let restart_down = ctx.keyboard.is_key_pressed(KeyCode::R);
        if restart_down && !self.restart_was_down {
            self.reset();
        }
        self.restart_was_down = restart_down;

        if self.game_over {
            return Ok(());
        }

        let dt = ctx.time.delta().as_secs_f32();

        // Pressing an arrow changes direction. Releasing it does not stop Pac-Man.
        if ctx.keyboard.is_key_pressed(KeyCode::Left) {
            self.direction = -1.0;
            self.pacman_facing_right = false;
        } else if ctx.keyboard.is_key_pressed(KeyCode::Right) {
            self.direction = 1.0;
            self.pacman_facing_right = true;
        }

        let old_x = self.pacman_x;
        let hallway_end = (MAP.len() as f32 - 0.5) * CELL;

        self.pacman_x =
            (self.pacman_x + self.direction * PACMAN_SPEED * dt).clamp(CELL / 2.0, hallway_end);

        if (self.pacman_x - old_x).abs() > 0.0 {
            self.animation_timer += dt;
            if self.animation_timer >= FRAME_DURATION {
                self.animation_timer -= FRAME_DURATION;
                self.animation_frame = 1 - self.animation_frame;
            }
        }

        self.pellets
            .retain(|&pellet_x| (pellet_x - self.pacman_x).abs() > COLLECT_DISTANCE);

        if self
            .power_pellet
            .is_some_and(|power_x| (power_x - self.pacman_x).abs() <= COLLECT_DISTANCE)
        {
            self.power_pellet = None;
            self.frightened_for = POWER_DURATION;
        }

        self.frightened_for = (self.frightened_for - dt).max(0.0);

        if self.frightened_for > 0.0 {
            // Move away from Pac-Man while frightened.
            if self.ghost_x < self.pacman_x {
                self.ghost_facing_right = false;
                self.ghost_x -= GHOST_SPEED * dt;
            } else {
                self.ghost_facing_right = true;
                self.ghost_x += GHOST_SPEED * dt;
            }
        } else if self.ghost_x < self.pacman_x {
            self.ghost_facing_right = true;
            self.ghost_x += GHOST_SPEED * dt;
        } else if self.ghost_x > self.pacman_x {
            self.ghost_facing_right = false;
            self.ghost_x -= GHOST_SPEED * dt;
        }

        self.ghost_x = self.ghost_x.clamp(CELL / 2.0, hallway_end);

        self.check_collision();

        self.won = self.pellets.is_empty() && self.power_pellet.is_none();
        if self.won {
            self.game_over = true;
        }

        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = Canvas::from_frame(ctx, Color::from_rgb(15, 15, 28));
        let hallway_width = MAP.len() as f32 * CELL;

        let hallway = graphics::Mesh::new_line(
            ctx,
            &[
                Vec2::new(0.0, HALL_Y + 16.0),
                Vec2::new(hallway_width, HALL_Y + 16.0),
            ],
            4.0,
            Color::from_rgb(75, 75, 105),
        )?;
        canvas.draw(&hallway, DrawParam::default());

        for &pellet_x in &self.pellets {
            Self::draw_single_frame(
                &mut canvas,
                &self.pellet_image,
                Vec2::new(pellet_x, HALL_Y),
            );
        }

        if let Some(power_x) = self.power_pellet {
            Self::draw_single_frame(
                &mut canvas,
                &self.power_pellet_image,
                Vec2::new(power_x, HALL_Y),
            );
        }

        let ghost_image = if self.frightened_for > 0.0 {
            &self.ghost_scared_image
        } else {
            &self.ghost_red_image
        };

        Self::draw_sheet_sprite(
            &mut canvas,
            ghost_image,
            self.animation_frame,
            2,
            Vec2::new(self.ghost_x, HALL_Y),
            !self.ghost_facing_right,
            0.0,
        );

        Self::draw_sheet_sprite(
            &mut canvas,
            &self.pacman_image,
            self.animation_frame,
            2,
            Vec2::new(self.pacman_x, HALL_Y),
            !self.pacman_facing_right,
            0.0,
        );

        let message = if self.won {
            "You win! Press R to restart"
        } else if self.game_over {
            "Caught! Press R to restart"
        } else {
            "Left / Right: move    R: restart"
        };

        canvas.draw(
            &Text::new(message),
            DrawParam::default().dest(Vec2::new(12.0, 24.0)),
        );

        canvas.finish(ctx)
    }
}

fn main() -> GameResult {
    let width = MAP.len() as f32 * CELL;

    // Resolve ../assets relative to the directory cargo run is launched from.
    let assets_dir = std::env::current_dir()?
        .join("../assets")
        .canonicalize()?;

    let (mut ctx, event_loop) = ContextBuilder::new("hallway_pacman", "example")
        .add_resource_path(assets_dir)
        .window_setup(ggez::conf::WindowSetup::default().title("1-D Pac-Man"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(width, WINDOW_H)
                .resizable(false),
        )
        .build()?;

    let game = Game::new(&mut ctx)?;
    event::run(ctx, event_loop, game)
}
