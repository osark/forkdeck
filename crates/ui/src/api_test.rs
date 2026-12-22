//! The bearer header of each request.

use super::*;

#[test]
fn test_headers_carry_the_bearer_token() {
    assert_eq!(
        headers("tok", false),
        [("Authorization", "Bearer tok".to_string())]
    );
    assert_eq!(
        headers("tok", true),
        [
            ("Authorization", "Bearer tok".to_string()),
            ("Content-Type", "application/json".to_string()),
        ]
    );
}
