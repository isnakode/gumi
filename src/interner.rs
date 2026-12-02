use std::collections::{HashMap, hash_map::Entry};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdentId(pub usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StringId(pub usize);

pub struct Interner<Id> {
    map: HashMap<String, Id>,
    vec: Vec<String>,
}

pub trait InternerId: Copy {
    fn from_index(value: usize) -> Self;
    fn to_index(self) -> usize;
}

impl InternerId for StringId {
    fn from_index(value: usize) -> Self {
        Self(value)
    }

    fn to_index(self) -> usize {
        self.0
    }
}

impl InternerId for IdentId {
    fn from_index(value: usize) -> Self {
        Self(value)
    }

    fn to_index(self) -> usize {
        self.0
    }
}

impl<Id: InternerId> Interner<Id> {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
            vec: Vec::new(),
        }
    }

    pub fn get_or_save(&mut self, item: String) -> Id {
        match self.map.entry(item) {
            Entry::Occupied(o) => *o.get(),
            Entry::Vacant(v) => {
                let index = Id::from_index(self.vec.len());
                self.vec.push(v.key().clone());
                let v = v.insert(index);
                *v
            }
        }
    }

    pub fn save(&mut self, item: String) -> Id {
        let index = Id::from_index(self.vec.len());
        self.vec.push(item.clone());
        self.map.insert(item, index);
        index
    }

    pub fn get(&self, item: &str) -> Id {
        self.map[item]
    }

    pub fn resolve(&self, id: Id) -> &str {
        &self.vec[id.to_index()]
    }
}
