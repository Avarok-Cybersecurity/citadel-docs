//! What is at the selection and the table frames on a page, as their records
//! (`cdoc_edit::wire::encode_context`, `encode_frames`): for the context menu and for
//! resizing tables by their borders.

use super::{text, EditSession};

impl EditSession {
    /// The context record: the link, image and table cell at the selection.
    pub fn context(&self) -> Result<Vec<u8>, String> {
        let context = self.0.context().map_err(|e| text(&e))?;
        Ok(cdoc_edit::wire::encode_context(&context))
    }

    /// The table frames record of the body tables on `page`.
    pub fn table_frames(&self, page: u32) -> Result<Vec<u8>, String> {
        let page = usize::try_from(page).map_err(|e| e.to_string())?;
        let frames = self.0.table_frames(page).map_err(|e| text(&e))?;
        Ok(cdoc_edit::wire::encode_frames(&frames))
    }
}
