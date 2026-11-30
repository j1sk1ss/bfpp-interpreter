#[derive(Clone, Copy)]
pub(crate) enum TapeKind {
    Fixed,
    Grow,
}

pub(crate) struct Tape {
    cells: Vec<u8>,
    position: usize,
    limit: usize,
}

impl Tape {
    pub(crate) fn new(kind: TapeKind) -> Self {
        let (initial_size, limit) = match kind {
            TapeKind::Fixed => (30_000, 30_000),
            TapeKind::Grow => (1024, 1024 * 1024),
        };

        Self {
            cells: vec![0; initial_size],
            position: 0,
            limit,
        }
    }

    pub(crate) fn read(&self) -> u8 {
        self.cells[self.position]
    }

    pub(crate) fn write(&mut self, value: u8) {
        self.cells[self.position] = value;
    }

    pub(crate) fn try_move(&mut self, amount: i32) -> bool {
        let position = self.position as i64 + i64::from(amount);
        if position < 0 || position >= self.limit as i64 {
            return false;
        }
        let position = position as usize;
        if position >= self.cells.len() {
            let size = (position + 1).next_power_of_two();
            self.cells.resize(size, 0);
        }
        self.position = position;
        true
    }
}
