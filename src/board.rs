use macroquad::rand::gen_range;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tile {
    Empty,
    Num(u32),
    Wild,
    Stone(u8),
}

impl Tile {
    pub fn value(self) -> u32 {
        match self {
            Tile::Num(v) => v,
            _ => 0,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone)]
pub struct Board {
    pub size: usize,
    pub cells: Vec<Vec<Tile>>,
}

pub struct MoveResult {
    pub points: u32,
    pub merged_at: Vec<(usize, usize)>,
}

fn merge(a: Tile, b: Tile) -> Option<Tile> {
    match (a, b) {
        (Tile::Num(x), Tile::Num(y)) if x == y => Some(Tile::Num(x * 2)),
        (Tile::Num(x), Tile::Wild) | (Tile::Wild, Tile::Num(x)) => Some(Tile::Num(x * 2)),
        _ => None,
    }
}

pub fn slide_line(line: &[Tile]) -> (Vec<Tile>, Vec<usize>) {
    let mut out = vec![Tile::Empty; line.len()];
    let mut merged = Vec::new();
    let mut pos = 0;
    let mut can_merge = false;

    for (i, &tile) in line.iter().enumerate() {
        match tile {
            Tile::Empty => {}
            Tile::Stone(_) => {
                out[i] = tile;
                pos = i + 1;
                can_merge = false;
            }
            _ => {
                if can_merge {
                    if let Some(m) = merge(out[pos - 1], tile) {
                        out[pos - 1] = m;
                        merged.push(pos - 1);
                        can_merge = false;
                        continue;
                    }
                }
                out[pos] = tile;
                pos += 1;
                can_merge = true;
            }
        }
    }
    (out, merged)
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

    fn lines(&self, dir: Dir) -> Vec<Vec<(usize, usize)>> {
        let n = self.size;
        (0..n)
            .map(|i| {
                (0..n)
                    .map(|j| match dir {
                        Dir::Left => (i, j),
                        Dir::Right => (i, n - 1 - j),
                        Dir::Up => (j, i),
                        Dir::Down => (n - 1 - j, i),
                    })
                    .collect()
            })
            .collect()
    }

    pub fn slide(&mut self, dir: Dir) -> Option<MoveResult> {
        let mut moved = false;
        let mut result = MoveResult {
            points: 0,
            merged_at: Vec::new(),
        };

        for line in self.lines(dir) {
            let tiles: Vec<Tile> = line.iter().map(|&(r, c)| self.cells[r][c]).collect();
            let (new_tiles, merged) = slide_line(&tiles);
            if new_tiles != tiles {
                moved = true;
            }
            for (k, &(r, c)) in line.iter().enumerate() {
                self.cells[r][c] = new_tiles[k];
            }
            for k in merged {
                result.points += new_tiles[k].value();
                result.merged_at.push(line[k]);
            }
        }

        if moved {
            Some(result)
        } else {
            None
        }
    }

    pub fn can_move(&self) -> bool {
        [Dir::Up, Dir::Down, Dir::Left, Dir::Right]
            .iter()
            .any(|&dir| self.clone().slide(dir).is_some())
    }

    pub fn max_tile(&self) -> u32 {
        self.cells
            .iter()
            .flatten()
            .map(|t| t.value())
            .max()
            .unwrap_or(0)
    }

    pub fn hit_stones(&mut self, merged_at: &[(usize, usize)]) {
        let n = self.size as i32;
        for &(r, c) in merged_at {
            for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let (nr, nc) = (r as i32 + dr, c as i32 + dc);
                if nr < 0 || nc < 0 || nr >= n || nc >= n {
                    continue;
                }
                let cell = &mut self.cells[nr as usize][nc as usize];
                if let Tile::Stone(hits) = *cell {
                    *cell = if hits <= 1 {
                        Tile::Empty
                    } else {
                        Tile::Stone(hits - 1)
                    };
                }
            }
        }
    }

    pub fn grow(&mut self) {
        for row in &mut self.cells {
            row.push(Tile::Empty);
        }
        self.size += 1;
        self.cells.push(vec![Tile::Empty; self.size]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Tile::*;

    #[test]
    fn merges_pairs_once() {
        let (out, merged) = slide_line(&[Num(2), Num(2), Num(2), Num(2)]);
        assert_eq!(out, vec![Num(4), Num(4), Empty, Empty]);
        assert_eq!(merged, vec![0, 1]);
    }

    #[test]
    fn slides_over_gaps() {
        let (out, _) = slide_line(&[Empty, Num(4), Empty, Num(4)]);
        assert_eq!(out, vec![Num(8), Empty, Empty, Empty]);
    }

    #[test]
    fn stone_is_a_wall() {
        let (out, _) = slide_line(&[Num(2), Stone(2), Empty, Num(2)]);
        assert_eq!(out, vec![Num(2), Stone(2), Num(2), Empty]);
    }

    #[test]
    fn wild_merges_with_anything() {
        let (out, _) = slide_line(&[Wild, Num(8), Empty, Empty]);
        assert_eq!(out, vec![Num(16), Empty, Empty, Empty]);
    }
}
