pub struct Node {
    pub id: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_node_creation() {
        let n = Node { id: 1 };
        assert_eq!(n.id, 1);
    }
}
