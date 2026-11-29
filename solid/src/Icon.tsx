// The repository's icons (corpus/icons), inlined at build time so they take currentColor.
const svgs = import.meta.glob<string>("../../corpus/icons/*.svg", { eager: true, query: "?raw", import: "default" });
const byName = Object.fromEntries(
  Object.entries(svgs).map(([path, svg]) => [path.replace(/^.*\/(.*)\.svg$/, "$1"), svg]),
);

export function Icon(props: { name: string; class?: string }) {
  return <span class={["icon", props.class]} aria-hidden="true" innerHTML={byName[props.name] ?? ""} />;
}

export function fileIcon(type: string): string {
  if (type.startsWith("image/")) return "file-image";
  if (type === "application/pdf") return "file-pdf";
  if (type === "text/calendar") return "file-calendar";
  if (type === "text/csv") return "file-table";
  if (type.startsWith("text/")) return "file-text";
  if (type.includes("zip")) return "file-zip";
  return "file";
}
