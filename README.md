<h1 align="center">Textadept - Scriptable Code Editor on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-ff8c00?style=flat&labelColor=24292e" alt="Version 2026.1"></p>

<p align="center"><i>Textadept - lightweight code editor, Lua scripting, split view editor, portable text editor</i></p>

<p align="center"><img src="./assets/cover.png" alt="Textadept on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Deploy on Windows 10/11</h2>

<p align="center">
  <a href="https://egorovtomas.github.io/textadept/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Textadept

Textadept is a lightweight, cross-platform text editor developed by Mitchell, built for programmers who want speed and deep customization. It embeds a Lua scripting engine for extending behavior, supports split views and multiple cursors, and runs natively on Windows, macOS and Linux.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 1 GHz dual-core | 2 GHz quad-core |
| RAM | 512 MB | 2 GB |
| Display | 1024x768 | 1920x1080 |
| Storage | 50 MB free | 200 MB free |
| Lua runtime | Bundled with installer | Bundled with installer |

## Recipes

### Recipe 1: Open a project folder as a workspace

Load an entire directory tree into the side pane for quick navigation.

1. Choose **File > Open** and select any file inside the target folder.
2. Press **Ctrl+Shift+O** to open the **Open Filtered** dialog.
3. Type a partial path such as `src/` and pick entries from the filtered list.
4. Use **View > Show Sidebar** to keep the file browser visible.

**Gotcha:** The sidebar only lists files matching the current filter, so clear the filter field to see the full tree.

### Recipe 2: Enable multi-cursor editing on repeated tokens

Edit every occurrence of an identifier in one pass.

1. Place the caret on the word you want to change.
2. Press **Ctrl+D** to select the next matching occurrence.
3. Repeat **Ctrl+D** until all intended matches are selected.
4. Type the replacement text once; all cursors update together.

**Gotcha:** Ctrl+D matches whole words only, so substrings inside longer identifiers are skipped.

### Recipe 3: Split the view to compare two files

View two buffers side by side for diffing or reference.

1. Open the first file with **File > Open**.
2. Press **Ctrl+Shift+S** to split the current view horizontally.
3. Use the view selector in the newly created pane to load the second file.
4. Drag the divider bar to resize the panes.

**Gotcha:** Splitting duplicates the current buffer by default; switch the new pane's buffer explicitly to show a different file.
​
### Recipe 4: Run a Lua snippet against the current buffer

Extend Textadept behavior live without restarting the editor.

1. Press **Ctrl+Alt+L** to open the Lua command entry.
2. Type a one-liner such as `buffer:append_text("hello")` and press Enter.
3. Check the **Statusbar** for errors or confirmation output.
4. To persist the change, save it into your `init.lua` from **File > Open User Init File**.

**Gotcha:** Commands run in the active buffer's context, so switch to the intended buffer before executing.

### Recipe 5: Add syntax highlighting for a new file extension

Map an unrecognized extension to an existing lexer.
​
1. Open **File > Open User Init File** to edit `init.lua`.
2. Add a line like `textadept.file_types.extensions.mylang = 'lua'`.
3. Save the file with **Ctrl+S**.
4. Restart Textadept or run `reset()` from the Lua command entry.

**Gotcha:** Extensions are case-sensitive in the mapping table, so register both `.foo` and `.FOO` if needed.

### Recipe 6: Build and run a script from inside the editor

Send the current file to an external interpreter without leaving the window.

1. Open your script with **File > Open**.
2. Choose **Tools > Run** (or press **F5**) to execute the current buffer.
3. Review output in the **Output** pane at the bottom.
4. Adjust the interpreter path via **Tools > Set Run Command** if the default does not match.

**Gotcha:** The run command executes with the buffer's directory as working directory, so relative paths resolve from there.

## FAQ

### How do I reset Textadept to default settings?

Delete or rename your `init.lua` in the user config directory, typically found under `%APPDATA%\textadept`, then restart the editor.

### Does Textadept support themes and color schemes?

Yes. Bundled themes ship with the installer, and you can load custom ones through the **View > Theme** menu or by setting `textadept.theme` in your init file.

### Can I run Textadept from a USB stick?

Yes. Copy the standalone ZIP build to removable media; settings are stored relative to the executable when a `portable` folder is present.
​
### How do I configure the terminal shell that Textadept launches?

Set `textadept.spawn_shell` or edit the shell command in your user init file; the default on Windows is `cmd.exe /c`.

## Notes

Textadept is developed by Mitchell and distributed under the MIT license. Windows is a trademark of Microsoft Corporation. All product names referenced belong to their respective owners.

<!-- m:49d53b3438 -->
