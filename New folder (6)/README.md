# Minimal Windows Notepad in Rust

An ultra-lightweight, zero-dependency Windows Notepad remake written in pure Rust directly against the native Win32 API.

## Why It Uses Minimal RAM
- **Zero GUI frameworks** — no WinUI 3, XAML, Electron, WebView2, Skia, or GPU compositor; links only `kernel32.dll`, `user32.dll`, and `gdi32.dll`.
- **Zero third-party crates** — pure `std` + minimal Win32 FFI (`src/win32.rs`).
- **Single text buffer** — the Win32 `EDIT` control owns the document text directly; no duplicate text buffer is kept on the Rust heap.
- **On-demand DLL loading** — `comdlg32.dll` (Open/Save dialog) and `dwmapi.dll` (dark titlebar) are loaded dynamically only when used, never at startup.
- **Native `user32`-only Find/Replace** — avoids loading `comdlg32.dll` for search and replace.
- **Working-set trimming** — reclaims transient OS pages after startup, file loads, and closing the Explorer file picker.
- **Minimal release profile** — `opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"`, and `#![windows_subsystem = "windows"]`.

## Features Included (Essentials Only)
- **File**: New (`Ctrl+N`), Open (`Ctrl+O` or CLI argument), Save (`Ctrl+S`), Save As (`Ctrl+Shift+S`), Exit (`Ctrl+Q` / `Alt+F4`), unsaved-changes prompt.
- **Encoding & Line Endings**: Reads UTF-8, UTF-8 BOM, UTF-16 LE, UTF-16 BE; preserves original encoding and `CRLF` / `LF` line endings on save.
- **Edit**: Undo (`Ctrl+Z`), Cut/Copy/Paste/Delete, Select All (`Ctrl+A`), proper `Ctrl+Backspace` word delete, Find (`Ctrl+F`), Find Next (`F3`), Replace & Replace All (`Ctrl+H`) with Match Case.
- **View**: Word Wrap (`Alt+Z`), Zoom (`Ctrl++`, `Ctrl+-`, `Ctrl+0`, or `Ctrl+Scroll`), Status Bar (`Ln/Col`, Zoom, EOL, Encoding), Dark Mode.

## Removed Bloat
No Copilot / AI tools, no tabs/session restore overhead, no spellcheck dictionaries, no rich formatting, no Bing search, no print/fax/page setup, no telemetry.

## Build
Requires Rust (`cargo`):

```powershell
cargo build --release
```

The standalone executable will be produced at `target\release\notepad.exe`.

Run directly or pass a file path:

```powershell
.\target\release\notepad.exe notes.txt
```
