#[cfg(test)]
impl Starts {
    pub(crate) fn footprint(&self) -> (usize, usize, usize, usize) {
        (self.actions.len(), size_of::<Start>(), self.words.len(), size_of::<Self>())
    }
}
