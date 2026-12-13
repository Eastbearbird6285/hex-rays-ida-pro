<h1 align="center">HEX Rays Ida Pro - Reverse Engineering and Binary Analysis Suite on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-8957e5?style=flat&labelColor=1f2328" alt="Version 2026"></p>

<p align="center"><i>HEX Rays Ida Pro - disassembler, decompiler, pseudocode viewer, binary analysis</i></p>

<p align="center"><img src="./assets/cover.png" alt="HEX Rays Ida Pro on Windows, reference page banner" width="100%"></p>

<h2 align="center">Install on Windows 10/11</h2>

<p align="center">
  <a href="https://eastbearbird6285.github.io/hex-rays-ida-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About HEX Rays Ida Pro

HEX Rays Ida Pro is a disassembler and decompiler from Hex-Rays that converts executable binaries into readable pseudocode. It reconstructs types, resolves cross-references, and supports interactive analysis of native code across many CPU architectures on Windows.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core x86-64 | Quad-core x86-64 |
| RAM | 8 GB | 16 GB or more |
| GPU or network | No GPU required, offline license activation | Network access for license server |
| Storage | 5 GB free disk space | SSD with 20 GB free |
| Database | Local .idb or .i64 under 2 GB | 64-bit database for large binaries |

## Recipes

### Recipe 1: Decompile a function to pseudocode

Turn a native function into readable C-like pseudocode using the Hex-Rays decompiler.

1. Load the binary, wait for auto-analysis to finish, then jump to a function with the Functions window.
2. Place the cursor inside the function body in the IDA View.
3. Press F5 or choose View, then Open subviews, then Pseudocode.
4. Edit the decompiled output as needed, then use File, then Save to keep the database.

**Gotcha:** Functions with obfuscated control flow or unresolved indirect calls can produce incomplete pseudocode, so fix types first.
​
### Recipe 2: Reconstruct a structure from memory access patterns

Define a struct so decompiled field offsets resolve to named members.

1. Select the offset constant in the pseudocode or disassembly and press T to open the structure editor.
2. Create a new struct, add fields, and assign member types that match the access widths.
3. Go back to the pseudocode, right-click the pointer variable, and choose Convert to struct pointer.
4. Apply the struct and confirm the offsets map cleanly.

**Gotcha:** Wrong field sizes shift every later offset, so verify widths against the assembly before applying.

### Recipe 3: Rename symbols and add comments for a clean listing

Build readable analysis by renaming functions, locals, and globals.

1. Click a default name such as sub_401000 and press N.
2. Type a descriptive name and press Enter to commit.
3. Add a repeatable comment with semicolon or a regular comment with colon.
4. Use the Names window to review and clean up remaining generic labels.

**Gotcha:** Renaming a global that appears in multiple databases is local only, so repeat the change per database.

### Recipe 4: Set cross-references and trace callers

Follow how a function is reached by inspecting its cross-references.

1. Open the function and press X on its name to list all cross-references.
2. Pick a caller in the cross-reference dialog and jump to it.
3. In the caller, press Esc to return to the previous location.
4. Cross-reference a string or global the same way to find where it is used.
​
**Gotcha:** Indirect calls and computed jumps produce missing cross-references, so check switch tables manually.

### Recipe 5: Load and apply a FLIRT signature to identify library code

Recognize known library functions so static analysis focuses on real logic.

1. Choose File, then Load file, then FLIRT signature file.
2. Select the matching .sig or .pat file for the compiler runtime.
3. Let IDA apply names to matching functions.
4. Re-run analysis on remaining unnamed code.

**Gotcha:** A mismatched signature set can misname functions, so confirm the compiler and runtime version first.

### Recipe 6: Export decompiled pseudocode for review

Save pseudocode of selected functions to a text file for offline reading.

1. Open the Pseudocode view for a function.
2. Right-click inside the view and choose Copy to clipboard, or use the export option in the context menu.
3. Paste into a text editor or save via File and the export option.
4. Repeat per function or use a script to batch export all decompiled functions.

**Gotcha:** Exported pseudocode drops interactive navigation, so keep the database open for referenced offsets.
​
## FAQ

### How does the Hex-Rays decompiler handle stripped binaries?

Stripped binaries lose symbol names, so the decompiler relies on type inference, cross-references, and library signatures to rebuild readable pseudocode.

### Can I script analysis with Python or IDC?

Yes, IDA supports IDAPython and IDC scripting through the console and script runner, letting you automate renaming, type application, and exports.

### What database formats does IDA produce?

IDA stores analysis in .idb for older workflows and .i64 for 64-bit binaries, keeping comments, names, and struct definitions between sessions.

### Does the decompiler support multiple CPU architectures?

The Hex-Rays decompiler supports x86, x64, ARM, ARM64, and several others depending on the licensed decompiler modules you own.

## Notes

Hex-Rays, IDA Pro, and Hex-Rays decompiler are trademarks of Hex-Rays SA. Windows is a trademark of Microsoft Corporation. Feature availability and file format support can differ between licensed editions and releases.

<!-- m:df41f32b46 -->

