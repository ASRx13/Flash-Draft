<p align="center">
  <img src="assets/Lightning%20Pencil%20F%20Badge.png" width="88" alt="Flash Draft lightning pencil">
</p>

<h1 align="center">Flash Draft</h1>
<p align="center">An open-source screenplay editor for Windows, written in Rust.</p>

<p align="center">
  <a href="https://github.com/ASRx13/Flash-Draft/actions/workflows/ci.yml"><img src="https://github.com/ASRx13/Flash-Draft/actions/workflows/ci.yml/badge.svg?branch=beta" alt="Windows CI on beta"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-238636" alt="MIT license"></a>
  <a href="https://github.com/ASRx13/Flash-Draft/blob/main/CHANGELOG.md"><img src="https://img.shields.io/badge/version-0.8.0%20beta-1c66bf" alt="0.8.0 beta"></a>
  <img src="https://img.shields.io/badge/Windows-x64-344560" alt="Windows x64">
</p>

<p align="center">
  <a href="https://github.com/ASRx13/Flash-Draft/releases">Windows releases</a> ·
  <a href="#build-from-source">Build from source</a> ·
  <a href="https://github.com/ASRx13/Flash-Draft/blob/main/CONTRIBUTING.md">Contribute</a> ·
  <a href="https://github.com/ASRx13/Flash-Draft/discussions">Discussions</a>
</p>

Write a scene, move it on an index card and see the new page order in print preview. Flash Draft works locally and saves your screenplay, outline, notes and revisions in one `.flash` project.

![Flash Draft editing the sample radio station screenplay, with scenes in the navigator](docs/screenshots/Editor.png)

## What you can do

