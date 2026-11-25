use crate::interner::{IdentId, Interner, StringId};

pub struct Context<'src> {
    pub code: &'src str,
    pub strings: Interner<StringId>,
    pub idents: Interner<IdentId>,
}

impl<'src> Context<'src> {
    pub fn new(code: &'src str) -> Self {
        Self {
            code,
            strings: Interner::new(),
            idents: Interner::new(),
        }
    }
}
