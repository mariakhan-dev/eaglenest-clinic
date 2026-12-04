# UI/UX Design System

## Design intent

The interface must feel calm, precise, and professionally designed—not a collection of generic cards. Use a light medical workspace with disciplined alignment, typography, density, and hierarchy.

## Layout

- Desktop target: 1366×768 minimum; verify 1920×1080 and Windows scaling at 125%/150%.
- Sidebar: 232 px expanded, 72 px collapsed; grouped navigation with clear active state.
- Top bar: 64 px; global patient search, current clinic/doctor context, reminders, help, lock/profile.
- Content: max useful width based on screen; 24 px desktop page gutter and 20–24 px section gaps.
- Tables and consultation workspaces use available width; avoid unnecessary centered narrow cards.

## Typography

- One high-quality sans-serif UI family with Unicode/Urdu coverage strategy.
- Page title 24–28 px/semibold; section title 16–18 px/semibold; body 14 px; metadata 12–13 px.
- Use tabular numerals for tokens, money, measurements, and times.
- Do not use excessive uppercase, letter spacing, or multiple font families.

## Color and shape

- Neutral background, white surfaces, dark slate text, restrained clinical teal/blue accent.
- Semantic colors are reserved for status and risk: success, warning, danger, information.
- Border radius 8–12 px; inputs/buttons 8 px; no random pill-shaped containers.
- One subtle border system; shadows only for true elevation such as menus/dialogs.
- Contrast meets WCAG AA; color is never the sole status cue.

## Components

Buttons have primary, secondary, quiet, and destructive variants with consistent 36/40 px heights. Inputs use persistent labels, visible focus, helpful descriptions, and aligned errors. Status badges use stable semantic tokens. Cards only group related content; do not wrap every metric in decorative cards.

## Clinical workspace

Use a three-region consultation layout when width permits:

- Left 240–280 px: patient summary, alerts, latest vitals, previous visits.
- Center flexible: complaint, history, examination, diagnosis, plan.
- Right 300–360 px: prescription/investigations/follow-up, favorites, recent choices.

On smaller width, the side regions become accessible drawers/tabs without hiding unsaved work.

## Tables

Use sticky header, aligned columns, sortable headings, keyboard selection, optional density, pagination/virtualization, and a single action menu. Never show five icon buttons per row. Money aligns right; dates/tokens use stable widths.

## Complete states

Every page/component defines loading, initial empty, filtered empty, error, permission denied, stale result, success, disabled, and offline-online-action states. Empty states explain the next useful action without marketing filler.

## Motion and feedback

Use 120–200 ms subtle transitions. Respect reduced motion. Show skeletons only when they preserve layout. Toasts confirm background actions; critical outcomes remain visible in-page. Never rely on toast alone for invoice, prescription, backup, restore, update, or license status.

## Anti-vibe-coded checklist

- No decorative gradient blobs, glass panels, random emojis, oversized hero metrics, uneven radii, or arbitrary shadows.
- No inconsistent spacing or control heights.
- No generic placeholder copy in production.
- No empty whitespace caused by fixed-height cards.
- No modal for routine multi-step clinical work.
- No action icon without accessible label/tooltip.
