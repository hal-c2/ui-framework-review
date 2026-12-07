// The icons of corpus/icons/ (drawn for the comparison, MIT), as SVG path
// data for Glyph.ljos's PathSvg: Ljós's own Icon set (Lucide) has no paper
// plane, archive box, reply arrow or paperclip (NOTES.md, gap G16), so the
// whole set is these, in one hand. Rects and circles are written as paths.
// Generated from the SVGs; each is a 16 × 16 box stroked 1.4 wide.

const PATHS: Map<string, string> = new Map<string, string>([
    ["inbox", "M2 9.5 3.8 3h8.4L14 9.5V13H2z M2 9.5h3.5l1 1.5h3l1-1.5H14"],
    ["sent", "M14 2 7 9 M14 2 9.5 14 7 9 2 6.5z"],
    ["archive", "M2.3 2.5h11.4a0.5 0.5 0 0 1 0.5 0.5v2a0.5 0.5 0 0 1 -0.5 0.5h-11.4a0.5 0.5 0 0 1 -0.5 -0.5v-2a0.5 0.5 0 0 1 0.5 -0.5z M3 5.5V13h10V5.5 M6.5 8.5h3"],
    ["drafts", "M10.5 2.5 13.5 5.5 6 13H3v-3z M9 4l3 3"],
    ["settings", "M12.79 6.98 L14.54 7.08 L14.54 8.92 L12.79 9.02 L12.11 10.67 L13.27 11.97 L11.97 13.27 L10.67 12.11 L9.02 12.79 L8.92 14.54 L7.08 14.54 L6.98 12.79 L5.33 12.11 L4.03 13.27 L2.73 11.97 L3.89 10.67 L3.21 9.02 L1.46 8.92 L1.46 7.08 L3.21 6.98 L3.89 5.33 L2.73 4.03 L4.03 2.73 L5.33 3.89 L6.98 3.21 L7.08 1.46 L8.92 1.46 L9.02 3.21 L10.67 3.89 L11.97 2.73 L13.27 4.03 L12.11 5.33Z M6 8a2 2 0 1 0 4 0a2 2 0 1 0 -4 0z"],
    ["moon", "M13.5 9.5A5.8 5.8 0 0 1 6.5 2.5a5.8 5.8 0 1 0 7 7z"],
    ["sun", "M5 8a3 3 0 1 0 6 0a3 3 0 1 0 -6 0z M8 1v1.5M8 13.5V15M1 8h1.5M13.5 8H15M3 3l1 1M12 12l1 1M3 13l1-1M12 4l1-1"],
    ["reply", "M6.5 3.5 2 7.5l4.5 4 M2 7.5h7a5 5 0 0 1 5 5v.5"],
    ["star", "M8 1.8l1.9 3.9 4.3.6-3.1 3 .7 4.3L8 11.6l-3.8 2 .7-4.3-3.1-3 4.3-.6z"],
    ["star-filled", "M8 1.8l1.9 3.9 4.3.6-3.1 3 .7 4.3L8 11.6l-3.8 2 .7-4.3-3.1-3 4.3-.6z"],
    ["mail", "M2.8 3.2h10.4a1 1 0 0 1 1 1v7.6a1 1 0 0 1 -1 1h-10.4a1 1 0 0 1 -1 -1v-7.6a1 1 0 0 1 1 -1z M2.2 4l5.8 4.8L13.8 4"],
    ["paperclip", "M13 7.5 8 12.5a3.2 3.2 0 0 1-4.5-4.5L9 2.5a2.1 2.1 0 0 1 3 3L6.6 11a1 1 0 0 1-1.5-1.5L10 4.6"],
    ["search", "M2.5 7a4.5 4.5 0 1 0 9 0a4.5 4.5 0 1 0 -9 0z M10.4 10.4l3.6 3.6"],
    ["close", "M3.5 3.5l9 9M12.5 3.5l-9 9"],
    ["file", "M4 1.5h5.5L13 5v9.5H4z M9.5 1.5V5H13"],
    ["file-text", "M4 1.5h5.5L13 5v9.5H4z M9.5 1.5V5H13 M6 8h5M6 10.5h5M6 13h3"],
    ["file-pdf", "M4 1.5h5.5L13 5v9.5H4z M9.5 1.5V5H13 M6 12V8.5h1.2a1 1 0 0 1 0 2H6"],
    ["file-zip", "M4 1.5h5.5L13 5v9.5H4z M9.5 1.5V5H13 M7 2v1.5M8 3.5V5M7 5v1.5M8 6.5V8 M6.9 9h1.2a0.4 0.4 0 0 1 0.4 0.4v1.7a0.4 0.4 0 0 1 -0.4 0.4h-1.2a0.4 0.4 0 0 1 -0.4 -0.4v-1.7a0.4 0.4 0 0 1 0.4 -0.4z"],
    ["file-table", "M4 1.5h5.5L13 5v9.5H4z M9.5 1.5V5H13 M5.5 8h6M5.5 10.5h6M5.5 13h6M8.5 7v6"],
    ["file-calendar", "M3.5 3h9a1 1 0 0 1 1 1v9a1 1 0 0 1 -1 1h-9a1 1 0 0 1 -1 -1v-9a1 1 0 0 1 1 -1z M2.5 6.5h11M5.5 1.5v3M10.5 1.5v3"],
    ["file-image", "M4 1.5h5.5L13 5v9.5H4z M9.5 1.5V5H13 M5.5 12.5l2-2.5 1.5 1.5 1-1 1.5 2z M6.2 7.5a0.8 0.8 0 1 0 1.6 0a0.8 0.8 0 1 0 -1.6 0z"],
])

export function path(name: string): string {
    return PATHS.get(name) ?? PATHS.get("file") ?? ""
}
