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

## Run locally

1. Download or clone this repository.
2. Add the PDF.js and pdf-lib browser builds to `docs/app/vendor/` (see [Dependency setup](#dependency-setup)).
3. Open `docs/app/index.html` through a local static web server.
4. Open a PDF and start annotating.

A local server is recommended instead of opening the HTML directly with `file://`, especially for PDF.js worker loading.

## Dependency setup

The app dynamically looks for these local files:

```text
docs/app/vendor/
├── pdf.min.js
├── pdf.worker.min.js
└── pdf-lib.min.js
```

- **PDF.js** (`pdf.min.js` and its matching `pdf.worker.min.js`) renders and reads PDF pages.
- **pdf-lib** (`pdf-lib.min.js`) is used for PDF editing/export operations such as saving annotations, merging PDFs, and extracting pages.

Use compatible browser/UMD builds and keep the PDF.js main library and worker on the **same version**. The source also checks common `node_modules` paths, but GitHub Pages does not install npm dependencies; for a Pages deployment, put the browser builds in the `vendor` folder above.

The uploaded source does not include these third-party library files, so they are intentionally not bundled in this starter kit. Check each dependency's licence and include its required licence notices when you add it.

## Publish with GitHub Pages

This starter kit uses the `docs/` folder as the Pages website root:

```text
your-repository/
├── README.md
└── docs/
    ├── index.html              # Project landing page
    ├── assets/
    │   ├── favicon.ico
    │   └── prism-pdf-screenshot.png
    └── app/
        ├── index.html          # Prism PDF application
        ├── favicon.ico
        └── vendor/
            ├── pdf.min.js
            ├── pdf.worker.min.js
            └── pdf-lib.min.js
```

1. Push the repository to GitHub.
2. Open **Settings → Pages**.
3. Under **Build and deployment**, choose **Deploy from a branch**.
4. Select your default branch and the `/docs` folder.
5. Save and wait for the Pages deployment to finish.

Your landing page will be served at the repository's Pages URL, and the **Launch Prism PDF** link will open the app at `/app/`.

> **Important:** GitHub Pages hosts a static website; it does not package the app as a native desktop application. The source contains optional Tauri integration hooks, but a working Tauri desktop build requires a separate Tauri project/configuration and Rust-side commands. The browser version uses browser file access and download capabilities where supported.

## Browser and privacy notes

- PDFs are opened in the browser session; this source does not send documents to a Prism-hosted backend.
- Annotation and appearance state are stored in the browser's `localStorage`. Clearing site data can remove locally stored state.
- The browser cannot silently reopen arbitrary local files after a refresh. The recent-file/path integration in the source is intended for the Tauri desktop host.
- Saving behaviour depends on browser support. Where the File System Access API is unavailable, the app falls back to a normal download flow.
- Very large PDFs may require substantial memory, depending on the browser and device.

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

## Licence

No licence file was present in the supplied source. Choose and add a licence before publishing. If you want others to use, modify, and redistribute the project, include a licence that reflects the permissions you intend to grant. Also include the required notices for PDF.js, pdf-lib, and any other bundled dependencies.
