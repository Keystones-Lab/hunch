// What kind of file a result is, and its filter group.

export type Kind = "document" | "pdf" | "sheet" | "slides" | "image" | "audio" | "video" | "code" | "text";

const KINDS: Record<string, Kind> = {};
const add = (kind: Kind, types: string) => types.split(" ").forEach(type => { KINDS[type] = kind; });
add("document", "docx doc");
add("pdf", "pdf");
add("sheet", "xlsx xls ods csv");
add("slides", "pptx ppt");
add("image", "jpg jpeg png webp bmp gif tif tiff");
add("audio", "mp3 wav flac ogg m4a");
add("video", "mp4 mov webm mkv");
add("text", "txt md markdown log tex");

export function fileKind(type: string): Kind {
  return KINDS[type.toLowerCase()] ?? (type ? "code" : "text");
}

export type Group = "all" | "documents" | "sheets" | "images" | "media" | "code";

export const GROUPS: { id: Group; label: string; kinds: Kind[] }[] = [
  { id: "all", label: "All", kinds: [] },
  { id: "documents", label: "Documents", kinds: ["document", "pdf", "slides", "text"] },
  { id: "sheets", label: "Spreadsheets", kinds: ["sheet"] },
  { id: "images", label: "Images", kinds: ["image"] },
  { id: "media", label: "Audio and video", kinds: ["audio", "video"] },
  { id: "code", label: "Code", kinds: ["code"] },
];

export function inGroup(type: string, group: Group) {
  return group === "all" || GROUPS.find(g => g.id === group)!.kinds.includes(fileKind(type));
}
