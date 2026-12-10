//! ISRC and UPC/EAN codes.

/// Normalises an ISRC (upper case, separators removed) and checks its structure:
/// country (2 letters), registrant (3 alphanumerics), year (2 digits), designation (5 digits).
pub fn normalize_isrc(input: &str) -> Result<String, String> {
    let code: String = input
        .chars()
        .filter(|c| !matches!(c, '-' | ' ' | '.'))
        .collect::<String>()
        .to_ascii_uppercase();
    if code.len() != 12 || !code.is_ascii() {
        return Err(format!(
            "ISRC must have 12 characters, got {}",
            code.chars().count()
        ));
    }
    let b = code.as_bytes();
    if !b[0..2].iter().all(u8::is_ascii_uppercase) {
        return Err("ISRC must start with a two-letter country code".into());
    }
    if !b[2..5].iter().all(u8::is_ascii_alphanumeric) {
        return Err("ISRC registrant code (characters 3 to 5) must be letters or digits".into());
    }
    if !b[5..12].iter().all(u8::is_ascii_digit) {
        return Err("ISRC year and designation (characters 6 to 12) must be digits".into());
    }
    Ok(code)
}

/// Normalises a UPC-A (12 digits) or EAN-13 (13 digits) to 13 digits and verifies the check digit.
pub fn normalize_upc_ean(input: &str) -> Result<String, String> {
    let digits: String = input.chars().filter(|c| !matches!(c, '-' | ' ')).collect();
    if !digits.chars().all(|c| c.is_ascii_digit()) {
        return Err("UPC/EAN may only contain digits".into());
    }
    let code = match digits.len() {
        12 => format!("0{digits}"),
        13 => digits,
        n => {
            return Err(format!(
                "UPC/EAN must have 12 (UPC-A) or 13 (EAN-13) digits, got {n}"
            ));
        }
    };
    let d: Vec<u32> = code.bytes().map(|b| (b - b'0') as u32).collect();
    let sum: u32 = d[..12]
        .iter()
        .enumerate()
        .map(|(i, v)| if i % 2 == 0 { *v } else { v * 3 })
        .sum();
    let check = (10 - sum % 10) % 10;
    if check != d[12] {
        return Err(format!("UPC/EAN check digit should be {check}"));
    }
    Ok(code)
}

/// Next ISRC in sequence: designation code plus one, keeping the prefix.
pub fn increment_isrc(isrc: &str, by: u32) -> Option<String> {
    let code = normalize_isrc(isrc).ok()?;
    let n: u32 = code[7..].parse().ok()?;
    let next = n.checked_add(by).filter(|v| *v <= 99_999)?;
    Some(format!("{}{next:05}", &code[..7]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isrc() {
        assert_eq!(normalize_isrc("gb-xyz-26-00001").unwrap(), "GBXYZ2600001");
        assert!(normalize_isrc("GBXYZ260000").is_err());
        assert!(normalize_isrc("1BXYZ2600001").is_err());
        assert!(normalize_isrc("GBXYZ26A0001").is_err());
        assert_eq!(increment_isrc("GBXYZ2600009", 1).unwrap(), "GBXYZ2600010");
        assert!(increment_isrc("GBXYZ2699999", 1).is_none());
    }

    #[test]
    fn upc_ean() {
        assert_eq!(normalize_upc_ean("4006381333931").unwrap(), "4006381333931");
        assert_eq!(normalize_upc_ean("012345678905").unwrap(), "0012345678905");
        assert!(normalize_upc_ean("4006381333932").is_err());
        assert!(normalize_upc_ean("40063813339").is_err());
    }
}
