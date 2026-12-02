use std::collections::{HashMap, hash_map::Entry};

use crate::interner::IdentId;

#[derive(Clone, Copy)]
pub struct DataTypeId(usize);

enum DataType {
    Named(IdentId),
    Pointer(DataTypeId),
}

pub struct TypeInterner {
    map: HashMap<String, DataTypeId>,
    vec: Vec<DataType>,
}

impl TypeInterner {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
            vec: Vec::new(),
        }
    }

    pub fn get_or_save(&mut self, item: String, value: DataType) -> DataTypeId {
        match self.map.entry(item) {
            Entry::Occupied(o) => *o.get(),
            Entry::Vacant(v) => {
                let index = DataTypeId(self.vec.len());
                self.vec.push(value);
                let v = v.insert(index);
                *v
            }
        }
    }

    pub fn save(&mut self, item: String, value: DataType) -> DataTypeId {
        let index = DataTypeId(self.vec.len());
        self.vec.push(value);
        self.map.insert(item, index);
        index
    }

    pub fn get(&self, item: &str) -> DataTypeId {
        self.map[item]
    }

    pub fn resolve(&self, id: DataTypeId) -> &DataType {
        &self.vec[id.0]
    }
}
