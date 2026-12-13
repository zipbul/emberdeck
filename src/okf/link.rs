#[cfg(test)]
mod tests;

// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
pub(crate) fn destination(from: &str, to: &str) -> String {
    if from == to {
        return String::new();
    }
    let directory: Vec<&str> = from.split('/').collect();
    let directory = directory
        .split_last()
        .map_or(&[][..], |(_, folders)| folders);
    let target: Vec<&str> = to.split('/').collect();
    let Some((name, folders)) = target.split_last() else {
        return to.to_owned();
    };
    let common = directory
        .iter()
        .zip(folders)
        .take_while(|(left, right)| left == right)
        .count();
    let mut parts: Vec<String> = directory
        .iter()
        .skip(common)
        .map(|_| "..".to_owned())
        .collect();
    parts.extend(folders.iter().skip(common).map(|folder| encode(folder)));
    parts.push(encode(name));
    parts.join("/")
}

pub(crate) fn encode(segment: &str) -> String {
    segment
        .chars()
        .map(|character| {
            if !character.is_ascii()
                || matches!(character, 'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '.' | '_' | '~')
            {
                character.to_string()
            } else {
                format!("%{:02X}", u32::from(character))
            }
        })
        .collect()
}

// @ed(6d862cd7-9bfc-40a0-afd5-bf8b1c16df61)
pub(crate) fn resolve(from: &str, destination: &str) -> Option<String> {
    let path = destination.split(['#', '?']).next().unwrap_or_default();
    if path.is_empty() {
        return Some(from.to_owned());
    }
    if path.starts_with("//") || has_scheme(path) {
        return None;
    }
    let (base, relative) = match path.strip_prefix('/') {
        Some(absolute) => ("", absolute),
        None => (
            from.rsplit_once('/').map_or("", |(directory, _)| directory),
            path,
        ),
    };
    let mut parts: Vec<String> = base
        .split('/')
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect();
    let mut segments = relative.split('/').peekable();
    while let Some(segment) = segments.next() {
        let part = decode(segment)?;
        let directory = match part.as_str() {
            "." => true,
            ".." => {
                parts.pop()?;
                true
            }
            _ => {
                parts.push(part);
                false
            }
        };
        if directory && segments.peek().is_none() {
            parts.push(String::new());
        }
    }
    Some(parts.join("/"))
}

fn has_scheme(path: &str) -> bool {
    path.split_once(':').is_some_and(|(scheme, _)| {
        let mut characters = scheme.chars();
        characters
            .next()
            .is_some_and(|first| first.is_ascii_alphabetic())
            && characters
                .all(|next| next.is_ascii_alphanumeric() || matches!(next, '+' | '-' | '.'))
    })
}

pub(crate) fn decode(segment: &str) -> Option<String> {
    String::from_utf8(decoded(segment))
        .ok()
        .filter(|part| !part.contains(['/', '\0']))
}

pub(crate) fn key(text: &str) -> String {
    String::from_utf8_lossy(&decoded(text)).into_owned()
}

fn decoded(segment: &str) -> Vec<u8> {
    let mut pieces = segment.split('%');
    let mut bytes = pieces.next().unwrap_or_default().as_bytes().to_vec();
    for piece in pieces {
        let byte = piece
            .get(..2)
            .filter(|hex| hex.bytes().all(|digit| digit.is_ascii_hexdigit()))
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        if let Some(byte) = byte {
            bytes.push(byte);
            bytes.extend_from_slice(piece.get(2..).unwrap_or_default().as_bytes());
        } else {
            bytes.push(b'%');
            bytes.extend_from_slice(piece.as_bytes());
        }
    }
    bytes
}
