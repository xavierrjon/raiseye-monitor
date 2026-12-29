# Raiseye: Visual Identity and Overview Screen

## 1. Purpose

This document defines the visual identity and the high-fidelity design
specification for the Raiseye terminal interface, beginning with the
Overview screen.

It is the visual reference for implementation. Terminal dimensions and
pixel measurements are design references rather than fixed runtime
requirements; the interface must adapt to the available terminal rows
and columns.

## 2. Brand Identity

### 2.1 Name and tagline

-   **Product name:** Raiseye
-   **Brand spelling:** `raiseye` (lowercase)
-   **Tagline:** *See your system. Understand everything.*
-   **Pronunciation:** approximately "Rai-zê"
-   **Name origin:** a combination of Raissa and the English word "Eye",
    representing observation and visibility.

The brand should communicate clarity, reliability, precision, and
approachability. It should feel modern without being excessively minimal
or visually dense.

### 2.2 Wordmark

The identity is typographic. Do not create a separate pictorial logo or
standalone icon.

Primary wordmark:

``` text
<◉> raiseye
```

-   `<` and `>` represent the eyelids.
-   `◉` (U+25C9) represents the iris.
-   Use JetBrains Mono Bold.
-   Keep the symbol and name on one line, separated by exactly one
    space.
-   If the terminal or font does not support `◉`, use `<o>` as a
    fallback.

The wordmark must remain readable in terminal environments and should
not depend on color to be recognizable.

### 2.3 Brand personality

-   Modern and clear
-   Reliable and precise
-   Lightweight and practical
-   Friendly, but not playful to the point of reducing trust
-   Inspired by Linux terminal tools, with the polish and consistency
    associated with Fedora/GNOME and macOS interfaces

## 3. Color System

### 3.1 Primary palette

  -----------------------------------------------------------------------
  Name                    Hex                     Purpose
  ----------------------- ----------------------- -----------------------
  Midnight                `#101820`               Main background

  Mint                    `#78D6A5`               Healthy states, normal
                                                  gauges, wordmark symbol

  Sky                     `#79BDE8`               Metrics, panel titles,
                                                  active navigation,
                                                  shortcuts

  Amber                   `#E8BD70`               Attention state (75%
                                                  and above)

  Coral                   `#E87979`               Critical state (90% and
                                                  above)
  -----------------------------------------------------------------------

### 3.2 Supporting palette

  -----------------------------------------------------------------------
  Name                    Hex                     Purpose
  ----------------------- ----------------------- -----------------------
  Primary text            `#E6EEF3`               Main readable text

  Secondary text          `#B7C6D0`               Inactive tabs and
                                                  secondary information

  Muted text              `#8FA3B0`               Labels, totals, and
                                                  supporting metadata

  Title bar               `#1B2833`               Terminal window title
                                                  bar in mockups

  Gauge track             `#1D2C38`               Empty portion of gauges

  Panel border            `#2F4352`               Panel outlines and
                                                  footer divider

  Identity board border   `#2A3B49`               Brand presentation
                                                  board border

  Identity board          `#0C131A`               Brand presentation
  background                                      board background

  Mockup surrounding      `#26333F`               Background outside the
  background                                      terminal mockup
  -----------------------------------------------------------------------

### 3.3 Wordmark color variations

  -----------------------------------------------------------------------
  Variation               Background              Symbol and wordmark
  ----------------------- ----------------------- -----------------------
  Main dark               `#0C131A` or `#101820`  Symbol `#78D6A5`, name
                                                  `#E6EEF3`

  Mint background         `#78D6A5`               Symbol and name
                                                  `#101820`

  Light background        `#E6EEF3`               Symbol and name
                                                  `#101820`

  Monochrome dark         `#101820`               Symbol and name
                                                  `#E6EEF3`
  -----------------------------------------------------------------------

