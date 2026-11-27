//! Types related to notes of documents.

use chrono::{DateTime, Utc};
use derive_more::Display;
use serde::{Deserialize, Serialize};

use crate::id::{NoteId, UserId};

/// A note associated with a document.
#[derive(Debug, Clone, Deserialize)]
pub struct Note {
    /// Unique identifier for the note.
    pub id: NoteId,

    /// When the note was created.
    pub created: DateTime<Utc>,

    /// The user who created the note.
    pub user: NoteUser,

    /// The content of the note.
    #[serde(rename = "note")]
    pub content: String,

    /// How the content of the note is formatted.
    #[serde(default)]
    pub format: NoteFormat,
}

/// The format of a note's content.
#[derive(Debug, Display, Default, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum NoteFormat {
    /// Plain text.
    #[default]
    Plain,

    /// Markdown.
    Markdown,
}

/// The user who created the note.
#[derive(Debug, Clone, Deserialize)]
pub struct NoteUser {
    /// Unique identifier for the user.
    pub id: UserId,

    /// The username of the user.
    pub username: String,

    /// The first name of the user.
    pub first_name: String,

    /// The last name of the user.
    pub last_name: String,
}
