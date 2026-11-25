impl<'src> super::Lexer<'src, '_> {
    pub(super) fn peak(&mut self) -> Option<&'src u8> {
        self.ctx.code.as_bytes().get(self.index)
    }
    pub(super) fn consume(&mut self) -> &'src u8 {
        let index = self.index;
        self.bump();
        self.ctx.code.as_bytes().get(index).expect("valid char")
    }

    pub(super) fn bump(&mut self) {
        self.index += 1;
    }

    pub(super) fn seek_while<F: Fn(&'src u8) -> bool>(&mut self, matcher: F) {
        while let Some(c) = self.peak() {
            if !matcher(c) {
                break;
            }
            self.bump();
        }
    }

    pub(super) fn seek_until<F: Fn(&'src u8) -> bool>(&mut self, matcher: F) -> bool {
        while let Some(c) = self.peak() {
            if matcher(c) {
                return true;
            }
            self.bump();
        }
        false
    }
}
