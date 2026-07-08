use serde::{Deserialize, Serialize};

/// Application role. Mirrors `enum Role { ADMIN USER }` in the Node backend's
/// `src/contexts/role/role.gql`. The GraphQL representation (SCREAMING_SNAKE_CASE)
/// matches the serde representation, so the same value crosses the wire and the
/// storage boundary unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "graphql", derive(async_graphql::Enum))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Role {
    Admin,
    User,
}

#[cfg(test)]
mod tests {
    use super::Role;

    #[test]
    fn serializes_to_screaming_snake_case() {
        let json = serde_json::to_string(&Role::Admin).expect("serialize role");
        assert_eq!(json, "\"ADMIN\"");
    }

    #[test]
    fn deserializes_from_wire_value() {
        let role: Role = serde_json::from_str("\"USER\"").expect("deserialize role");
        assert_eq!(role, Role::User);
    }
}