### 3.4 Semantic state colors

  ------------------------------------------------------------------------
  State                        Threshold Color            Indicator
  ---------------- --------------------- ---------------- ----------------
  Normal                       Below 75% Mint             `●`

  Attention                   75% to 89% Amber            `▲`

  Critical                 90% or higher Coral            Use a distinct
                                                          symbol, such as
                                                          `✖`
  ------------------------------------------------------------------------

Never communicate state through color alone. Always include a symbol
and/or a text label.

Thresholds should be configurable where appropriate. Apply them to the
relevant metric, not indiscriminately to every displayed value.

## 4. Typography

### 4.1 Typeface choices

-   **Sora:** website, documentation, project materials, and terminal
    window title in design mockups.
-   **JetBrains Mono:** wordmark, terminal interface, code, and
    technical content.

Use JetBrains Mono weights 400 and 700, and Sora weights 400, 600, and
700 where those fonts are used in non-terminal materials.

### 4.2 Terminal constraints

The actual TUI uses the font configured by the user's terminal emulator.
Raiseye cannot enforce a particular font family.

Terminal applications also cannot freely assign pixel-based font sizes
to individual interface elements. Use layout, spacing, color, and bold
text to establish hierarchy. An optional large-text widget may be
considered for prominent values, provided it remains readable at smaller
terminal sizes.

## 5. Overview Screen

### 5.1 Design goals

The Overview screen should let users understand the current state of
their Linux system at a glance.

Priorities:

1.  Make the most important metrics immediately visible.
2.  Keep CPU, memory, storage, and network information clearly
    separated.
3.  Highlight abnormal conditions without overwhelming the user.
4.  Maintain readability across different terminal sizes.
5.  Use consistent spacing, labels, units, and semantic colors.

### 5.2 Reference composition

The original visual reference is a terminal window approximately **1280
× 800 px**.

-   Window height: approximately 752 px.
-   Outer margin: approximately 24 px.
-   Window corner radius: approximately 14 px.
-   Main background: Midnight.
-   Base reference font size: approximately 14 px, JetBrains Mono.
-   Internal top/bottom padding: approximately 18 px.
-   Internal left/right padding: approximately 22 px.
-   Vertical spacing between major blocks: approximately 18 px.
-   Gap between dashboard columns: approximately 16 px.
-   Gap between dashboard rows: approximately 20 px.

These values describe the visual mockup. The implementation must use
terminal cells and adapt to available space.

### 5.3 Terminal title bar

The mockup includes a 40 px title bar with:

-   Background: `#1B2833`
-   Centered title: `raiseye — Terminal`
-   Typeface: Sora, approximately 13 px

**Implementation note:** the title bar belongs to the terminal emulator,
not to the Raiseye TUI. Do not draw a fake operating-system window title
bar inside the application.

### 5.4 Header

The header contains:

1.  Wordmark: `<◉> raiseye`
2.  Host information, for example:
    `fedora-lab, Fedora Linux, uptime 3d 04h`
3.  A system health badge, for example: `▲ Attention: /home 78%`

Use `#8FA3B0` for secondary host information. The health badge should
use the appropriate semantic color and remain understandable without
color.

The values above are illustrative only. The application must display
information collected from the running system.

### 5.5 Navigation tabs

Tabs, in this order:

-   `1 Overview`
-   `2 Processes`
-   `3 Memory`
-   `4 Storage`
-   `5 Network`

Visual behavior:

-   Active tab: Sky background, Midnight text, bold, approximately 7 px
    corner radius in the mockup.
-   Inactive tabs: `#B7C6D0`.
-   Reference gap between tabs: approximately 8 px.

The selected tab must be distinguishable without relying only on color.

### 5.6 Dashboard layout

Use a two-column dashboard with an approximate width ratio of **1.6:1**.

Suggested Ratatui layout:

``` rust
Constraint::Percentage(62),
Constraint::Percentage(38),
```

Use separate rows for the panels. If the terminal is too narrow or short
for the two-column layout, stack panels vertically and preserve a usable
reading order.

