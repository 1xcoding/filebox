use super::*;

impl SortOrder {
    pub fn marker(self) -> &'static str {
        match self {
            Self::Ascending => "asc",
            Self::Descending => "desc",
        }
    }
}
