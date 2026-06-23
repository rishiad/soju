use std::fmt;

#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(transparent)]
pub struct BottleId(String);

impl BottleId {
    pub fn new(name: &str) -> Self {
        let slug = slugify(name);
        let uuid = uuid::Uuid::new_v4().simple().to_string();
        Self(format!("{}-{}", slug, &uuid[..8]))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for BottleId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl AsRef<str> for BottleId {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

fn slugify(name: &str) -> String {
    let mut slug = String::new();
    let mut last_was_dash = false;

    for ch in name.chars().flat_map(char::to_lowercase) {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch);
            last_was_dash = false;
        } else if !last_was_dash && !slug.is_empty() {
            slug.push('-');
            last_was_dash = true;
        }
    }

    while slug.ends_with('-') {
        slug.pop();
    }

    if slug.is_empty() {
        "bottle".to_owned()
    } else {
        slug
    }
}

#[cfg(test)]
mod tests {
    use super::slugify;

    #[test]
    fn slugifies_ascii_names() {
        assert_eq!(slugify("Steam"), "steam");
        assert_eq!(slugify("My Game Bottle!"), "my-game-bottle");
        assert_eq!(slugify("---Steam___Beta---"), "steam-beta");
    }

    #[test]
    fn slugify_uses_fallback_for_non_ascii_names() {
        assert_eq!(slugify("日本語"), "bottle");
    }
}
