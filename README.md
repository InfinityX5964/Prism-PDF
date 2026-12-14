# Prism PDF

> A feature-rich PDF viewer and annotation workspace with a custom frosted-glass interface.

Prism PDF brings reading, marking up, organizing, and exporting PDFs into one focused workspace. It combines precise text annotations, freehand vector ink, page-management tools, and a highly configurable interface—without the clutter of a traditional document suite.

![Prism PDF interface](docs/assets/prism-pdf-screenshot.png)

## Highlights

### Read and navigate
- Open PDFs from the file picker or drag and drop.
- Continuous scrolling or page-by-page navigation.
- Single-page and dual-page spread layouts, including a cover-page option.
- Fit-to-width and fit-to-page controls, plus zoom from 25% to 600%.
- Page thumbnails, document outline, and page bookmarks.
- Find text in the document with match navigation.
- Fullscreen reading mode.

### Annotate
- Text highlighting with a 24-colour pastel palette and custom colour picker.
- Underline styles: solid, dotted, dashed, wavy, double, and boxed.
- Strike-through annotations.
- Smooth vector pen with adjustable colour and thickness.
- Lines, arrows, ellipses, and rectangles, with optional tinted fill.
- Sticky notes and movable text annotations.
- Eraser, undo, and redo.
- Annotation overview with per-item navigation, recolouring, and deletion.

### Organize and export
- Rotate individual pages.
- Reorder pages using the thumbnail panel.
- Delete pages.
- Merge another PDF into the currently open document.
- Extract the current page as a separate PDF.
- Export notes and text annotations to Markdown.
- Export and import highlight data as JSON.
- Save an edited PDF or save a separate copy. Prism stores its own annotations as editable PDF annotations when exporting.

### Make the workspace yours
- Dark and light themes.
- Custom interface accent and background colours.
- Adjustable glass opacity, blur, corner roundness, and page spacing.
- Warm, sepia, dim, and night page tints.
- Fixed, floating, or hover-revealed top toolbar.
- Optional RGB colour picker and icon-based tool selectors.

## Preview

The interface uses translucent, rounded panels, a dark canvas, and a soft violet accent by default. The screenshot above shows the empty/opening state and the annotation dock.

## Keyboard shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl + F` / `Cmd + F` | Find text |
| `Ctrl + Z` / `Cmd + Z` | Undo |
| `Ctrl + Y` / `Cmd + Y` | Redo |
| `Ctrl + 1` … `Ctrl + 8` | Select tools (6 = sticky note, 7 = text, 8 = shape) |
| `H` | Highlight |
| `U` | Underline |
| `P` | Vector pen |
| `X` | Eraser |
| `E` | Pan |
| `I` | Text annotation |
| `←` / `→` | Previous / next page |
| `F11` | Fullscreen |
| `Ctrl + mouse wheel` | Zoom |

## Project details

- **Name:** Prism PDF
- **Version shown in the app:** 1.2.0
- **Creator credit in the app:** InfinityX
- **Repository URL embedded in the app:** `https://github.com/InfinityX5964/Prism-PDF`


## Large PDF handling

- PDFs larger than 64 MB are opened from disk through Tauri's asset protocol so PDF.js can request file ranges instead of transferring the entire file through JavaScript IPC.
- Large PDFs are saved without rewriting the original document. Prism writes editable annotations and page-rotation metadata to a companion `<filename>.pdf.prism.json` file; keep that sidecar beside the PDF to restore those annotations in Prism. The sidecar annotations are not embedded into the PDF and will not appear in other PDF readers.
- Page reordering, deletion, merging, and extraction are supported for PDFs up to 128 MB. For files between 64 MB and 128 MB, Prism reads the source bytes on demand through a raw Tauri response before invoking PDF-Lib. These operations can still require substantial temporary memory; files above 128 MB remain read-only for page-structure changes.
- The About dialog includes a GitHub latest-release check and a link to download the latest installer.
