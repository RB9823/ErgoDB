pub fn parser_init() -> &'static str {
    "parser initialized"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parser_init() {
        assert_eq!(parser_init(), "parser initialized");
    }
}
