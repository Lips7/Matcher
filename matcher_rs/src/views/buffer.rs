pub(super) const CACHE_BYTES: usize = 32 * 1024;

/// A stage reads the previous output while writing the next. Two slots
/// let a chain reuse both allocations, regardless of the stage count.
#[derive(Default)]
pub(crate) struct TextBuffer {
    pub(super) primary: String,
    pub(super) spare: String,
}

impl TextBuffer {
    pub(crate) fn take(&mut self, capacity: usize) -> String {
        if capacity > CACHE_BYTES {
            return String::with_capacity(capacity);
        }
        let mut text = std::mem::take(if self.primary.capacity() != 0 {
            &mut self.primary
        } else {
            &mut self.spare
        });
        text.reserve(capacity);
        text
    }

    pub(super) fn lowercase(&mut self, input: &str) -> String {
        if input.len() > CACHE_BYTES || (self.primary.capacity() == 0 && self.spare.capacity() == 0)
        {
            return input.to_ascii_lowercase();
        }
        let mut output = self.take(input.len());
        output.push_str(input);
        output.make_ascii_lowercase();
        output
    }

    pub(crate) fn recycle(&mut self, text: std::borrow::Cow<'_, str>) {
        let dest = if self.primary.capacity() != 0 {
            &mut self.spare
        } else {
            &mut self.primary
        };
        if let std::borrow::Cow::Owned(mut text) = text
            && text.capacity() > dest.capacity()
            && text.capacity() <= CACHE_BYTES
        {
            text.clear();
            *dest = text;
        }
    }
}
