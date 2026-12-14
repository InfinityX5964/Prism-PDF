# Prism PDF web app

This folder contains the single-file Prism PDF application.

## Required browser libraries

Place these files in `vendor/`:

- `pdf.min.js`
- `pdf.worker.min.js` — must match the PDF.js version
- `pdf-lib.min.js`

The app looks for these exact vendor paths first. The source archive supplied for this setup did not contain the vendor libraries, so the app will show a PDF-engine loading error until they are added.

Open this page through a local web server or deploy it as part of the GitHub Pages site. See the repository root README for setup and deployment instructions.
