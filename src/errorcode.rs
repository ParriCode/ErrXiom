//! Stable, application-defined error identifiers.

/// Optional category and ID. Displays as `GIT-001`, `GIT`, `001` or empty text.
#[derive(Debug, Clone, Default)]
pub struct ErrorCode {
    /// Prefix assigned to the error domain.
    pub category: Option<&'static str>,
    /// Explicit identifier within the category.
    pub id: Option<u16>,
}

impl Default for &'static ErrorCode {
    fn default() -> Self {
        &ErrorCode {
            category: None,
            id: None,
        }
    }
}

impl ErrorCode {
    /// Whether both identifier components are absent.
    pub fn is_empty(&self) -> bool {
        self.category.is_none() && self.id.is_none()
    }
}

impl std::fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match (self.category, self.id) {
            (Some(category), Some(id)) => write!(f, "{category}-{id:03}"),
            (Some(category), None) => f.write_str(category),
            (None, Some(id)) => write!(f, "{id:03}"),
            (None, None) => Ok(()),
        }
    }
}
