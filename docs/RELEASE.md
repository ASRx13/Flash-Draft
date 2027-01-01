# Flash Draft 0.8 for Windows

## Choose a package

- The Setup wizard installs for your Windows account. Save and close Flash Draft first. Choose the destination and optionally add a desktop shortcut or register the editor under Open With for .flash files.
- The portable ZIP contains the same editor. Extract the archive before running Flash Draft.exe.
- Both editions use the same Windows profile. A second launch normally opens the Start Center. Use Help → Tutorial to replay setup guidance.
- For an upgrade, run the new wizard with the previous installation location. Windows Settings → Apps removes the installed program. Projects, backups, preferences and shared comments stay in place. Keep copies of important projects before upgrading.

## Work with another writer

1. Save a .flash file on a drive where both users can read and write the same files. Use a shared filesystem that enforces file locks. Separate copies in synchronized folders can diverge. Both writers should use 0.8.
2. Open **Collaborate** and choose **Take editing lock**. **Copy path** copies a location. Give your reviewer a path they can access. No invitation is sent and no permissions are changed.
3. The reviewer opens the same file and **Collaborate**. Add a display name. Place the caret on the relevant paragraph before commenting. The comment includes the page label and up to 72 characters from the paragraph. Click the page label to return to the quote or its original page.
4. Reply, resolve or reopen a thread. Leave the panel with **Done** to continue monitoring. Use **Leave** to end monitoring and release your lock. The panel polls about every two seconds while active.
5. The writer saves or selects **Publish changes**. Reviewers can choose **Load latest** when a newer draft appears. Loading replaces the clean editor contents and clears undo history. Save unsaved edits to a separate file before switching drafts.
6. For handoff, publish, then **Release lock**. The next writer loads the current draft and claims writing. An open writing lock blocks other 0.8 writers from saving over the same project. Take turns editing. The app has no automatic merging, account service or live keystroke streaming.

The readable .flash.review.jsonl file beside the project stores comments, names, timestamps, short quotes and resolution events. Names are self-reported. Anyone with folder access can inspect the discussion. A hidden .flash.writer.lock file coordinates saves. A leftover lock filename does not indicate an active writer. When the review log reaches 4 MB, close all clients and archive the log before starting a new one. Save As starts a separate discussion.

## Troubleshooting

Open Help → About for a local diagnostic summary and links to the project. If Rust reports a panic, the most recent version, time and source location are kept in `%LOCALAPPDATA%\FlashDraft\Logs\last-panic.txt`. No report is uploaded automatically.

## Build and verify

Run `.\build.ps1 -SelfTest -Installer` from a Windows PowerShell prompt in the repository. Supply `-Compiler 'C:\path\to\ISCC.exe'` if the compiler is outside the search paths. The build uses the version from the Rust package and the icon generated from the project badge. The Inno compiler stays out of the release.

The script produces an executable, ZIP, wizard and SHA256SUMS.txt in Build/windows. Check hashes with Get-FileHash. The local build is unsigned. No signing credentials, automatic updates or public release are configured.

On an isolated Windows account with no existing Flash Draft installation, run `.\installer\Test-Setup.ps1` to test install, reinstall, launching the installed binary, uninstall and document preservation. Test logs stay in Build.

Before distribution, test physical printing, spelling packs, IME input, assistive technology and shared-drive behavior on the intended machines. Validate imported and exported production scripts with the recipient's editor. See the [feature audit](FEATURE-MATRIX.md) for limits.

## Maintainer release process

1. Review the [changelog](https://github.com/ASRx13/Flash-Draft/blob/main/CHANGELOG.md), verify rights to artwork and sample material, and check the [dependency notices](../THIRD_PARTY_NOTICES.md). Merge the tested commit into main.
2. In Actions, select **Prepare Windows prerelease** and run it on **main**. Enter the next positive beta number. For version 0.8.0 and number 1 the resulting draft uses the tag `v0.8.0-beta.1`.
3. The workflow downloads a pinned, signature-checked portable Inno Setup compiler, runs the test suite, builds the packages and checks the notices. It creates a draft with the installer, ZIP, executable and checksums. Pushing branches or merging PRs does not publish anything.
4. Download the draft assets, verify the hashes and test the actual packages on a clean Windows account. Confirm that the notes describe known limits, signing status and the changes since the previous build. Publish the prerelease manually when ready.
