import type { SlideBlock, SlideSection } from "./types";

interface SourceLine {
  text: string;
  line: number;
}

export function parseSlideSections(markdown: string): SlideSection[] {
  const lines = markdown.split(/\r?\n/);
  const sections: SlideSection[] = [];
  let collecting = lines[0]?.trim() !== "---";
  let frontmatterDelimiters = collecting ? 2 : 0;
  let current: SourceLine[] = [];
  let startLine = 1;

  lines.forEach((text, index) => {
    const lineNumber = index + 1;
    if (text.trim() === "---") {
      if (!collecting) {
        frontmatterDelimiters += 1;
        if (frontmatterDelimiters === 2) {
          collecting = true;
          current = [];
          startLine = lineNumber + 1;
        }
        return;
      }

      pushSection(sections, current, startLine);
      current = [];
      startLine = lineNumber + 1;
      return;
    }

    if (collecting) {
      current.push({ text, line: lineNumber });
    }
  });

  if (collecting) {
    pushSection(sections, current, startLine);
  }

  return sections.length > 0
    ? sections
    : [
        {
          slideNumber: 1,
          startLine: 1,
          blocks: [
            {
              id: "slide-1-empty",
              kind: "paragraph",
              line: 1,
              text: "No slides.md content yet.",
            },
          ],
        },
      ];
}

function pushSection(sections: SlideSection[], sourceLines: SourceLine[], startLine: number) {
  const blocks = parseBlocks(stripSlideFrontmatter(sourceLines), sections.length + 1);
  if (blocks.length === 0) {
    return;
  }

  sections.push({
    slideNumber: sections.length + 1,
    startLine,
    blocks,
  });
}

function stripSlideFrontmatter(sourceLines: SourceLine[]) {
  const firstMeaningfulIndex = sourceLines.findIndex((line) => line.text.trim() !== "");
  if (firstMeaningfulIndex === -1) {
    return [];
  }

  const frontmatterEnd = sourceLines.findIndex(
    (line, index) => index >= firstMeaningfulIndex && line.text.trim() === "",
  );
  const possibleMeta = sourceLines.slice(
    firstMeaningfulIndex,
    frontmatterEnd === -1 ? sourceLines.length : frontmatterEnd,
  );
  const allMeta = possibleMeta.every((line) => /^[a-zA-Z0-9_-]+:\s*.+$/.test(line.text));

  if (!allMeta) {
    return sourceLines;
  }

  return sourceLines.slice(frontmatterEnd === -1 ? sourceLines.length : frontmatterEnd + 1);
}

function parseBlocks(sourceLines: SourceLine[], slideNumber: number) {
  const blocks: SlideBlock[] = [];
  let index = 0;

  while (index < sourceLines.length) {
    const sourceLine = sourceLines[index];
    const trimmed = sourceLine.text.trim();
    if (trimmed === "") {
      index += 1;
      continue;
    }

    const heading = /^(#{1,6})\s+(.+)$/.exec(trimmed);
    if (heading) {
      blocks.push({
        id: blockId(slideNumber, sourceLine.line, "heading"),
        kind: "heading",
        level: Math.min(heading[1].length, 3),
        line: sourceLine.line,
        text: heading[2],
      });
      index += 1;
      continue;
    }

    if (/^[-*]\s+/.test(trimmed)) {
      const items: string[] = [];
      const firstLine = sourceLine.line;
      while (index < sourceLines.length && /^[-*]\s+/.test(sourceLines[index].text.trim())) {
        items.push(sourceLines[index].text.trim().replace(/^[-*]\s+/, ""));
        index += 1;
      }
      blocks.push({
        id: blockId(slideNumber, firstLine, "list"),
        kind: "list",
        line: firstLine,
        items,
        text: items.join(" "),
      });
      continue;
    }

    const html = /^<([a-zA-Z0-9-]+)([^>]*)>(.*)<\/\1>$/.exec(trimmed);
    if (html) {
      blocks.push({
        id: blockId(slideNumber, sourceLine.line, "html"),
        kind: "html",
        line: sourceLine.line,
        text: stripTags(html[3]),
        className: readClassName(html[2]),
      });
      index += 1;
      continue;
    }

    const paragraphLines = [sourceLine];
    index += 1;
    while (
      index < sourceLines.length &&
      sourceLines[index].text.trim() !== "" &&
      !/^(#{1,6})\s+/.test(sourceLines[index].text.trim()) &&
      !/^[-*]\s+/.test(sourceLines[index].text.trim())
    ) {
      paragraphLines.push(sourceLines[index]);
      index += 1;
    }

    blocks.push({
      id: blockId(slideNumber, sourceLine.line, "paragraph"),
      kind: "paragraph",
      line: sourceLine.line,
      text: paragraphLines.map((line) => stripTags(line.text.trim())).join(" "),
    });
  }

  return blocks;
}

function blockId(slideNumber: number, line: number, kind: string) {
  return `slide-${slideNumber}-${kind}-${line}`;
}

function readClassName(attributes: string) {
  const match = /class=["']([^"']+)["']/.exec(attributes);
  return match?.[1] ?? null;
}

function stripTags(value: string) {
  return value.replace(/<[^>]+>/g, "").trim();
}
