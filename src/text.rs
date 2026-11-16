#[cfg(test)]
mod tests;

pub(crate) fn lines(text: &str) -> Vec<(&str, usize)> {
    let bytes = text.as_bytes();
    let mut lines = Vec::new();
    let mut start = 0usize;
    for (index, byte) in bytes.iter().enumerate() {
        let after = index.saturating_add(1);
        let end = match byte {
            b'\r' if bytes.get(after) == Some(&b'\n') => after.saturating_add(1),
            b'\n' if index.checked_sub(1).and_then(|before| bytes.get(before)) == Some(&b'\r') => {
                continue;
            }
            b'\r' | b'\n' => after,
            _ => continue,
        };
        lines.push((text.get(start..index).unwrap_or_default(), end));
        start = end;
    }
    if start < text.len() {
        lines.push((text.get(start..).unwrap_or_default(), text.len()));
    }
    lines
}

pub(crate) struct Lines {
    first: usize,
    starts: Vec<usize>,
}

impl Lines {
    pub(crate) fn new(text: &str, first: usize) -> Self {
        let terminated = text.ends_with(['\n', '\r']);
        let starts = lines(text)
            .into_iter()
            .map(|(_, end)| end)
            .filter(|&end| terminated || end < text.len())
            .collect();
        Self { first, starts }
    }

    pub(crate) fn line(&self, offset: usize) -> usize {
        self.first
            .saturating_add(self.starts.partition_point(|&start| start <= offset))
    }
}