The Overview contains four panels:

-   CPU
-   Memory
-   Storage
-   Network

Panel styling:

-   Border: `#2F4352`
-   Rounded borders where supported
-   Panel title: Sky
-   Panel title visually integrated with the upper-left border
-   Consistent internal padding

### 5.7 CPU panel

The CPU panel displays:

-   Total CPU usage prominently.
-   A health label and indicator.
-   A short usage history.
-   Per-core usage.

Reference composition:

-   Top area: approximately 104 px.
-   Total usage: `34%`, approximately 44 px in the mockup, bold.
-   State: `● Normal`, Mint.
-   History: 32 vertical bars, Sky, with approximately 3 px spacing in
    the mockup.
-   Per-core values: two columns, arranged row-wise.

Illustrative per-core values:

  Core     Usage
  ------ -------
  cpu0       41%
  cpu1       28%
  cpu2       55%
  cpu3       19%
  cpu4       37%
  cpu5       22%
  cpu6       48%
  cpu7       23%

Each core row should show its name, a compact gauge, and a right-aligned
percentage.

**Implementation notes:**

-   Use Ratatui `Sparkline` for CPU history where appropriate.
-   Use `Gauge` or `LineGauge` for per-core usage.
-   CPU usage is calculated from samples over time; do not assume a
    single instantaneous reading is sufficient.
-   The values in this section are mockup data, not expected defaults.

### 5.8 Memory panel

The Memory panel displays RAM and swap usage separately.

Illustrative RAM:

-   Usage: 46%
-   Used/total: `7.3 / 16.0 GB`
-   Available: `8.7 GB`
-   Cache: `4.1 GB`

Illustrative swap:

-   Usage: 6%
-   Used/total: `0.5 / 8.0 GB`

Visual hierarchy:

-   RAM gauge: Mint.
-   Swap gauge: Sky.
-   Main RAM percentage: `46%`, approximately 30 px in the mockup.
-   State: `● Normal`, Mint.
-   Supporting information: muted text.

**Important memory rule:** reclaimable cache must not be treated as
memory pressure or blindly counted as unavailable memory. Use the
operating system's available-memory information where possible, and
clearly distinguish used, available, and cache values.

### 5.9 Storage panel

Display mounted storage volumes in a compact list.

Illustrative data:

  Mount point     Usage Displayed usage    Color
  ------------- ------- ------------------ -------
  `/`               52% `248 / 476 GB`     Mint
  `/home`           78% `▲ 728 / 932 GB`   Amber
  `/boot`           31% `0.3 / 1.0 GB`     Mint

Illustrative warning:

`▲ /home is above 75%. 204 GB remaining.`

Each row should contain:

-   Mount point
-   Usage gauge
-   Usage percentage or used/total value

**Implementation notes:**

-   Use actual mounted filesystem data.
-   Avoid double-counting duplicate or pseudo filesystems such as
    `/proc`, `/sys`, and temporary filesystems in aggregate summaries.
-   Handle inaccessible mounts and removable devices without crashing
    the application.
-   The values above are illustrative only.

### 5.10 Network panel

The panel title includes the selected interface, for example:

`Network · wlp2s0`

Display download and upload separately.

Illustrative download:

-   Label: `↓ Download`
-   Current rate: `12.4 MB/s`
-   Total received: `3.2 GB`
-   Main value color: Sky

Illustrative upload:

-   Label: `↑ Upload`
-   Current rate: `840 KB/s`
-   Total sent: `412 MB`
-   Main value color: Mint

Footer status:

`Active interface`

**Implementation notes:**

-   Calculate current rates from differences between
    received/transmitted byte counters across samples.
-   Handle interface changes, disappearance, and counter resets safely.
-   Make units clear and use consistent formatting.
-   The values above are illustrative only.

### 5.11 Footer and keyboard shortcuts

Separate the footer from the dashboard with a divider using `#2F4352`.

