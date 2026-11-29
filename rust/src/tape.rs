#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TapeKind {
    Fixed,
    Grow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TapeBoundsError;

#[derive(Debug, Clone)]
pub struct Tape {
    cells: Vec<u8>,
    position: usize,
    kind: TapeKind,
}

impl Tape {
    pub fn new(kind: TapeKind) -> Self {
        let initial_size = match kind {
            TapeKind::Fixed => 30_000,
            TapeKind::Grow => 1_024,
        };
        Self {
            cells: vec![0; initial_size],
            position: 0,
            kind,
        }
    }

    pub fn get(&self) -> u8 {
        self.cells[self.position]
    }

    pub fn set(&mut self, value: u8) {
        self.cells[self.position] = value;
    }

    pub fn add(&mut self, amount: i32) {
        self.set(self.get().wrapping_add(amount as u8)); // например, 255 + 1 = 0
    }

    pub fn move_by(&mut self, amount: i32) -> Result<(), TapeBoundsError> {
        let target = self.position as i64 + i64::from(amount);
        let limit = match self.kind {
            TapeKind::Fixed => 30_000,
            TapeKind::Grow => 1_048_576,
        };
        if target < 0 || target >= limit {
            return Err(TapeBoundsError);
        }

        // при необходимости расширяем длину ленты
        let target = target as usize;
        if target >= self.cells.len() {
            let new_size = (target + 1).next_power_of_two();
            self.cells.resize(new_size, 0);
        }
        self.position = target;
        Ok(())
    }
}
