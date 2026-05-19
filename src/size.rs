pub fn parse_size(input: &str) -> Result<u64, String> {
    let normalized: String = input
        .trim()
        .chars()
        .filter(|character| !character.is_whitespace() && *character != '_')
        .collect::<String>()
        .to_ascii_lowercase();

    if normalized.is_empty() {
        return Err("size cannot be empty".to_string());
    }

    let split_at = normalized
        .find(|character: char| !(character.is_ascii_digit() || character == '.'))
        .unwrap_or(normalized.len());
    let (number, unit) = normalized.split_at(split_at);

    if number.is_empty() {
        return Err(format!("invalid size: {input}"));
    }

    let value: f64 = number
        .parse()
        .map_err(|_| format!("invalid size number: {number}"))?;

    if !value.is_finite() || value < 0.0 {
        return Err(format!("invalid size number: {number}"));
    }

    let multiplier = match unit {
        "" | "b" | "byte" | "bytes" => 1.0,
        "k" | "kb" | "kib" => 1024.0,
        "m" | "mb" | "mib" => 1024.0 * 1024.0,
        "g" | "gb" | "gib" => 1024.0 * 1024.0 * 1024.0,
        "t" | "tb" | "tib" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
        _ => return Err(format!("unknown size unit: {unit}")),
    };

    let bytes = (value * multiplier).ceil();

    if bytes > u64::MAX as f64 {
        return Err(format!("size is too large: {input}"));
    }

    Ok(bytes as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_size_units() {
        assert_eq!(parse_size("10mb"), Ok(10 * 1024 * 1024));
        assert_eq!(parse_size("500 kb"), Ok(500 * 1024));
        assert_eq!(parse_size("1.5mb"), Ok(1_572_864));
        assert_eq!(parse_size("42"), Ok(42));
    }

    #[test]
    fn rejects_invalid_sizes() {
        assert!(parse_size("").is_err());
        assert!(parse_size("mb").is_err());
        assert!(parse_size("10xb").is_err());
    }
}
