pub fn build_index() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_index() {
        assert!(build_index());
    }
}
