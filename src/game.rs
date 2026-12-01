//! The playable demo of the home page: a tiny 2D ZOOMORA, three lanes, trains to dodge,
//! barriers to jump, bars to slide under and coins to grab. Pure logic, the same on
//! the server (tests) and in the browser (drawn on a canvas by `client::runner`).

/// How far ahead things appear, in metres.
pub const HORIZON: f32 = 90.0;
const GRAVITY: f32 = 46.0;
const JUMP_SPEED: f32 = 14.5;
const SLIDE_TIME: f32 = 0.72;
const START_SPEED: f32 = 15.0;
const MAX_SPEED: f32 = 32.0;
/// The depth of the player, in metres.
const BODY: f32 = 0.7;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Low: jump over it.
    Barrier,
    /// High: slide under it.
    Bar,
    /// Fills its lane: change lane.
    Train,
    Coin,
}

impl Kind {
    /// The length of the thing along the track.
    pub fn length(self) -> f32 {
        match self {
            Kind::Train => 9.0,
            Kind::Coin => 0.6,
            _ => 0.8,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Thing {
    /// -1, 0 or 1.
    pub lane: i32,
    /// Distance ahead of the player (front of the thing), in metres.
    pub z: f32,
    pub kind: Kind,
    pub taken: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Left,
    Right,
    Jump,
    Slide,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Ready,
    Running,
    Over,
}

/// What happened during a step, for the effects.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    Coin { lane: i32 },
    Crash,
    World(usize),
}

pub struct Game {
    pub state: State,
    /// The lane the player is heading to.
    pub lane: i32,
    /// The drawn lane, sliding towards `lane`.
    pub x: f32,
    /// Height of the jump, in metres.
    pub y: f32,
    vy: f32,
    /// Time left sliding, in seconds.
    pub slide: f32,
    pub speed: f32,
    pub distance: f32,
    pub coins: u32,
    pub things: Vec<Thing>,
    /// Seconds since the start, for the animations.
    pub time: f32,
    /// The world the track is in (one every 350 m).
    pub world: usize,
    next_row: f32,
    rng: u64,
}

impl Game {
    pub fn new(seed: u64) -> Game {
        Game {
            state: State::Ready,
            lane: 0,
            x: 0.0,
            y: 0.0,
            vy: 0.0,
            slide: 0.0,
            speed: START_SPEED,
            distance: 0.0,
            coins: 0,
            things: Vec::new(),
            time: 0.0,
            world: 0,
            next_row: 30.0,
            rng: seed | 1,
        }
    }

    /// A new run.
    pub fn start(&mut self) {
        let seed = self.rng;
        *self = Game::new(seed);
        self.state = State::Running;
    }

    pub fn score(&self) -> u32 {
        self.distance as u32 + self.coins * 10
    }

    pub fn jumping(&self) -> bool {
        self.y > 0.01
    }

    pub fn input(&mut self, action: Action) {
        if self.state != State::Running {
            return;
        }
        match action {
            Action::Left => self.lane = (self.lane - 1).max(-1),
            Action::Right => self.lane = (self.lane + 1).min(1),
            Action::Jump => {
                if !self.jumping() {
                    self.vy = JUMP_SPEED;
                    self.slide = 0.0;
                }
            }
            Action::Slide => {
                // Sliding in the air brings the hero down at once.
                self.vy = self.vy.min(-JUMP_SPEED);
                self.slide = SLIDE_TIME;
            }
        }
    }

    fn random(&mut self) -> u32 {
        // xorshift64
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        (x >> 32) as u32
    }

    fn chance(&mut self, percent: u32) -> bool {
        self.random() % 100 < percent
    }

    /// A row of obstacles at `z`, always with a way through.
    fn spawn_row(&mut self, z: f32) {
        let free = (self.random() % 3) as i32 - 1;
        for lane in -1..=1 {
            if lane == free {
                // Coins on the safe lane.
                if self.chance(70) {
                    for i in 0..5 {
                        self.things.push(Thing {
                            lane,
                            z: z + i as f32 * 2.2,
                            kind: Kind::Coin,
                            taken: false,
                        });
                    }
                }
                continue;
            }
            let roll = self.random() % 100;
            let kind = match roll {
                0..=29 => Kind::Train,
                30..=54 => Kind::Barrier,
                55..=79 => Kind::Bar,
                _ => continue,
            };
            self.things.push(Thing {
                lane,
                z,
                kind,
                taken: false,
            });
            if kind == Kind::Barrier && self.chance(50) {
                // A coin above the barrier, for a jump.
                self.things.push(Thing {
                    lane,
                    z,
                    kind: Kind::Coin,
                    taken: false,
                });
            }
        }
    }

    /// Advances the game by `dt` seconds.
    pub fn step(&mut self, dt: f32) -> Vec<Event> {
        let mut events = Vec::new();
        let dt = dt.clamp(0.0, 0.05);
        self.time += dt;
        // The lane change eases in, even when the run is over.
        let target = self.lane as f32;
        self.x += (target - self.x) * (1.0 - (-dt * 18.0).exp());
        if self.state != State::Running {
            return events;
        }
        self.speed = (self.speed + dt * 0.35).min(MAX_SPEED);
        let moved = self.speed * dt;
        self.distance += moved;
        let world = (self.distance / 350.0) as usize;
        if world != self.world {
            self.world = world;
            events.push(Event::World(world));
        }

        // Jump and slide.
        if self.jumping() || self.vy > 0.0 {
            self.vy -= GRAVITY * dt;
            self.y = (self.y + self.vy * dt).max(0.0);
            if self.y == 0.0 {
                self.vy = 0.0;
            }
        }
        self.slide = (self.slide - dt).max(0.0);

        // The track comes closer.
        for thing in &mut self.things {
            thing.z -= moved;
        }
        self.next_row -= moved;
        while self.next_row < HORIZON {
            let z = self.next_row;
            self.spawn_row(z);
            let gap = 30.0 - (self.speed - START_SPEED) * 0.45;
            self.next_row += gap.max(19.0);
        }

        // Collisions, in the lane the hero is mostly in.
        let lane = self.x.round() as i32;
        let (y, sliding) = (self.y, self.slide > 0.0);
        let mut crashed = false;
        for thing in &mut self.things {
            if thing.taken || thing.lane != lane {
                continue;
            }
            let near = thing.z < BODY && thing.z + thing.kind.length() > -BODY;
            if !near {
                continue;
            }
            match thing.kind {
                Kind::Coin => {
                    if y < 3.2 {
                        thing.taken = true;
                        events.push(Event::Coin { lane });
                    }
                }
                Kind::Barrier => crashed |= y < 1.1,
                Kind::Bar => crashed |= !sliding,
                Kind::Train => crashed |= y < 3.4,
            }
        }
        for _ in events.iter().filter(|e| matches!(e, Event::Coin { .. })) {
            self.coins += 1;
        }
        if crashed {
            self.state = State::Over;
            events.push(Event::Crash);
        }
        self.things
            .retain(|t| t.z + t.kind.length() > -4.0 && !(t.taken && t.kind == Kind::Coin));
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_starts_moves_and_ends() {
        let mut game = Game::new(42);
        assert_eq!(game.state, State::Ready);
        game.step(0.016);
        assert_eq!(game.distance, 0.0, "nothing moves before the start");
        game.start();
        let mut crashed = false;
        for _ in 0..60 * 60 {
            if game.step(1.0 / 60.0).contains(&Event::Crash) {
                crashed = true;
                break;
            }
        }
        assert!(crashed, "standing still ends in a crash");
        assert_eq!(game.state, State::Over);
        assert!(game.distance > 20.0);
    }

    #[test]
    fn every_row_leaves_a_lane_free() {
        let mut game = Game::new(7);
        game.start();
        for _ in 0..200 {
            game.things.clear();
            game.spawn_row(50.0);
            let blocked: Vec<i32> = game
                .things
                .iter()
                .filter(|t| t.kind != Kind::Coin)
                .map(|t| t.lane)
                .collect();
            assert!(blocked.len() <= 2);
        }
    }

    #[test]
    fn jumping_clears_a_barrier_and_sliding_a_bar() {
        for (kind, action) in [(Kind::Barrier, Action::Jump), (Kind::Bar, Action::Slide)] {
            let mut game = Game::new(3);
            game.start();
            game.next_row = 1e9;
            game.things = vec![Thing {
                lane: 0,
                z: 4.0,
                kind,
                taken: false,
            }];
            game.input(action);
            for _ in 0..30 {
                game.step(1.0 / 60.0);
            }
            assert_eq!(game.state, State::Running, "{kind:?}");
        }
    }

    #[test]
    fn lanes_stay_on_the_track() {
        let mut game = Game::new(1);
        game.start();
        for _ in 0..5 {
            game.input(Action::Left);
        }
        assert_eq!(game.lane, -1);
        for _ in 0..5 {
            game.input(Action::Right);
        }
        assert_eq!(game.lane, 1);
    }
}
