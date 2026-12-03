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
        name: Option<usize>,
        params: Option<Vec<usize>>,
        block: Option<usize>,
        return_type: Option<usize>,
    },
    Block {
        statements: Vec<usize>,
    },
    Param {
        name: Option<usize>,
        typename: Option<usize>,
    },
    Ident {
        ident_id: IdentId,
    },
}
