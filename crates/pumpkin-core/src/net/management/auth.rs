use subtle::ConstantTimeEq;

#[must_use]
pub fn is_valid_secret(supplied: &str, configured: &str) -> bool {
    if supplied.is_empty() || supplied.len() != configured.len() {
        return false;
    }
    supplied.as_bytes().ct_eq(configured.as_bytes()).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_constant_time_secret() {
        assert!(is_valid_secret("secret123", "secret123"));
        assert!(!is_valid_secret("secret124", "secret123"));
        assert!(!is_valid_secret("short", "secret123"));
        assert!(!is_valid_secret("", "secret123"));
        assert!(!is_valid_secret("", ""));
    }
}
