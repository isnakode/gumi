use crate::interner::IdentId;

pub enum Node {
    VarDecl {
        name: usize,
        value: usize,
    },
    VarReassign {
        name: usize,
        value: usize,
    },
    ExprStmt {
        name: usize,
        value: usize,
    },
    FuncDecl {
        name: usize, // ident id
        params: Vec<usize>,
        block: usize,
        return_type: usize, // ident id
    },
    Block {
        statements: Vec<usize>,
    },
    Param {
        name: usize,
        typename: usize,
    },
    Ident {
        ident_id: IdentId,
    },
}
