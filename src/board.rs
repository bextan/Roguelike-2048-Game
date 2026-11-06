use macroquad::rand::gen_range;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tile {
    Empty,
    Num(u32),
}

impl Tile {
    pub fn value(self) -> u32 {
        match self {
            Tile::Num(v) => v,
            _ => 0,
        }
    }
}

#[derive(Clone)]
pub struct Board {
    pub size: usize,
    pub cells: Vec<Vec<Tile>>,
}

impl Board {
    pub fn new(size: usize) -> Self {
        Board {
            size,
            cells: vec![vec![Tile::Empty; size]; size],
        }
    }

    pub fn empty_cells(&self) -> Vec<(usize, usize)> {
        let mut list = Vec::new();
        for r in 0..self.size {
            for c in 0..self.size {
                if self.cells[r][c] == Tile::Empty {
                    list.push((r, c));
                }
            }
        }
        list
    }

    pub fn place_random(&mut self, tile: Tile) {
        let empty = self.empty_cells();
        if !empty.is_empty() {
            let (r, c) = empty[gen_range(0, empty.len())];
            self.cells[r][c] = tile;
        }
    }
}
