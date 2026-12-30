use crate::action::Action;
use crate::state::State;

use serde::{Deserialize, Serialize};

use std::{
    collections::HashMap,
    fs::File,
    io::{BufReader, BufWriter},
};

const MIN_LEARNING_RATE: f64 = 0.005;
const LEARNING_RATE_DECAY: f64 = 0.6;

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct QValue {
    pub value: f64,
    pub visits: u32,
}

impl QValue {
    pub fn update(&mut self, target: f64) {
        self.visits = self.visits.saturating_add(1);
        let learning_rate = f64::from(self.visits)
            .powf(-LEARNING_RATE_DECAY)
            .max(MIN_LEARNING_RATE);
        self.value += learning_rate * (target - self.value);
    }
}

pub type QRow = HashMap<Action, QValue>;
pub type QTable = HashMap<State, QRow>;

pub trait GetRow {
    fn row(&mut self, s: State) -> &mut QRow;
}

pub trait GetBest {
    fn best(&self) -> Action;
}

pub trait Savable {
    fn save(&mut self, path: &String) -> Result<(), Box<dyn std::error::Error>>;
}

pub trait Loadable {
    type Item;
    fn load(path: &String) -> Result<Self::Item, Box<dyn std::error::Error>>;
}

impl GetRow for QTable {
    fn row(&mut self, s: State) -> &mut QRow {
        self.entry(s).or_insert(HashMap::from([
            (Action::Up, QValue::default()),
            (Action::Down, QValue::default()),
            (Action::Left, QValue::default()),
            (Action::Right, QValue::default()),
        ]))
    }
}

impl GetBest for QRow {
    fn best(&self) -> Action {
        *self
            .iter()
            .max_by(|&(_, q1), &(_, q2)| q1.value.total_cmp(&q2.value))
            .unwrap()
            .0
    }
}

impl Savable for QTable {
    fn save(&mut self, path: &String) -> Result<(), Box<dyn std::error::Error>> {
        let file = BufWriter::new(File::create(path)?);
        serde_yaml::to_writer(file, self)?;
        Ok(())
    }
}

impl Loadable for QTable {
    type Item = Self;
    fn load(path: &String) -> Result<Self, Box<dyn std::error::Error>> {
        let file = BufReader::new(File::open(path)?);
        let data = serde_yaml::from_reader(file)?;
        Ok(data)
    }
}

pub fn q(q_table: &mut QTable, s: State, a: Action) -> &mut QValue {
    q_table.row(s).get_mut(&a).unwrap()
}
