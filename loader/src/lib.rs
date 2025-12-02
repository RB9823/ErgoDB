pub fn loader_init() -> &'static str {
    "loader initialized"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_loader_init() {
        assert_eq!(loader_init(), "loader initialized");
    }
}
