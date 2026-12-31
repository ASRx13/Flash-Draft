# Flash Draft 0.8 feature audit

This audit covers the Windows editor through the 0.8 release candidate. The ribbon test enumerates the ten tabs, checks this inventory and opens the in-app commands on an isolated draft. It skips the operating system actions listed below. Opening a dialog verifies its route. It does not verify every control in it.

| Evidence | Meaning |
| --- | --- |
| Tested | Automated checks assert a result in the editor, model, file contents or recovery storage. |
| Screen | The test draws the view or invokes the command. Visual quality and mouse interactions still need hands-on review. |
| Manual | An operating system service, another person, an external application or hardware is involved. |

## Launch, workspace and files

| Commands | Evidence | Behavior and limits |
| --- | --- | --- |
| Welcome, `Tutorial`, `Example` | Tested | Optional writer name and theme, ten guided examples, back, skip and finish. Replaying keeps the current text, selection and undo stack. The sample story is opt-in. |
| `Start Center`, `New`, Short Film, Television | Tested | New starts with a single empty scene heading. Short Film adds three beats. Television opens on a blank heading between act markers. Recents are capped at 12. |
| `Open`, `Save`, `Save As`, `Quit` | Tested / Manual | File reading, conflict checks and atomic project writes have tests. Verify Windows file dialogs, drag and drop and each save prompt on exit by hand. |
| `History` | Tested | Automatic versions, manual snapshots, whole-draft restore, append a deleted scene, undo, fallback after damaged recovery and backup discovery. Version folders follow the project path. |
| `PDF`, `Preview`, `Print` | Tested / Manual | The page builder drives preview, PDF and Windows printing. PDF tests parse output, check page count, text and vector content. Confirm Letter paper, clipping and font behavior on each physical printer. Reports print from the report view. |
| `FDX`, `FDXT` | Tested / Manual | Local file exchange tests cover paragraphs, styles, notes, dual dialogue, alternate lines, header and footer text, selected production data and page boundaries. Validate complex files in the target application before relying on layout fidelity. |
| `TXT`, `Fountain` | Tested | TXT exports the script or the current report. Plain text and Fountain import infer elements. Neither format carries the complete native project. |
| `Preferences`, `About`, `Shortcuts` | Tested / Screen | Nine settings categories, local persistence and validation, interface scale, reading colors, proofing language, recovery interval, retention and F1–F4 assignment. English interface. Verify display changes across monitors and assistive technology separately. |
| `Night`, `Focus`, `Zoom In`, `Zoom Out`, `100%` | Screen | Night switches the theme. Focus hides the ribbon and navigator. The board has its own zoom. |
| `Split`, `Vertical`, `Horizontal`, `Swap`, `Unsplit` | Screen | Two scroll positions share one document and selection. |

## Writing, planning and production

| Commands | Evidence | Behavior and limits |
| --- | --- | --- |
| `Script`, `Element`, `Settings`, Dual Dialogue | Tested | All 16 element choices, Enter, Tab, character cues, default margins, page breaks and paired speeches. Very long pairs can stack. |
| `Undo`, `Redo`, `Select All`, `Cut`, `Copy`, `Paste` | Tested / Manual | Selection and edit history are exercised locally. Check Windows clipboard exchange with external editors. Clipboard text does not include rich formatting. |
| `Bold`, `Italic`, `Underline`, `Strikeout`, `Highlight`, `Caps` | Tested / Screen | Inline runs survive native editing and supported FDX exchange. Caps changes ASCII case at paragraph level. Verify font variants and highlights on paper. |
| `Find`, `Rename`, `Go to`, `Compare` | Screen / Manual | Find and replace, rename character cues and jump to a page label. Compare counts additions and removals by paragraph type and text. Moves and style changes are ignored. Check external file selection manually. |
| `ScriptNote`, `Alternate`, `Tag` | Tested / Screen | Paragraph notes, alternate lines and production tags. Native saves retain the richest data. FDX notes are mapped to paragraphs. |
| `Title Page`, `Page Setup`, `Numbering`, `Continued` | Tested / Screen | Title, author, contact, line spacing, header and footer tokens, watermark, character highlight, scene numbers and dialogue continuations. Check long names and custom number widths in preview. |
| `Navigator`, `Outline`, `Outline 1`, `Outline 2`, `Outline 3`, `Outline 4`, `Outline Body` | Screen | Filter scenes, cast, notes and outline entries. Insert outline elements into the script. |
| `Scenes`, `Cards`, `Add Scene` | Tested / Screen | Scene order and restoration are tested. Check drag targets, detail editing and navigation with a mouse. Unlock pages before reordering. |
| `Beats`, `Add Beat` | Screen | Beat Board supports editing, linking, resizing, page goals and conversion to scenes. Review drag and resize gestures at multiple zoom levels. |
| `Assistant`, `Spelling`, `Sprint`, `Read`, `Stop` | Tested / Manual | Format Assistant checks seven rules. Try the timer, installed Windows dictionaries and local speech voices on the destination PC. |
| `Reports`, `Cast`, `Locations`, `Notes`, `Tags`, `Statistics` | Screen | The report selector also includes individual characters and scenes. Inspect long reports before printing or sharing. |
| `Revisions`, `Track`, `Previous`, `Next`, `Clear Marks`, `Lock Pages` | Tested / Screen | Revision sets, paragraph marks, page tints and fixed page starts with lettered overflow. Clearing marks requests confirmation and a snapshot. Verify complex deletions and production numbering before distributing revised pages. |
| `Collaborate` | Tested / Manual | Two Windows processes verify comments, replies, exclusive saving, stale-draft detection, dirty-reload protection and handoff. Shared-drive latency and file locks on two machines still need verification. Edits publish on save. |

## Release checks

- [Windows setup and upgrades](RELEASE.md) use the same executable as the portable ZIP. The installer is per-user and offers optional desktop and Open With integration.
- Navigator rows are rendered on demand, the outline uses a paragraph index and preview pages are cached until edits invalidate them.

## Additional checks

- Quick access uses the same save, undo, redo, preferences, theme, sprint and discussion commands. The editor context menu reuses clipboard, styles, notes and paragraph types. The element selector and character report have separate routes.
- The [keyboard reference](../README.md#writing) lists editing keys. Tests exercise typing, Enter, Tab, navigation, a remapped function key, Ctrl shortcuts, undo, IME commit and grapheme deletion. Check alternate keyboard layouts and native IME candidate windows on real devices.
- The Windows self-test captures the welcome screen, tutorial, Start Center, preferences, blank editor, multilingual preview, board, cards, revision sets, collaboration and reports. Its temporary profile is separate from writer data.
- Hindi, Tamil, Telugu, Malayalam, Kannada and Bengali samples exercise glyph shaping, line boundaries and PDF outlines. Review mixed-language text, fallback fonts, complex styling and printed output with native readers. Right-to-left layout and OCR are outside this build.
- A recovery copy is local and periodic. A power loss before the next write can lose recent keystrokes. Keep a separate backup of important work. Shared, removable and cloud-synced storage warrant additional failure testing.
