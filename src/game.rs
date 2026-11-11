use crate::board::{Board, Dir, Tile};
use macroquad::rand::{gen_range, ChooseRandom};

#[derive(Clone, Copy, PartialEq)]
pub enum Upgrade {
    LuckySpawns,
    ExtraMoves,
    BiggerBoard,
}

impl Upgrade {
    pub fn name(self) -> &'static str {
        match self {
            Upgrade::LuckySpawns => "Lucky Spawns",
            Upgrade::ExtraMoves => "Extra Moves",
            Upgrade::BiggerBoard => "Bigger Board",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Upgrade::LuckySpawns => "More 4s spawn, and sometimes an 8",
            Upgrade::ExtraMoves => "+15 moves on every floor",
            Upgrade::BiggerBoard => "The board grows by one",
        }
    }
}

pub enum State {
    Playing,
    Choosing(Vec<Upgrade>),
    GameOver,
}

pub struct Game {
    pub board: Board,
    pub state: State,
    pub floor: u32,
    pub goal: u32,
    pub moves_left: u32,
    pub score: u32,

    pub luck: u32,
    pub extra_moves: u32,
}

impl Game {
    pub fn new() -> Self {
        let mut game = Game {
            board: Board::new(4),
            state: State::Playing,
            floor: 1,
            goal: 0,
            moves_left: 0,
            score: 0,
            luck: 0,
            extra_moves: 0,
        };
        game.spawn_tile();
        game.spawn_tile();
        game.start_floor(1);
        game
    }

    fn start_floor(&mut self, floor: u32) {
        self.floor = floor;
        self.goal = 64 << floor;
        self.moves_left = self.move_budget();
        self.state = State::Playing;
    }

    fn move_budget(&self) -> u32 {
        self.goal / 3 + 40 + self.extra_moves
    }

    fn spawn_tile(&mut self) {
        let roll = gen_range(0.0, 1.0);
        let eight_chance = 0.03 * self.luck as f32;
        let four_chance = 0.1 + 0.15 * self.luck as f32;
        let value = if roll < eight_chance {
            8
        } else if roll < eight_chance + four_chance {
            4
        } else {
            2
        };
        self.board.place_random(Tile::Num(value));
    }

    pub fn do_move(&mut self, dir: Dir) {
        if !matches!(self.state, State::Playing) {
            return;
        }
        let Some(result) = self.board.slide(dir) else {
            return;
        };
        self.score += result.points;
        self.moves_left -= 1;
        self.spawn_tile();

        self.check_floor();
    }

    fn check_floor(&mut self) {
        if self.board.max_tile() >= self.goal {
            self.score += self.moves_left * 10;
            self.state = State::Choosing(self.offer_upgrades());
        } else if self.moves_left == 0 || !self.board.can_move() {
            self.state = State::GameOver;
        }
    }

    fn offer_upgrades(&self) -> Vec<Upgrade> {
        let mut pool = vec![Upgrade::LuckySpawns, Upgrade::ExtraMoves];
        if self.board.size < 5 {
            pool.push(Upgrade::BiggerBoard);
        }
        pool.shuffle();
        pool.truncate(3);
        pool
    }

    pub fn choose(&mut self, index: usize) {
        let State::Choosing(options) = &self.state else {
            return;
        };
        let Some(&upgrade) = options.get(index) else {
            return;
        };
        match upgrade {
            Upgrade::LuckySpawns => self.luck += 1,
            Upgrade::ExtraMoves => self.extra_moves += 15,
            Upgrade::BiggerBoard => self.board.grow(),
        }
        self.start_floor(self.floor + 1);
    }
}
