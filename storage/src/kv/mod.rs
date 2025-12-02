pub fn put(key: &str, value: &str) -> bool {
    key.len() > 0 && value.len() > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kv_put() {
        assert!(put("a", "b"));
    }
}