Reference shortcuts:

  Key     Action
  ------- ----------------
  `1–5`   Switch screens
  `Tab`   Next tab
  `/`     Search
  `?`     Help
  `q`     Quit

Use Sky for shortcut keys and `#8FA3B0` for action labels.

Shortcuts must reflect the actual implemented key bindings. If a
shortcut is unavailable in the current context, do not advertise it as
active.

## 6. Responsive Behavior

The layout must adapt to terminal dimensions.

-   Prefer the two-column dashboard when enough width and height are
    available.
-   Stack panels vertically when the terminal is narrow.
-   Avoid clipped labels and values.
-   Reduce spacing before sacrificing essential metric information.
-   Keep keyboard navigation usable at small sizes.
-   Handle terminal resize events without crashing or corrupting the
    layout.

The application should define a minimum usable terminal size and show a
clear message when the current terminal is smaller than that minimum.

## 7. Accessibility and Colorless Mode

-   Never rely on color alone to communicate state.
-   Pair state colors with symbols and text labels.
-   Ensure text and values remain legible against the Midnight
    background.
-   Support `--no-color`.
-   In colorless mode, retain state symbols, labels, and clear text
    hierarchy.
-   Avoid using decorative Unicode characters without a fallback when
    terminal compatibility is uncertain.

## 8. Implementation Guidance

The TUI is planned with Rust and Ratatui.

Suggested components:

  UI element     Ratatui approach
  -------------- ----------------------------------------------------
  Panel          `Block` with rounded borders and title
  CPU history    `Sparkline`
  Usage bars     `Gauge` or `LineGauge`
  Layout         `Layout` with `Constraint` values
  Styled text    `Span` and `Line`
  Large metric   Bold text; optionally evaluate a large-text widget

Keep presentation separate from metric collection and business rules. UI
components should receive prepared application/domain data rather than
performing system calls while rendering.

The terminal title bar is owned by the terminal emulator and must not be
implemented as part of the TUI.

## 9. Data and State Rules

-   All sample values in this document are fictional and exist only to
    communicate visual hierarchy.
-   The running application must use live system metrics.
-   Use consistent units and formatting across screens.
-   Keep numeric values in domain models and format them in presentation
    utilities.
-   Handle unavailable metrics explicitly rather than displaying
    misleading zero values.
-   Individual collector failures must not crash the entire application.
-   Health states must be derived from documented thresholds and the
    relevant metric.
-   Reclaimable memory cache must not be treated as memory pressure.

## 10. Open Design Decisions

The following items should be decided before or during implementation:

-   Exact minimum terminal dimensions.
-   Exact critical-state symbol and whether it should be configurable.
-   Whether the Overview health badge reports the highest-severity
    condition or a broader system-health summary.
-   How the active network interface is selected when multiple
    interfaces are available.
-   Whether users can hide or reorder Overview panels in a future
    release.
-   Whether the interface will support additional themes beyond the
    initial dark theme.

## 11. Design Acceptance Checklist

-   [ ] Brand wordmark uses `<◉> raiseye` with the `<o>` fallback.
-   [ ] The interface uses English consistently.
-   [ ] Primary and supporting colors follow the defined palette.
-   [ ] Normal, Attention, and Critical states are distinguishable
    without color.
-   [ ] Overview presents CPU, Memory, Storage, and Network clearly.
-   [ ] Metric values come from live system data.
-   [ ] Memory cache is not incorrectly treated as memory pressure.
-   [ ] Storage aggregation avoids duplicate pseudo filesystems.
-   [ ] Network rates are calculated from counter differences.
-   [ ] Layout adapts to terminal resizing and narrow dimensions.
-   [ ] `--no-color` preserves state meaning and readability.
-   [ ] The UI does not perform blocking system collection during
    rendering.
-   [ ] The terminal emulator owns the window title bar.

------------------------------------------------------------------------

**Document status:** Initial visual specification\
**Project:** Raiseye\
**Scope:** Brand identity and Overview screen