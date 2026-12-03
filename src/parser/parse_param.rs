use crate::{lexer::token::TokenKind, parser::node::Node};

impl super::Parser<'_, '_> {
    pub(super) fn parse_param(&mut self) -> Option<Vec<usize>> {
        let param_ids = Vec::new();

        if let TokenKind::Ident(ident_id) = self.peak_kind()? {
            let param_name_id = self.add_node(Node::Ident { ident_id });
            self.add_node(Node::Param {
                name: Some(param_name_id),
                typename: None,
            });
            self.bump();
            if TokenKind::Colon==self.peak_kind()? {
                self.bump();
                parse
            }
        }

        Some(param_ids)
    }
}
