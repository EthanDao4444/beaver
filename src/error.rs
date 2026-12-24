use std::fmt;
use crate::document::DocumentError;

#[derive(Debug)]
pub enum AppError {
    Document(DocumentError),
}

impl From<DocumentError> for AppError {
    fn from(error: DocumentError) -> Self {
        Self::Document(error)
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Document(error) => {
                write!(f, "Document error: {:?}", error)
            }
        }
    }
}