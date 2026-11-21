use crate::board::{Board, Dir, Tile};
use macroquad::rand::{gen_range, ChooseRandom};

#[derive(Clone, Copy, PartialEq)]
pub enum Upgrade {
    Undo,
    Bomb,
    LuckySpawns,
    ExtraMoves,
    Wildcard,
    BiggerBoard,
}

impl Upgrade {
    pub fn name(self) -> &'static str {
        match self {
            Upgrade::Undo => "Undo",
            Upgrade::Bomb => "Bombs",
            Upgrade::LuckySpawns => "Lucky Spawns",
            Upgrade::ExtraMoves => "Extra Moves",
            Upgrade::Wildcard => "Wildcard",
            Upgrade::BiggerBoard => "Bigger Board",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Upgrade::Undo => "+1 undo on every floor",
            Upgrade::Bomb => "+2 bombs that destroy any tile",
            Upgrade::LuckySpawns => "More 4s spawn, and sometimes an 8",
            Upgrade::ExtraMoves => "+15 moves on every floor",
            Upgrade::Wildcard => "A wild tile appears on every floor",
            Upgrade::BiggerBoard => "RARE: the board grows by one",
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
    pub bomb_mode: bool,

    pub undos_per_floor: u32,
    pub undos_left: u32,
    pub bombs: u32,
    pub luck: u32,
    pub extra_moves: u32,
    pub wilds: u32,

    last: Option<(Board, u32, u32)>,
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
            bomb_mode: false,
            undos_per_floor: 0,
            undos_left: 0,
            bombs: 0,
            luck: 0,
            extra_moves: 0,
            wilds: 0,
            last: None,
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
        self.undos_left = self.undos_per_floor;
        self.last = None;
        for _ in 0..self.wilds {
            self.board.place_random(Tile::Wild);
        }
        self.state = State::Playing;
    }

    fn move_budget(&self) -> u32 {
        self.goal / 3 + 50 + self.extra_moves
    }

    fn stone_every(&self) -> u32 {
        if self.floor >= 4 {
            7
        } else {
            10
        }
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
        let before = (self.board.clone(), self.moves_left, self.score);
        let Some(result) = self.board.slide(dir) else {
            return;
        };
        self.last = Some(before);
        self.score += result.points;
        self.board.hit_stones(&result.merged_at);
        self.moves_left -= 1;
        self.spawn_tile();

        let moves_used = self.move_budget() - self.moves_left;
        if self.floor >= 2 && moves_used.is_multiple_of(self.stone_every()) {
            self.board.place_random(Tile::Stone(2));
        }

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
        let mut pool = vec![
            Upgrade::Undo,
            Upgrade::Bomb,
            Upgrade::LuckySpawns,
            Upgrade::ExtraMoves,
            Upgrade::Wildcard,
        ];
        if self.board.size < 5 && gen_range(0, 4) == 0 {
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
            Upgrade::Undo => self.undos_per_floor += 1,
            Upgrade::Bomb => self.bombs += 2,
            Upgrade::LuckySpawns => self.luck += 1,
            Upgrade::ExtraMoves => self.extra_moves += 15,
            Upgrade::Wildcard => self.wilds += 1,
            Upgrade::BiggerBoard => self.board.grow(),
        }
        self.start_floor(self.floor + 1);
    }

    pub fn can_undo(&self) -> bool {
        self.undos_left > 0 && self.last.is_some()
    }

    pub fn undo(&mut self) {
        if !self.can_undo() || matches!(self.state, State::Choosing(_)) {
            return;
        }
        let (board, moves_left, score) = self.last.take().unwrap();
        self.board = board;
        self.moves_left = moves_left;
        self.score = score;
        self.undos_left -= 1;
        self.state = State::Playing;
    }

    pub fn can_bomb(&self) -> bool {
        self.bombs > 0 && self.moves_left > 0 && !matches!(self.state, State::Choosing(_))
    }

    pub fn use_bomb(&mut self, r: usize, c: usize) {
        if !self.can_bomb() || self.board.cells[r][c] == Tile::Empty {
            return;
        }
        self.board.cells[r][c] = Tile::Empty;
        self.bombs -= 1;
        self.bomb_mode = false;
        self.last = None;
        self.state = State::Playing;
    }
}
