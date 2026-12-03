# Mobile view (air/OS Mobile)

When air/OS Mobile (`MobileShell`) is running, or a 2-in-1 is folded into a
tablet with the shell enabled, GridCraft's window switches to a touch layout
built with Mobile Kit (version 3; `apps/gridcraft-haiku/native/mobile-kit/MobileKit.h`
is a copy of air/OS's `headers/os/MobileKit.h` for older sysroots). The
layout takes after Numbers on the early, skeuomorphic iPad: brushed-metal
bars, glossy buttons and segments, grouped tables, and the system's action
sheets and toasts. The other Crafts use the same scheme.

The session, commands, dialogs and file panels are the desktop's; only the
drawing changes. Leaving the shell puts the title bar, ribbon, formula bar,
status bar and sheet tabs back as they were.

## Layouts

A window narrower than 18 touch targets (810 pixels at the default font
size, so a 720-pixel phone) gets the phone layout; wider ones the tablet
layout.

From the top:

| | Tablet | Phone |
| --- | --- | --- |
| Top bar | **Spreadsheets**, Undo, Redo, the title (• when unsaved), Format (paintbrush), Insert (+), ⋯ | **Spreadsheets**, the title, Undo, Redo, Insert (+), ⋯ |
| Sheet tabs | A row of tabs (the active one lit) that scrolls sideways, + for a new sheet | The same |
| Formula bar | The active cell's name, its content or formula, fx; ✕ and ✓ while typing | The same |
| Grid | Row and column headings stay put while the cells scroll under the finger | The same |
| Format | A popover column on the right: Cell, Text and Table segments | A bottom bar of Cell, Text and Table segments; each opens a bottom sheet with Done |

- **Formula bar**: a tap on it, or on the cell that is already selected,
  starts typing in the bar (above the keyboard, as in Numbers); Return
  enters, ✕ cancels, fx opens Insert Function. While a formula is typed, a
  tap on a cell puts its reference in.
- **Sheet tabs**: a tap switches sheets; a tap on the active tab offers
  Rename…, Insert Sheet and Delete Sheet.
- **Cell**: data format (Automatic, Number, Currency, Accounting, Percentage,
  Date, Long Date, Time, Fraction, Scientific, Text), decimals − and +,
  fill colour, Wrap Text, Merge and Center, Clear (contents, formats, all).
- **Text**: Bold/Italic/Underline/Strikethrough segments, the font and its
  size with − and +, text colour, horizontal and vertical alignment.
- **Table**: insert a row above or a column before, delete rows or columns,
  fit the column width, freeze the header row or column (check marks), sort
  ascending or descending.
- **+** (an action sheet): Row Above, Column Before, Sheet, Column, Line and
  Pie Chart of the selection, Sum, Function….
- **⋯**: New Spreadsheet, Open…, Save (a "Saved" toast), Save As…, Export
  PDF…, Print…, Find…, Sort…, Settings, and Close Spreadsheet in red.
- **Spreadsheets** shows the start screen.

### Start screen

For File › Home and when no workbook is open: a **Spreadsheets** bar with New
(+) and Open (folder), the blank workbook and the samples as tiles, the
recent workbooks as a grouped table (name and folder), **Open Other
Spreadsheet…** and **Settings**. With a workbook open its bar has a back
button named after it.

Other File pages (Print, Settings, Save As, Export…) show under a metal bar
with **Done**.

### Touch

- A tap is a click; a finger that moves scrolls the grid (the shell's
  pixel-exact scroll gestures go to egui as a touchpad's), and a flick glides
  on. A long press selects the cell and brings the shell's edit menu (Cut,
  Copy, Paste, Select All), which works on cells as the desktop's does.
- The keyboard comes up while the formula bar (or a dialog's field) is
  being typed in and goes otherwise, so a sheet is browsed without it, and
  while a phone's bottom sheet or an action sheet is open. The shell makes
  the window shorter for it, and the active cell is scrolled into view.
- Widgets get touch spacing (`interact_size` and paddings from the touch
  target), dialogs included.

## How it works

- `resources/GridCraft.rdef` declares the support (`MOBV`).
- `native/host.cpp`: `BMobileKit::PrepareWindow` on the window;
  `B_MOBILE_VIEW_CHANGED` lifts the size limits and pushes `GC_MOBILE_VIEW`;
  `gc_host_mobile_metrics` passes `TargetSize()` and the current skin's
  colours; `gc_host_action_sheet` opens an `ActionSheet` (answers come back as
  `GC_SHEET_ANSWER`; the keyboard is put away first and the sheet opens once
  the window has its height back); `gc_host_toast`; `gc_host_text_wanted`
  makes the canvas `B_INPUT_METHOD_AWARE` while something is typed in, which
  brings the shell's keyboard. Wheel events carry the gesture's pixel deltas
  and phase. Window moves, resizes and zooms wait for the desktop.
- `src/shell.rs` turns the events into `SheetApp::touch` calls and scroll
  gestures.
- `crates/ui-egui/src/touch.rs` and `touch/` (`metal.rs`: the Mobile Kit look
  in egui; `start.rs`; `sheet.rs`) draw the layout; `SheetApp::ui` hands the
  window to it when it is on. Kept apart so merges from upstream stay easy.

## Testing

In a VM with an air/OS image (see `docs/haiku.md` for the build):

```
$ cp GridCraft ~/config/non-packaged/apps/      # after quitting the installed one
$ /system/apps/MobileShell &                    # or a copy of the shell's build
$ screenmode 720 1280                           # phone; 1280 800 for a tablet
$ hey application/x-vnd.airOS-MobileShell quit  # back to the desktop
```

Open an .xlsx, scroll the grid with the finger, tap a cell twice and type a
formula with the shell's keyboard, switch sheets, try Cell, Text and Table
and the + and ⋯ sheets, then quit the shell with the workbook open: the
desktop window must look as it did.

## Not done

- Pinch to zoom: the shell's touch filter has one finger (View › Zoom
  works).
- Selection handles: a range is selected by tapping its row or column
  heading or with Select All, not by dragging out a range.
- Charts, pictures and shapes have no touch-specific editing (their handles
  are mouse-sized), and the font family is shown but not picked here.
- Desktop dialogs (Format Cells, Save Changes, Settings pages) keep their
  desktop look, with touch spacing.
