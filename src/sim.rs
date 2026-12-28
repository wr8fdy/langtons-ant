//! The ant's world as plain data. Nothing in here knows about rendering.

use std::{collections::HashMap, str::FromStr};

use bevy::math::IVec2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Turn {
    Right,
    Left,
}

/// What the ant does on each cell state: turn `i` applies to state `i`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pattern(Vec<Turn>);

impl Pattern {
    /// Number of states a cell cycles through.
    pub fn states(&self) -> usize {
        self.0.len()
    }
}

impl FromStr for Pattern {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let turns = s
            .chars()
            .map(|c| match c {
                'R' | 'r' => Ok(Turn::Right),
                'L' | 'l' => Ok(Turn::Left),
                _ => Err(format!(
                    "unexpected character {c:?}, only L and R are allowed"
                )),
            })
            .collect::<Result<Vec<_>, _>>()?;

        if turns.len() < 2 {
            return Err("at least 2 turns are required".to_owned());
        }

        Ok(Self(turns))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    fn turned(self, turn: Turn) -> Self {
        use Direction::*;

        match (self, turn) {
            (North, Turn::Right) | (South, Turn::Left) => East,
            (East, Turn::Right) | (West, Turn::Left) => South,
            (South, Turn::Right) | (North, Turn::Left) => West,
            (West, Turn::Right) | (East, Turn::Left) => North,
        }
    }

    fn offset(self) -> IVec2 {
        match self {
            Direction::North => IVec2::Y,
            Direction::East => IVec2::X,
            Direction::South => IVec2::NEG_Y,
            Direction::West => IVec2::NEG_X,
        }
    }
}

/// A cell repainted by [`Simulation::step`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Painted {
    pub pos: IVec2,
    pub state: usize,
}

pub struct Simulation {
    pattern: Pattern,
    /// Visited cells only, anything missing is in state 0.
    cells: HashMap<IVec2, usize>,
    pub ant_pos: IVec2,
    pub ant_dir: Direction,
}

impl Simulation {
    pub fn new(pattern: Pattern) -> Self {
        Self {
            pattern,
            cells: HashMap::new(),
            ant_pos: IVec2::ZERO,
            ant_dir: Direction::North,
        }
    }

    /// Turn according to the current cell, repaint it, then move forward.
    pub fn step(&mut self) -> Painted {
        let pos = self.ant_pos;
        let state = self.cells.entry(pos).or_default();
        let turn = self.pattern.0[*state];
        *state = (*state + 1) % self.pattern.states();
        let state = *state;

        self.ant_dir = self.ant_dir.turned(turn);
        self.ant_pos += self.ant_dir.offset();

        Painted { pos, state }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sim(pattern: &str) -> Simulation {
        Simulation::new(pattern.parse().unwrap())
    }

    #[test]
    fn parses_patterns_in_any_case() {
        let pattern: Pattern = "RlL".parse().unwrap();
        assert_eq!(pattern.0, [Turn::Right, Turn::Left, Turn::Left]);
    }

    #[test]
    fn rejects_bad_patterns() {
        for pattern in ["", "R", "RXL", "R L"] {
            assert!(pattern.parse::<Pattern>().is_err(), "{pattern:?}");
        }
    }

    #[test]
    fn first_steps() {
        let mut sim = sim("RL");
        let path: Vec<_> = (0..5)
            .map(|_| {
                sim.step();
                (sim.ant_pos.x, sim.ant_pos.y)
            })
            .collect();

        // Four right turns come back to the start, which now turns the ant left.
        assert_eq!(path, [(1, 0), (1, -1), (0, -1), (0, 0), (-1, 0)]);
    }

    #[test]
    fn states_cycle_back_to_zero() {
        let mut sim = sim("RRR");
        // Always turning right loops over the same 4 cells.
        let states: Vec<_> = (0..16)
            .map(|_| sim.step())
            .filter(|painted| painted.pos == IVec2::ZERO)
            .map(|painted| painted.state)
            .collect();

        assert_eq!(states, [1, 2, 0, 1]);
    }

    #[test]
    fn classic_ant_builds_a_highway() {
        let mut sim = sim("RL");
        for _ in 0..11_000 {
            sim.step();
        }

        // The highway repeats every 104 steps, shifted diagonally by 2 cells.
        let mut shifts = (0..20).map(|_| {
            let start = sim.ant_pos;
            for _ in 0..104 {
                sim.step();
            }
            sim.ant_pos - start
        });
        let first = shifts.next().unwrap();

        assert_eq!(first.abs(), IVec2::splat(2));
        assert!(shifts.all(|shift| shift == first));
    }
}
