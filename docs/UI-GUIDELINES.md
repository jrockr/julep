# UI Guidelines

Mac-inspired, but native Cinnamon underneath.

## Window

- 960x640 default, resizable
- CSD headerbar; traffic lights come from the system window theme
- Sidebar (220px) lists the tools with colored icon tiles; the content pane
  scrolls independently
- The app follows the system dark/light mode (libadwaita)

## Typography

- System UI font; base 13px, page titles 20px bold, captions 10-11px
- Values in System Info: 15px semibold

## Color

- Accent blue `#0a84ff` (primary buttons, selection, switches)
- Destructive red `#ff453a` (Clean, Remove)
- Status: green `#30d158`, amber for warnings, blue for actions
- Cards use the theme's surface color with 8-10px radius; never hardcode the
  background - it must work in both modes

## Components

- Rows: icon/status dot, title (13 semibold), subtitle (10 secondary), right-side
  value or action
- Buttons: primary (accent), destructive (red), neutral (card surface)
- Every long action shows a progress state and appends to an expandable log
- Empty states are friendly, not blank

## Layout grid

- 24px content margin, 8px between cards, 46px list row pitch
- Bottom action bar inside each page for the primary action
