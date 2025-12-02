pub fn create_plan(query: &str) -> bool {
    !query.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_plan() {
        assert!(create_plan("MATCH n"));
    }
}
