//! Stable, application-defined error identifiers.

/// Optional category and ID. Displays as `GIT-001`, `GIT`, `001` or empty text.
///
/// Codes compare by category and ID, so definitions sharing both are equal even
/// when they come from different enums. They sort by category, then by ID, with
/// absent components first.
///
/// The derive generates a constant for each coded variant. Use it to recognize
/// a diagnosis without comparing strings:
///
/// ```
/// use errxiom::Diagnose;
///
/// #[derive(Debug, thiserror::Error, Diagnose)]
/// #[category("AUTH")]
/// enum AuthError {
///     #[code(1)]
///     #[error("invalid session")]
///     SessionInvalid,
/// }
///
/// let diagnosis = AuthError::SessionInvalid.diagnose();
/// let status = match *diagnosis.code {
///     AuthError::SESSION_INVALID_CODE => 401,
///     _ => 500,
/// };
/// assert_eq!(status, 401);
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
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
