//! The image a selection holds, and giving it alternative text. An inline image is one atom
//! with no properties of its own in the CRDT, so new alternative text is a new atom in its
//! place, with the old one's formatting and marks.

use super::{done, Ctx, Outcome};
use crate::error::EditError;
use crate::position::{Position, Selection};
use crate::restore::insert_pieces;
use cdoc_crdt::{slice, Doc, Piece};
use cdoc_model::{Inline, InlineContent, InlineImage};
use std::ops::Range;

/// The image `range` holds when it holds exactly one unit and that unit is an image.
pub(crate) fn image_in(doc: &Doc, range: &Range<usize>) -> Result<Option<Inline>, EditError> {
    if range.len() != 1 {
        return Ok(None);
    }
    Ok(match slice(doc, range.clone())?.pop() {
        Some(Piece::Inline(i)) if matches!(i.content, InlineContent::Image(_)) => Some(i),
        _ => None,
    })
}

/// The alternative text of the selected image; empty text removes it.
pub(crate) fn set_alt(ctx: &mut Ctx<'_, '_>, alt: String) -> Result<Outcome, EditError> {
    let range = ctx.selection.range(ctx.tx.doc)?;
    let Some(mut inline) = image_in(ctx.tx.doc, &range)? else {
        return Err(EditError::NotApplicable("select one image first"));
    };
    if let InlineContent::Image(InlineImage { alt: old, .. }) = &mut inline.content {
        *old = Some(alt).filter(|a| !a.trim().is_empty());
    }
    ctx.tx.delete(range.clone())?;
    insert_pieces(&mut ctx.tx, range.start, &[Piece::Inline(inline)])?;
    let doc = &*ctx.tx.doc;
    let at = |g| Position::at(doc, g).ok_or(EditError::UnknownPosition);
    Ok(done(Selection {
        anchor: at(range.start)?,
        head: at(range.end)?,
    }))
}
