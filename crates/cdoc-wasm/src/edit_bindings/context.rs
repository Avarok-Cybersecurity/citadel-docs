//! The context-menu methods of `EditorHandle`, each one line over [`crate::edit_facade`].

use super::EditorHandle;
use crate::js;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl EditorHandle {
    /// The context record (`"CDX" 0x01`): the link around the caret, the image selected or
    /// beside the caret, the caret's table cell (docs/edit-commands.md).
    pub fn context(&self) -> Result<Vec<u8>, JsError> {
        self.0.context().map_err(|e| js(&e))
    }

    /// The table frames record (`"CDF" 0x01`) of the body tables on `page`: each table's
    /// sizes and its cells' boxes, for resizing columns and rows by their borders.
    #[wasm_bindgen(js_name = tableFrames)]
    pub fn table_frames(&self, page: u32) -> Result<Vec<u8>, JsError> {
        self.0.table_frames(page).map_err(|e| js(&e))
    }
}
