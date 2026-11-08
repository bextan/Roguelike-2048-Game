use crate::board::{Board, Dir, Tile};
use macroquad::rand::gen_range;

pub enum State {
    Playing,
    GameOver,
}

pub struct Game {
    pub board: Board,
    pub state: State,
    pub floor: u32,
    pub goal: u32,
    pub moves_left: u32,
    pub score: u32,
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
        self.goal / 3 + 40
    }

    fn spawn_tile(&mut self) {
        let value = if gen_range(0.0, 1.0) < 0.1 { 4 } else { 2 };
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
            self.start_floor(self.floor + 1);
        } else if self.moves_left == 0 || !self.board.can_move() {
            self.state = State::GameOver;
        }
    }
}
