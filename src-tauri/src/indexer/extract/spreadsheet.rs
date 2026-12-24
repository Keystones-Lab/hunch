//! Read saved cell values locally. Never evaluate formulas or run workbook macros.
use super::text::LINES_PER_CHUNK;
use super::TextChunk;
use crate::indexer::files::MAX_FILE_BYTES;
use crate::indexer::passages::PASSAGE_CHARS;
use calamine::{open_workbook_auto, Data, Reader, SheetType, SheetVisible, Sheets};

pub(super) fn extract(path: &str) -> Result<Vec<TextChunk>, String> {
    let mut book = open_workbook_auto(path).map_err(|e| format!("Open spreadsheet: {e}"))?;
    let mut output = Vec::new();
    let mut remaining = MAX_FILE_BYTES as usize;
    for sheet in book.sheets_metadata().to_vec() {
        if sheet.typ != SheetType::WorkSheet || sheet.visible != SheetVisible::Visible {
            continue;
        }
        let name = &sheet.name;
        let mut chunks = SheetChunks::new(name, &mut output, &mut remaining);
        if let Sheets::Xlsx(xlsx) = &mut book {
            // Stream sparse sheets. Two distant cells can otherwise allocate a
            // rectangle as large as the entire Excel grid.
            let mut cells = xlsx
                .worksheet_cells_reader(name)
                .map_err(|e| e.to_string())?;
            while let Some(cell) = cells.next_cell().map_err(|e| e.to_string())? {
                let value = Data::from(cell.get_value().clone());
                chunks.cell(cell.get_position().0, &value)?;
            }
        } else {
            let range = book.worksheet_range(name).map_err(|e| e.to_string())?;
            let Some((first, _)) = range.start() else {
                continue;
            };
            // used_cells() reports offsets within the populated range.
            for (row, _, value) in range.used_cells() {
                chunks.cell(first + row as u32, value)?;
            }
        }
    }
    Ok(output)
}

fn cell_text(value: &Data) -> String {
    if let Data::DateTime(date) = value {
        if !date.is_duration() {
            let (y, m, d, h, min, s, _) = date.to_ymd_hms_milli();
            let time = format!("{h:02}:{min:02}:{s:02}");
            if date.as_f64() < 1.0 {
                return time;
            }
            let day = format!("{y:04}-{m:02}-{d:02}");
            return if (h, min, s) == (0, 0, 0) {
                day
            } else {
                format!("{day} {time}")
            };
        }
    }
    value.to_string()
}

struct SheetChunks<'a> {
    name: &'a str,
    output: &'a mut Vec<TextChunk>,
    remaining: &'a mut usize,
    chars: usize,
}

impl<'a> SheetChunks<'a> {
    fn new(name: &'a str, output: &'a mut Vec<TextChunk>, remaining: &'a mut usize) -> Self {
        Self {
            name,
            output,
            remaining,
            chars: 0,
        }
    }

    fn cell(&mut self, row: u32, value: &Data) -> Result<(), String> {
        let text = cell_text(value);
        let text = text.trim();
        if text.is_empty() {
            return Ok(());
        }
        let row = i64::from(row) + 1;
        let mut chars = text.chars().peekable();
        let mut length = text.chars().count();
        while chars.peek().is_some() {
            // Keep each cell together when possible. Repeat the sheet name for
            // both keyword matches and the context of every embedded passage.
            if self.chars == 0
                || self.chars + 1 + length > PASSAGE_CHARS
                || self.output.last().is_some_and(|chunk| {
                    row - chunk.line_start.unwrap_or(row) >= LINES_PER_CHUNK as i64
                })
            {
                self.chars = self.name.chars().count();
                if self.chars + 1 >= PASSAGE_CHARS {
                    return Err("Spreadsheet sheet name is too long".into());
                }
                self.output.push(TextChunk {
                    content: self.name.to_owned(),
                    sheet_name: Some(self.name.to_owned()),
                    line_start: Some(row),
                    ..TextChunk::default()
                });
            }
            let chunk = self.output.last_mut().unwrap();
            let before = chunk.content.len();
            chunk.content.push(if chunk.line_end == Some(row) {
                '\t'
            } else {
                '\n'
            });
            chunk.line_end = Some(row);
            let take = length.min(PASSAGE_CHARS - self.chars - 1);
            chunk.content.extend(chars.by_ref().take(take));
            self.chars += take + 1;
            length -= take;
            *self.remaining = self
                .remaining
                .checked_sub(chunk.content.len() - before)
                .ok_or("Spreadsheet text exceeds the indexing limit")?;
        }
        Ok(())
    }
}
