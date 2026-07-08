use chrono::{DateTime, Utc};
use garde::Validate;
use serde::{Deserialize, Serialize};

/// User identifier. Wraps the Better-Auth `text('id')` primary key (see the Node
/// backend's `auth.schema.ts`), so it is a non-empty string, **not** a UUID.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Validate)]
#[serde(transparent)]
pub struct UserId(#[garde(length(min = 1))] String);

/// Validated email address. Mirrors `User.email: String!` on the wire; the
/// newtype exists only to enforce the format inside the domain.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Validate)]
#[serde(transparent)]
pub struct Email(#[garde(email)] String);

/// Display name. Mirrors `User.name: String!`; non-empty and length-bounded to
/// match the `text` column it is stored in.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Validate)]
#[serde(transparent)]
pub struct UserName(#[garde(length(min = 1, max = 255))] String);

macro_rules! string_newtype {
    ($ty:ident) => {
        impl $ty {
            /// Construct after validation. Returns the collected garde report on
            /// any rule violation instead of panicking.
            pub fn parse(value: impl Into<String>) -> Result<Self, garde::Report> {
                let inner = Self(value.into());
                inner.validate()?;
                Ok(inner)
            }

            /// Borrow the underlying string.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl std::fmt::Display for $ty {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

string_newtype!(UserId);
string_newtype!(Email);
string_newtype!(UserName);

/// Domain user aggregate. Field set mirrors `type User` in the Node backend's
/// `user.gql` (id, email, name, emailVerified, image, biography, createdAt).
/// Validation is nested (`dive`) into the newtypes; `image` is validated as a
/// URL when present. The GraphQL projection (all `String` fields, matching the
/// wire contract) is assembled in the api crate, not here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct User {
    #[garde(dive)]
    pub id: UserId,
    #[garde(dive)]
    pub email: Email,
    #[garde(dive)]
    pub name: UserName,
    #[garde(skip)]
    pub email_verified: bool,
    #[garde(inner(url))]
    pub image: Option<String>,
    #[garde(skip)]
    pub biography: Option<String>,
    #[garde(skip)]
    pub created_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::{Email, User, UserId, UserName};
    use chrono::{TimeZone, Utc};
    use garde::Validate;

    fn sample_user() -> User {
        User {
            id: UserId::parse("usr_123").expect("valid id"),
            email: Email::parse("ada@example.com").expect("valid email"),
            name: UserName::parse("Ada Lovelace").expect("valid name"),
            email_verified: true,
            image: Some("https://example.com/a.png".to_owned()),
            biography: None,
            created_at: Utc
                .with_ymd_and_hms(2026, 7, 8, 0, 0, 0)
                .single()
                .expect("valid timestamp"),
        }
    }

    #[test]
    fn valid_user_passes_validation() {
        assert!(sample_user().validate().is_ok());
    }

    #[test]
    fn rejects_malformed_email() {
        assert!(Email::parse("not-an-email").is_err());
    }

    #[test]
    fn rejects_empty_id() {
        assert!(UserId::parse("").is_err());
    }

    #[test]
    fn rejects_non_url_image() {
        let mut user = sample_user();
        user.image = Some("not a url".to_owned());
        assert!(user.validate().is_err());
    }

    #[test]
    fn accepts_absent_image() {
        let mut user = sample_user();
        user.image = None;
        assert!(user.validate().is_ok());
    }
}
