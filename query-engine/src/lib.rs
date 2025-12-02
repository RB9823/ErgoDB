pub fn query_engine_init() -> &'static str {
    "query-engine initialized"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_query_engine_init() {
        assert_eq!(query_engine_init(), "query-engine initialized");
    }
}
