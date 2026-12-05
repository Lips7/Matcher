//! Source-coordinate mapping used only by the earliest-match query.

use std::ops::Range;

use crate::process::step::TransformStep;

#[derive(Clone, Copy)]
pub(super) struct TextView<'a> {
    pub(super) text: &'a str,
    // None is the original text. Changed views cover each output byte with
    // either an unchanged source run or a run from a single replacement.
    origins: Option<&'a [OriginRun]>,
}

impl<'a> TextView<'a> {
    pub(super) fn original(text: &'a str) -> Self {
        Self {
            text,
            origins: None,
        }
    }

    pub(super) fn project(self, start: usize, end: usize) -> (usize, usize) {
        let Some(runs) = self.origins else {
            return (start, end);
        };
        let first = &runs[runs.partition_point(|run| run.output.end <= start)];
        let last = &runs[runs.partition_point(|run| run.output.end < end)];
        // Ordered edits never reorder origins, so the extremal runs bound
        // the complete range, including any deleted source gaps.
        (first.start_at(start), last.end_at(end))
    }

    pub(super) fn apply(self, step: &TransformStep) -> Option<MappedText> {
        let mut mapped = None;
        let mut copied_through = 0;
        step.visit_edits(self.text, |start, end, replacement| {
            let mapped = mapped.get_or_insert_with(|| MappedText {
                text: String::with_capacity(self.text.len()),
                origins: Vec::new(),
            });
            self.copy(copied_through..start, mapped);
            if !replacement.is_empty() {
                let output = mapped.text.len();
                mapped.text.push_str(replacement);
                let (start, end) = self.project(start, end);
                mapped.origins.push(OriginRun {
                    output: output..mapped.text.len(),
                    source: start..end,
                    linear: false,
                });
            }
            copied_through = end;
        });
        let mut mapped = mapped?;
        self.copy(copied_through..self.text.len(), &mut mapped);
        Some(mapped)
    }

    fn copy(self, range: Range<usize>, mapped: &mut MappedText) {
        if range.is_empty() {
            return;
        }
        let output_start = mapped.text.len();
        mapped.text.push_str(&self.text[range.clone()]);
        let Some(runs) = self.origins else {
            mapped.origins.push(OriginRun {
                output: output_start..mapped.text.len(),
                source: range,
                linear: true,
            });
            return;
        };
        let first = runs.partition_point(|run| run.output.end <= range.start);
        for run in &runs[first..] {
            if run.output.start >= range.end {
                break;
            }
            let start = range.start.max(run.output.start);
            let end = range.end.min(run.output.end);
            mapped.origins.push(OriginRun {
                output: (output_start + start - range.start)..(output_start + end - range.start),
                source: run.start_at(start)..run.end_at(end),
                linear: run.linear,
            });
        }
    }
}

pub(super) struct MappedText {
    text: String,
    origins: Vec<OriginRun>,
}

impl MappedText {
    pub(super) fn view(&self) -> TextView<'_> {
        TextView {
            text: &self.text,
            origins: Some(&self.origins),
        }
    }
}

struct OriginRun {
    output: Range<usize>,
    source: Range<usize>,
    linear: bool,
}

impl OriginRun {
    fn start_at(&self, output: usize) -> usize {
        if self.linear {
            self.source.start + (output - self.output.start)
        } else {
            self.source.start
        }
    }

    fn end_at(&self, output: usize) -> usize {
        if self.linear {
            self.source.start + (output - self.output.start)
        } else {
            self.source.end
        }
    }
}
