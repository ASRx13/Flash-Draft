# Flash Draft 0.3 for Windows

Flash Draft is an independent native screenplay editor for Windows x64. Write paginated scripts, organize scenes on index cards, plan beats and track revisions.

## Build from source

Install stable Rust for Windows x64 MSVC, the Visual Studio C++ build tools and the Windows SDK. From the repository root in PowerShell, run

```powershell
.\build.ps1 -SelfTest
```

This runs the tests, builds the editor and captures sample screens. Omit `-SelfTest` to skip the window test and screenshots. The first build downloads the dependencies pinned in Cargo.lock. No private reference files are required.

| Output | Location |
| --- | --- |
| Windows application | `Build/windows/Flash Draft.exe` |
| Portable package | `Build/windows/Flash-Draft-Windows-x64.zip` |
| Sample screenshots | `Build/previews/` |
| Compiler output | `Build/cargo/` |

The build creates these directories as needed. You can move the entire Build folder elsewhere. Close the editor first and save any work because recovery files live beside the executable.

## Getting started

Open **Flash Draft.exe** in a writable folder. This standalone x64 app uses Rust, egui and the system graphics driver. It needs no local server, WebView2, Node.js, Rust installation or Final Draft installation to run. It starts with a short original example called *The Last Signal*. Press **Ctrl+N** for a blank screenplay or **Ctrl+O** to import a script. You can also drag a file into the window or onto the executable in Explorer.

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
| F7 | Windows English spelling check |
| Ctrl+P | Windows print dialog, including Microsoft Print to PDF if installed |
| F11 / Esc | Focus mode, exit |

**Scene View** and **Index Cards** show the same scenes in two layouts. Edit a synopsis, double-click to navigate, or drag a card to reorder a scene with its contents. **Beat Board** stores ideas separately. Double-click a beat to change its text, color or page goals. Drag its corner to resize. Right-click to link it to another beat or convert it into a scene. Use **Insert** for outlines. **View** includes night mode and independent scrolling in split views sharing one selection.

**Tools** includes the seven-rule Format Assistant, sprint timer, read-aloud and printable reports. Speech uses local Windows PowerShell and System.Speech, with script text delivered on standard input. Spelling uses the installed Windows en-US checker. **Production** provides revision sets, paragraph marks, page tinting, scene numbers and tags. Compare shows added and removed paragraph text. It ignores moves and style-only changes.

## Keep a master copy

- Use **.flash** for the editable project. The first instance writes a recovery file to .flash-data beside the executable after about a second of inactivity. Save or discard clears recovery. Keep separate versions for backup. If another instance owns recovery, save manually.
- Open FDX or FDXT and export a new FDX through **File**. Preserve your original. The tested subset covers screenplay elements, inline styles, dual dialogue, notes, beat links, page goals, revision metadata and basic title information. Note positions are mapped to paragraphs. Complex title layouts, custom element rules, tags, alternative dialogue, images, exact revision ranges, locks and unsupported metadata may be lost in FDX. Exported files have been read back here but have not been validated in the commercial editor.
- Fountain and plain text imports estimate paragraph types. PDF import detects the PDF signature even with an FDX extension. It extracts selectable text and estimates elements. Review line breaks, character names and formatting before reuse. Scanned pages need OCR. The file import limit is 64 MiB.
- Print using Letter paper. Pagination approximates a 12-point Courier grid. Long paired speeches may stack. Font fallback, complex scripts, right-to-left text and multilingual input need additional testing. Production page locking, inline images, a thesaurus and a full change history are outside this build.
- **Collaborate** adds messages to a plaintext .flash.review.jsonl file beside a saved project when you choose Send. Anyone with folder access can read it. Use one script editor at a time. This is shared-folder discussion with a modified-time check on project saves. There is no live text merging or cloud service.
