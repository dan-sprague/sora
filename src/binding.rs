#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct BindingId(usize);

#[derive(Default)]
pub(crate) struct BindingIdGen(usize);

impl BindingIdGen {
    pub(crate) fn fresh(&mut self) -> BindingId {
        let id = BindingId(self.0);
        self.0 += 1;
        id
    }
}
