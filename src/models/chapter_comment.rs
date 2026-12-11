use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;
use unicode_segmentation::UnicodeSegmentation;

use super::{Chapter, CommentReport, User};

#[model]
pub struct ChapterComment {
    pub id: u64,
    pub chapter_id: u64,
    pub user_id: Option<u64>,
    pub body: String,
    pub quote: Option<String>,
    #[default]
    pub is_hidden: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
    #[belongs_to]
    pub chapter: BelongsTo<Chapter>,
    #[has_many(foreign_key = "comment_id")]
    pub reports: HasMany<CommentReport>,
}

pub fn shorten_quote(text: &str) -> String {
    const LIMIT: usize = 200;
    const SEPARATOR: &str = " .... ";
    let characters: Vec<&str> = text.graphemes(true).collect();
    if characters.len() <= LIMIT {
        return text.into();
    }

    let half = (LIMIT - SEPARATOR.len()) / 2;
    format!(
        "{}{SEPARATOR}{}",
        characters[..half].concat(),
        characters[characters.len() - half..].concat(),
    )
}
