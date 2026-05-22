import { describe, expect, it } from "vitest";
import { parseSlideSections } from "./slides";

describe("parseSlideSections", () => {
  it("keeps deck frontmatter out of the first visible slide", () => {
    const slides = parseSlideSections(`---
theme: default
title: Demo
---

# Demo

Opening message

---
layout: center
---

# Second

- One
- Two
`);

    expect(slides).toHaveLength(2);
    expect(slides[0].blocks[0]).toMatchObject({
      kind: "heading",
      line: 6,
      text: "Demo",
    });
    expect(slides[1].blocks[0]).toMatchObject({
      kind: "heading",
      text: "Second",
    });
    expect(slides[1].blocks[1]).toMatchObject({
      kind: "list",
      items: ["One", "Two"],
    });
  });

  it("returns a stable fallback for empty markdown", () => {
    expect(parseSlideSections("")).toEqual([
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
    ]);
  });
});
