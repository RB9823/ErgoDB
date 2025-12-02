pub fn storage_init() -> &'static str {
    "storage initialized"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_storage_init() {
        assert_eq!(storage_init(), "storage initialized");
    }
}
