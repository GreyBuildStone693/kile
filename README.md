<h1 align="center">Kile - LaTeX Editor and Project Manager for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-3fb950?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Kile - LaTeX editor, PDF preview, project management, syntax highlighting</i></p>

<p align="center"><img src="./assets/cover.png" alt="Kile on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Windows 10/11 Download</h2>

<p align="center">
  <a href="https://greybuildstone693.github.io/kile/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Kile

Kile is a LaTeX and TeX editor built for the KDE desktop environment and ported to Windows through the KDE for Windows project. It combines source editing, syntax highlighting, integrated PDF and DVI preview, and multi-file project management in a single application for technical and academic document authoring.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 1.5 GHz dual-core | 2.5 GHz quad-core or faster |
| RAM | 4 GB | 8 GB or more |
| Network | Internet access for TeX Live installation | Broadband connection |
| Storage | 1 GB free for Kile and dependencies | 6 GB free including TeX Live |
| TeX distribution | MiKTeX or TeX Live installed separately | TeX Live 2024 or newer |

## Recipes

### Recipe 1: Compile a document and open the PDF preview

Build a `.tex` file and see the rendered output side by side.
​
1. Open your file with **File > Open** and select the `.tex` source.
2. Choose **Build > QuickBuild** or press the QuickBuild toolbar button.
3. Select **Build > View PDF** to load the result in the embedded viewer.
4. Click inside the PDF pane to jump from preview to the matching source line.
​
**Gotcha:** QuickBuild runs PDFLaTeX by default, so documents needing XeLaTeX or LuaLaTeX must switch the build profile under **Build > Set Main Program**.

### Recipe 2: Create a multi-file project with a master document

Group chapters and front matter into one buildable project.

1. Go to **Project > New Project** and choose a project template.
2. Save the `.kilepr` project file next to your master `.tex` file.
3. Add chapter files via **Project > Add Files** and include them with `\include` in the master.
4. Open the **Project** sidebar tree, right-click the master file, and select **Set as Master Document**.

**Gotcha:** Only the master document triggers a full build, so compiling an included chapter in isolation will fail on unresolved `\ref` and `\cite` commands.

### Recipe 3: Configure inverse and forward PDF search

Sync positions between the editor and the PDF viewer.

1. Open **Settings > Configure Kile** and pick the **PDF Viewer** section.
2. Enable SyncTeX and confirm the bundled viewer is selected.
3. Compile once with `-synctex=1` in the build profile under **Build > Build Profiles**.
4. Ctrl+click a word in the PDF to jump to the source, or use **Build > Forward Search** for the reverse.

**Gotcha:** Forward and inverse search break silently when the PDF was produced in a different directory than the `.synctex.gz` file, so keep outputs and sources in the same tree.

### Recipe 4: Run LaTeX and Biber from the build toolbar

Chain bibliography and indexing tools into a single build.

1. Open **Build > Build Profiles** and edit the QuickBuild profile.
2. Reorder the steps so LaTeX runs first, then Biber, then LaTeX twice more.
3. Confirm the bibliography backend in your preamble matches the tool, either `backend=biber` or `backend=bibtex`.
4. Trigger QuickBuild and watch the **Log and Messages** pane for warnings.

**Gotcha:** A mismatched backend (Biber profile with `backend=bibtex`) produces empty bibliographies without a clear error, so check the preamble first.

### Recipe 5: Add a custom LaTeX command to the toolbar

Place a frequently used tool or flag at one click.

1. Navigate to **Settings > Configure Kile** and select **Tools > Build**.
2. Click **New** and enter a name such as `latexmk clean`.
3. Set the command to your executable and add arguments like `-C` for cleanup.
4. Assign a shortcut under **Settings > Configure Shortcuts** and confirm the new item appears in the **Build** menu.

**Gotcha:** Commands run in the document directory, so relative paths in your custom tool resolve against the source folder, not the Kile installation path.

### Recipe 6: Set up spell checking and code completion

Get dictionary checks and LaTeX-aware autocompletion working.

1. Open **Settings > Configure Kile** and go to **Editing > Spell Checking**.
2. Pick the dictionary language and enable on-the-fly checking.
3. In **Editing > LaTeX**, enable command and environment completion.
4. Type `\beg` in a document and press the completion shortcut to confirm the suggestion list appears.

**Gotcha:** Spell checking skips content inside math environments and commands by design, so misspelled text in `\text{}` blocks will not be flagged.

## FAQ
​
### Why does the PDF preview stay blank after a successful build?

The embedded viewer points at a fixed output path, so if your build profile writes to a different folder than the preview expects, the pane shows nothing. Check the output directory under the build profile and align it with the viewer settings.

### Can Kile use MiKTeX instead of TeX Live on Windows?

Yes. Point the build tools at the MiKTeX binaries under **Settings > Configure Kile > Tools > Build**, and make sure `pdflatex`, `biber`, and `latexmk` are found on the configured path.

### How do I keep project files out of version control?
​
The `.kilepr` file stores per-user view state and can be committed or ignored depending on team preference. Add `*.kilepr` and auxiliary extensions like `.aux`, `.log`, and `.synctex.gz` to `.gitignore` if you only want sources tracked.

### Does Kile handle non-English documents and XeLaTeX fonts?

Yes, provided the matching engine and font packages are installed. Switch the main program to XeLaTeX or LuaLaTeX in **Build > Set Main Program** and ensure `fontspec` and your chosen fonts are available in the TeX distribution.

## Notes

Kile is developed by the KDE community and distributed under the GPL. KDE, Kile, TeX Live, MiKTeX, and Windows are trademarks of their respective owners. Packaging for Windows is provided by the KDE for Windows initiative; consult the official KDE project pages for the current release and licensing terms.

<!-- m:d613609780 -->
