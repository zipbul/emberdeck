#[cfg(test)]
mod tests;

pub(crate) fn lines(text: &str) -> Vec<(&str, usize)> {
    spans(text.as_bytes())
        .into_iter()
        .map(|(start, end, next)| (text.get(start..end).unwrap_or_default(), next))
        .collect()
}

// @ed(a27e29f2-4573-4e23-b030-1ad618647e45)
pub(crate) fn spans(bytes: &[u8]) -> Vec<(usize, usize, usize)> {
    let mut spans = Vec::new();
    let mut start = 0usize;
    for (index, byte) in bytes.iter().enumerate() {
        let after = index.saturating_add(1);
        let next = match byte {
            b'\r' if bytes.get(after) == Some(&b'\n') => after.saturating_add(1),
            b'\n' if index.checked_sub(1).and_then(|before| bytes.get(before)) == Some(&b'\r') => {
                continue;
            }
            b'\r' | b'\n' => after,
            _ => continue,
        };
        spans.push((start, index, next));
        start = next;
    }
    if start != bytes.len() {
        spans.push((start, bytes.len(), bytes.len()));
    }
    spans
}

// @ed(a27e29f2-4573-4e23-b030-1ad618647e45)
pub(crate) fn line(bytes: &[u8], offset: usize) -> usize {
    spans(bytes)
        .iter()
        .take_while(|(_, _, next)| *next <= offset)
        .count()
        .saturating_add(1)
}

pub(crate) struct Lines {
    first: usize,
    starts: Vec<usize>,
    count: usize,
}

impl Lines {
    pub(crate) fn new(text: &str, first: usize) -> Self {
        let terminated = text.ends_with(['\n', '\r']);
        let lines = lines(text);
        let count = lines.len();
        let starts = lines
            .into_iter()
            .map(|(_, end)| end)
            .filter(|&end| terminated || end < text.len())
            .collect();
        Self {
            first,
            starts,
            count,
        }
    }

    pub(crate) fn start(&self, line: usize) -> Option<usize> {
        match line.checked_sub(self.first)? {
            0 => Some(0),
            after => after
                .checked_sub(1)
                .and_then(|index| self.starts.get(index))
                .copied(),
        }
    }

    pub(crate) fn count(&self) -> usize {
        self.count
    }

    // @ed(a27e29f2-4573-4e23-b030-1ad618647e45)
    pub(crate) fn line(&self, offset: usize) -> usize {
        self.first
            .saturating_add(self.starts.partition_point(|&start| start <= offset))
    }
}

pub(crate) fn quoted<'path>(paths: impl IntoIterator<Item = &'path String>) -> String {
    paths
        .into_iter()
        .map(|path| format!("`{path}`"))
        .collect::<Vec<_>>()
        .join(", ")
}