| Task | Tools |
| --- | --- |
| Develop a story | Link beats, set page goals and rearrange entire scenes on index cards. |
| Write a screenplay | Switch between 16 paragraph types, pair dialogue and try alternate lines. |
| Review a draft | Add notes, track revision sets and discuss specific lines on a shared drive. One writer publishes at a time. |
| Prepare for production | Lock pages, number scenes, highlight a character and generate reports. |
| Share a copy | Export PDF, FDX, FDXT, Fountain or plain text. Check the [format limits](#page-layout-and-exchange) before exchanging production drafts. |

| Beat Board | Shared review |
| --- | --- |
| [![Color-coded beats connected across three acts](docs/screenshots/Beats.png)](docs/screenshots/Beats.png) | [![Review thread linked to a screenplay paragraph](docs/screenshots/Collaborate.png)](docs/screenshots/Collaborate.png) |

## Windows packages

Check [GitHub Releases](https://github.com/ASRx13/Flash-Draft/releases) for published builds. If no package is listed, follow the [source build instructions](#build-from-source). The Windows setup wizard installs for your account. The portable ZIP runs from an extracted folder. Both use the same local profile.

This is a **0.8 beta**. Keep an independent copy of important work. See the [release guide](docs/RELEASE.md), [feature audit](docs/FEATURE-MATRIX.md) and [roadmap](docs/ROADMAP.md).

## Build from source

Install stable Rust for Windows x64 MSVC, the Visual Studio C++ build tools and the Windows SDK. From the repository root in PowerShell, run

```powershell
.\build.ps1 -SelfTest
```

Add `-Installer` to build the wizard with Inno Setup. The command above runs the tests, builds the editor and captures sample screens. Omit `-SelfTest` to skip the window test and screenshots. The first build downloads the dependencies pinned in Cargo.lock. No private reference files are required.

| Output | Location |
| --- | --- |
| Windows application | `Build/windows/Flash Draft.exe` |
| Portable package | `Build/windows/Flash-Draft-Windows-x64.zip` |
| Windows wizard | `Build/windows/Flash-Draft-0.8.0-Setup-x64.exe` |
| Package hashes | `Build/windows/SHA256SUMS.txt` |
| Sample screenshots | `Build/previews/` |
| Compiler output | `Build/cargo/` |

The build creates these directories as needed. You can move the entire Build folder elsewhere. Close the editor first. The application stores settings, recovery and backups separately from the build. The [feature audit](docs/FEATURE-MATRIX.md) describes coverage and manual checks.

## Getting started

Open **Flash Draft.exe** on Windows x64. The standalone editor uses the system graphics driver and installed fonts. You can run it without installing the Rust toolchain.

On first launch, choose a theme and optionally enter a writer’s name. Take the ten-step guided tour or skip it. Both choices leave you on a blank screenplay. The gray scene-heading hint disappears as you type. **Help → Tutorial** replays the tour without changing your draft. **Help → Example** opens *The Last Signal* on request.

On subsequent launches the Start Center offers a new screenplay, Short Film and Television templates, recent projects and Open. Disable it in **Preferences → General** if you prefer a blank page. An abandoned recovery file takes priority at startup. You can also open a file by dragging it onto the window or the executable in Explorer.

## Writing

Type a scene heading and press Enter for action. Press Tab on a new action line for a character cue and Enter for dialogue. Tab or Enter accepts suggestions and Esc dismisses them. The ribbon's element selector and the right-click menu offer all 16 element types. Use **Format → Settings** to change screenplay margins, blank lines or the next element after Enter. Some ribbon groups scroll horizontally on narrower displays.

| Key | Action |
| --- | --- |
| Ctrl+N / O / S | New, open, save project |
| Ctrl+Shift+S | Save another copy |
| Ctrl+1 through 6 | Scene heading, action, character, parenthetical, dialogue, transition |
| Ctrl+7 / 8 / 9 / 0 | Shot, cast list, new act, general |
| Ctrl+Shift+9 | End of act |
| Ctrl+B / I / U | Bold, italic or underline on selection or current paragraph |
| Ctrl+D | Pair the second of two consecutive speeches with the first |
| Ctrl+M | Add or edit ScriptNotes |
| Ctrl+F / F3 / Ctrl+G | Find and replace, next result, go to page |
| Ctrl+Z / Y | Undo and redo |
| F1 / F2 / F3 / F4 | ScriptNote, Beat Board, find next, preview by default. Change them in Preferences → Shortcuts. |
| F7 | Windows spelling check using the selected language pack |
| Ctrl+P | Windows print dialog, including Microsoft Print to PDF if installed |
| F11 / Esc | Focus mode, exit |

**Scene View** and **Index Cards** show the same scenes in two layouts. Edit a synopsis, double-click to navigate, or drag a card to reorder a scene with its contents. **Beat Board** stores ideas separately. Double-click a beat to change its text, color or page goals. Drag its corner to resize. Right-click to link it to another beat or convert it into a scene. Use **Insert** for outlines. **View** includes night mode and independent scrolling in split views sharing one selection.

**Tools** includes the seven-rule Format Assistant, sprint timer, read-aloud and printable reports. Speech uses local Windows PowerShell and System.Speech, with script text delivered on standard input. Choose an installed language in **Preferences → Proofing**. Add personal dictionary terms or enable a small set of English typing corrections. **Production** provides revision sets, paragraph marks, page tinting, scene numbers and tags. Compare shows added and removed paragraph text. It ignores moves and style-only changes.

## Page layout and exchange

Use **Document → Page Setup** to adjust spacing, add headers and footers with `{page}` and `{title}`, set a watermark or highlight a character. **Production → Lock Pages** keeps existing page starts with lettered overflow pages. Unlock to repaginate or reorder scenes. **File → Preview** shows the script on Letter paper. Choose **File → PDF** to save directly or **Print** for a Windows printer.

- Keep the editable master in **.flash** and preserve any original imported files. **File** exports FDX, FDXT, Fountain and plain text. In Reports, TXT and Print apply to the report.
- FDX and FDXT support a subset of script elements, inline styles, element settings, dual dialogue, notes, alternate lines, beats, page goals, revisions, page starts, header and footer text and basic title information. Complex title layouts, images, tags, exact revision ranges and other metadata can change or be lost. Check exported copies in the recipient’s application.
- Fountain, TXT and selectable-text PDF imports infer paragraph types. A PDF with an FDX extension is detected from its contents. Scanned documents need OCR. The input limit is 64 MiB.
- The editor uses Windows Nirmala UI to shape supported Indian scripts. Direct PDF export draws complex lines as vector outlines with Unicode metadata. Text selection depends on the reader. Inspect multilingual and long dual-dialogue pages before sharing.

## Protect your work

Save regularly with **Ctrl+S**. Flash Draft keeps local preferences and recovery data under `%LOCALAPPDATA%\FlashDraft`. The portable executable uses the same Windows profile when moved.

| Folder | Purpose |
| --- | --- |
| `Settings` | Writer, appearance, proofing, shortcuts and recent files |
| `Recovery` and `Autosave` | Separate recovery slots for concurrent windows and the previous autosave |
| `Backups` | Rotating project snapshots grouped by the full project path |

By default, changed drafts get a recovery copy after about five seconds and each project keeps up to 15 versions. Adjust these in **Preferences → Saving**. Saving or deliberately discarding your changes clears the current recovery slot. A readable legacy recovery beside the executable can be imported once. Recovered drafts open as unsaved copies.

**File → History** saves a snapshot, restores an earlier version or appends an old scene. Restoring backs up the current draft first. Save to keep the result. If a project fails to open, the editor offers a readable backup when it finds one. Moving a project or switching backup folders leaves earlier versions in the previous location. Keep independent backups of important scripts.

**Collaborate** supports page-linked discussions, replies, thread resolution, saved-draft refresh and writer handoff. Both users open the same project on a shared drive that supports file locks. Save to publish. Use **Save As** for an independent copy. The [shared review guide](docs/RELEASE.md#work-with-another-writer) explains the readable sidecar files and limits.

## Community

[Report a bug or propose a feature](https://github.com/ASRx13/Flash-Draft/issues/new/choose) with a short fictional scene. Please keep private scripts and review logs out of public posts. See the [contributing guide](https://github.com/ASRx13/Flash-Draft/blob/main/CONTRIBUTING.md), [code of conduct](https://github.com/ASRx13/Flash-Draft/blob/main/CODE_OF_CONDUCT.md) and [security policy](https://github.com/ASRx13/Flash-Draft/security/policy).

## License and credits

Flash Draft is distributed under the [MIT license](LICENSE). The editor uses egui and eframe for its interface, rustybuzz for text shaping and lopdf for PDF support. See [third-party notices](THIRD_PARTY_NOTICES.md) for dependency and font credits.

Flash Draft is an independent project. It is unaffiliated with Final Draft, Inc. Product names are used to identify file formats and compatibility.
