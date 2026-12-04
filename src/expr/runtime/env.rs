use std::collections::{HashMap, VecDeque};

use rand::{SeedableRng, rngs::StdRng};

use crate::expr::{runtime::value::Value, ty::symbol::SymbolID};

pub struct SymbolEnv {
    pub symbols: VecDeque<HashMap<SymbolID, Value>>,
}

impl SymbolEnv {
    pub fn new(symbols: HashMap<SymbolID, Value>) -> SymbolEnv {
        SymbolEnv {
            symbols: VecDeque::from([symbols]),
        }
    }

    pub fn get_var(&self, sym: SymbolID) -> Option<&Value> {
        let mut index = self.symbols.len() - 1;
        loop {
            if let Some(hashmap) = self.symbols.get(index) {
                if let Some(val) = hashmap.get(&sym) {
                    break Some(val);
                } else {
                    if index == 0 {
                        break None;
                    }
                    index -= 1;
                }
            } else {
                break None;
            }
        }
    }

    pub fn insert(&mut self, sym: SymbolID, val: Value) -> &mut SymbolEnv {
        if let Some(layer) = self.symbols.get_mut(self.symbols.len() - 1) {
            layer.insert(sym, val);
        } else {
            self.symbols.push_back(HashMap::from([(sym, val)]));
        }
        self
    }

    pub fn push_layer(&mut self) -> &mut SymbolEnv {
        self.symbols.push_back(HashMap::with_capacity(1));
        self
    }

    pub fn pop_layer(&mut self) -> &mut SymbolEnv {
        self.symbols.pop_back();
        self
    }
}

pub struct Env {
    pub symbols: SymbolEnv,
    pub seed: [u8; 32],
    pub rand: StdRng,
}

impl Env {
    pub fn new(symbols: SymbolEnv) -> Env {
        let seed = rand::random();
        let rand = StdRng::from_seed(seed);
        Env {
            symbols,
            seed,
            rand,
        }
    }

    pub fn refresh_random(&mut self) -> &mut Env {
        let seed = rand::random();
        let rand = StdRng::from_seed(seed);
        self.seed = seed;
        self.rand = rand;
        return self;
    }
}
